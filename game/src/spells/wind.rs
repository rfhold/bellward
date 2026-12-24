//! The whirl of the staged range. The training grounds draw wind in `air.rs`.
use crate::{
    draw::*,
    sim::{Effect, land::depth},
    spells::beam::smooth,
};
use glam::vec3;
use std::f32::consts::{PI, TAU};

impl Frame {
    pub(crate) fn vortex(&mut self, v: Effect) {
        let radius = v.radius();
        let fade = smooth(radius) * smooth((v.life - v.age) / 0.33);
        if fade <= 0. {
            return;
        }
        let aim = v.b.to_angle();
        let heft = v.size().sqrt();
        // The first ground sweeps establish the pull before debris lifts.
        let onset = fade * smooth((0.38 - v.age) / 0.24);
        if onset > 0. {
            for (start, span) in [(0.4, 1.67), (3.2, 1.21)] {
                let air = color(0xc8eedb, onset * 0.39);
                self.strip(18, air, 40., start, |s| {
                    let d = circle(aim + start + v.age * 6. + span * s);
                    let r = radius * (0.91 - 0.34 * s - 0.12 * s * s);
                    let p = pos(v.a + d * r, 0.06 + 0.23 * s * s);
                    (p, pos(d * 0.11, 0.04) * (s * PI).sin() * v.size())
                });
            }
        }
        // Three arms turn inward. Each is widest near its leading inner end.
        for i in 0..3 {
            let start = aim + i as f32 * TAU / 3. + v.age * 5.2;
            let air = color(0xd4f4e4, fade * 0.62);
            self.strip(26, air, 40., i as f32 * 2.3, |s| {
                let d = circle(start + 1.9 * s);
                let r = radius * (0.98 - 0.66 * s.powf(1.3));
                let w = (s * PI).sin().max(0.) * (0.35 + 0.65 * s);
                let lift = (0.08 + 0.42 * s * s) * v.size();
                (pos(v.a + d * r, lift), pos(d * 0.17, 0.10) * w * v.size())
            });
        }
        // One rune moves less matter, so each trace has to say more.
        let clear = if v.stack == 1 { 1.9 } else { 1. };
        for j in 0..42 + 16 * (usize::from(v.stack) - 1) {
            let k = j * 53 + (v.born as usize % 1024) * 71;
            let delay = ((j % 42) as f32 + rand(k)) * 0.013;
            let elapsed = v.age - delay;
            if elapsed <= 0. {
                continue;
            }
            let period = 0.69 + 0.43 * rand(k + 1);
            let turn = elapsed / period;
            let u = turn.fract();
            let mut pickup = v;
            pickup.age = delay + turn.floor() * period;
            let reach = pickup.radius() * (0.33 + 0.67 * rand(k + 3));
            let alpha = fade * smooth(u * 9.) * smooth((1. - u) * 3.2);
            let start = aim + TAU * rand(k + 2) + turn.floor() * 2.4;
            let water = depth(v.a + circle(start) * reach) > 0.;
            let lift = (0.72 + rand(k + 4) * 1.72) * v.size();
            let sweep = 3.6 + rand(k + 5) * 2.3;
            let path = |t: f32| {
                let heading = circle(start + sweep * t * (0.61 + 0.39 * t));
                let r = reach * (1. - 0.82 * t + 0.04 * t * (t * 9. + start).sin());
                let h = 0.07 + lift * t * t + 0.12 * t * (start + t * 13.).sin();
                (v.a + heading * r, heading, h)
            };
            let (at, radial, height) = path(u);
            let drift = radial.perp() - radial * 0.36;
            let tint = if water {
                vec3(0.39, 0.83, 0.95)
            } else {
                vec3(0.52, 0.38, 0.22)
            };
            let fringe = smooth(at.distance(v.a) / 0.98);
            let size = (0.24 + 0.28 * u) * v.size();
            self.card(
                pos(at, height * 0.56 + 0.05),
                pos(drift, u * 0.42) * size * 1.47,
                self.cam.up * size,
                tint.extend(alpha * (0.045 + 0.11 * fringe) * clear),
                39.,
                rand(k + 6) * 89.,
            );
            let p = pos(at, height);
            if water {
                let trail = 0.09 + 0.13 * rand(k + 7);
                self.flare(p, pos(-drift * trail, -u * 0.1), 0.014, tint.extend(alpha));
            } else {
                self.leaf(
                    p,
                    (0.05 + rand(k + 7) * 0.045) * heft,
                    start + u * 12.,
                    alpha,
                    k,
                );
            }
            // Trace only a few recent paths, leaving the target visible.
            if j % 7 == 0 {
                let air = color(0xc8eedb, alpha * 0.37 * clear);
                self.strip(14, air, 40., j as f32, |s| {
                    let (xz, d, h) = path(u - (1. - s) * u.min(0.23));
                    (
                        pos(xz, h),
                        pos(d * 0.086, 0.045) * (s * PI).sin() * v.size(),
                    )
                });
            }
        }
    }
}
