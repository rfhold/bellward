use crate::{
    draw::*,
    sim::{Effect, Kind, Spell, land::depth},
    spells::beam::smooth,
};
use glam::{Vec2, vec3};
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

    pub(crate) fn wind(&mut self, v: Effect) {
        let radial = matches!(v.kind, Kind::Wave(Spell::Gust));
        let axis = v.b - v.a;
        let dir = axis.normalize_or(Vec2::X);
        let front = if radial { v.radius() } else { axis.length() };
        let age = v.age;
        let end = if radial { 0.94 } else { 0.49 + front / 30. };
        let fade = smooth(front * 1.7) * smooth((end - age) * 3.7);
        if fade <= 0. {
            return;
        }

        // A moving pressure front lifts loose material only as it passes.
        let count = if radial { 56 } else { 27 } * usize::from(v.stack);
        for j in 0..count {
            let k = j * 37 + (v.born as usize % 1024) * 71;
            let angle = (j as f32 + rand(k)) * TAU / count as f32;
            let heading = if radial { circle(angle) } else { dir };
            let distance = if radial {
                (0.38 + 3.72 * rand(k + 23).sqrt()) * v.size()
            } else {
                0.17 + rand(k + 23) * 8.6
            };
            if distance > front {
                continue;
            }
            let start = if radial {
                0.78 * (1. - (1. - distance / (4.25 * v.size())).max(0.).sqrt())
            } else {
                distance / 29.
            };
            let u = ((age - start) / (0.35 + rand(k + 2) * 0.36)).clamp(0., 1.);
            let a = fade * (PI * u).sin().max(0.);
            if a < 0.01 {
                continue;
            }
            let speed = 0.76 + rand(k + 7) * 1.55;
            let shift = if radial {
                0.
            } else {
                (rand(k + 14) - 0.5) * (0.66 + distance * 0.14)
            };
            let side = heading.perp();
            let origin = v.a + heading * distance + side * shift;
            let water = depth(origin) > 0.;
            let drift = (1. - (1. - u).powi(3)) * speed;
            let roll = u * 7. + rand(k + 6) * TAU;
            let at = origin + heading * drift + side * (0.26 * u * roll.sin());
            let height = (PI * u).sin() * (0.19 + rand(k + 11) * 0.83);
            let p = pos(at, 0.11 + height * 0.38);
            let tint = if water {
                vec3(0.39, 0.83, 0.95)
            } else {
                vec3(0.52, 0.38, 0.22)
            };
            let r = (0.25 + u * 0.59) * if radial { v.size() } else { 1. };
            self.card(
                p,
                pos(heading, 0.) * r * 1.58,
                self.cam.up * r,
                tint.extend(a * 0.22),
                39.,
                rand(k) * 89.,
            );
            if water || j % 3 == 0 {
                self.flare(
                    pos(at, 0.07 + height),
                    pos(-heading * (0.11 + 0.14 * speed), -0.06),
                    0.016,
                    tint.extend(a),
                );
            } else {
                self.leaf(
                    pos(at, 0.09 + height),
                    (0.047 + rand(k + 4) * 0.051) * if radial { v.size().sqrt() } else { 1. },
                    roll * 1.83,
                    a,
                    k,
                );
            }
        }

        if radial {
            let clear = if v.stack == 1 { 1.55 } else { 1. };
            // Streaks shoot outward and swell toward the front. Stacked runes ring the wave instead.
            for j in 0..if v.stack == 1 { 13 } else { 0 } {
                let k = j * 59 + 7;
                let heading = circle((j as f32 + 0.7 * rand(k)) * TAU / 13.);
                let tip = front * (0.84 + 0.13 * rand(k + 1));
                let tail = tip * (0.52 + 0.16 * rand(k + 2));
                let tint = color(0xd4f4e4, fade * (0.36 + 0.22 * rand(k + 3)));
                self.strip(14, tint, 40., k as f32, |u| {
                    let bow =
                        heading.perp() * (0.10 * front * (u * PI).sin() * (rand(k + 4) - 0.5));
                    let w = (u * PI).sin().max(0.) * (0.25 + 0.75 * u);
                    let side = heading.perp() * 0.13;
                    (
                        pos(
                            v.a + heading * (tail + (tip - tail) * u) + bow,
                            0.10 + 0.22 * u,
                        ),
                        pos(side, 0.05) * w * v.size(),
                    )
                });
            }
            for j in 0..11 {
                let k = j * 67;
                let start = j as f32 * 2.4 + rand(k) * 0.6;
                let span = 0.24 + rand(k + 1) * 0.84;
                let radius = front * (0.78 + rand(k + 4) * 0.24);
                let tint = color(
                    0xc8eedb,
                    (fade * (0.22 + rand(k + 7) * 0.35) * clear).min(1.),
                );
                self.strip(18, tint, 40., j as f32, |u| {
                    let heading = circle(start + span * u + age * 0.49);
                    let lift = (u * PI).sin();
                    let run = radius - front * 0.084 * (1. - u).powi(2);
                    let p = pos(
                        v.a + heading * run,
                        0.08 + lift * (0.11 + 0.35 * rand(k + 3)),
                    );
                    (p, pos(heading * 0.095, 0.061) * lift * v.size() * clear)
                });
            }
            return;
        }

        let wake = (age * 12. - 0.9).max(0.).min(front);
        let side = dir.perp();
        let breeze = fade * smooth((front - wake) * 0.78);
        for j in 0..5 + 3 * (usize::from(v.stack) - 1) {
            let k = j * 73;
            let offset = (rand(k + 6) - 0.5) * 1.53;
            let width = 0.05 + rand(k + 1) * 0.072;
            let tint = color(0xdaf8e7, breeze * (0.19 + 0.29 * rand(k)));
            let start = wake + (front - wake) * rand(k + 3) * 0.29;
            let run = (front - start) * (0.68 + 0.32 * rand(k + 4));
            if run < 0.04 {
                continue;
            }
            let ribbon = self.cam.eye.cross(pos(dir, 0.)).normalize_or(self.cam.up);
            self.strip(18, tint, 40., k as f32, |u| {
                let d = start + run * u;
                let s = smooth(d * 0.5);
                let curl = (u * 5.2 + rand(k + 14) * TAU - age * 8.1).sin() * (PI * u).sin();
                let bend = s * (offset * (0.36 + d * 0.137) + 0.24 * curl);
                let height = 1.12 - s * rand(k + 23) * 0.73 + 0.19 * curl;
                (
                    pos(v.a + dir * d + side * bend, height),
                    ribbon * width * (u * PI).sin(),
                )
            });
        }
    }
}
