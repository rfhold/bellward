use super::*;

impl Canvas<'_> {
    pub(super) fn breath(&mut self, f: &Fx, from: Vec3, dice: &mut Dice) {
        let time = f.age / f.life;
        let dir = (f.end - f.p).normalize_or(Vec2::X);
        let end = floor(self.v, f.end) + Vec3::Y * 0.23;
        let fire = matches!(f.tint, Tint::Flame);
        let rim = shade(rgb(if fire { 0xff4d11 } else { 0x468dfd }), 3.);
        let body = shade(rgb(if fire { 0xffb222 } else { 0x44ecff }), 2.5);
        let core = shade(rgb(if fire { 0xfffaca } else { 0xdefaff }), 3.7);
        let fade = ((1. - time) * 3.).clamp(0., 1.);
        self.glint(from, 0.57 * fade, core);
        for i in 0..112 {
            let s = (i as f32 * 0.618 + time * 2.5).fract();
            let width = f.radius * s.powf(1.23);
            let offset = dice.offset(1.);
            let x = offset.x * if i % 3 == 0 { 1. } else { 0.47 };
            let r = dice.range(0.24, 0.52) * (width + 0.37) * fade;
            let drift = ground(
                dir.perp() * x + dir * offset.y * 0.32,
                0.13 + 0.36 * offset.y,
            );
            let pos = from.lerp(end, s) + drift * width;
            let opacity = (1. - s * s) * fade;
            self.glint(pos, 1.48 * r, translucent(rim, 0.32 * opacity));
            self.glint(pos, r, translucent(body, opacity * 0.8));
            let last = from.lerp(end, (s - 0.12).max(0.)) + drift * (width * 0.86);
            self.mesh.taper(
                pos,
                last,
                [0.014, 0.051 * fade],
                5,
                translucent(core, opacity),
            );
            if i % 4 == 0 {
                let drift = ground(dir.perp() * offset.x, offset.y.abs() + 0.11);
                let spark = end + drift * width * 1.21;
                self.mesh.taper(
                    spark,
                    spark - drift * 0.25,
                    [0.017, 0.001],
                    4,
                    translucent(body, fade),
                );
            }
        }
    }
    pub(super) fn impact(&mut self, f: &Fx, rng: &mut Dice) {
        let u = (f.age / f.life).clamp(0., 1.);
        let fade = 1. - u;
        let travel = 1. - fade.powi(3);
        let r = f.radius;
        let col = rgb(color(f.tint));
        let blast = matches!(f.effect, Effect::Shatter);
        let fire = blast && matches!(f.tint, Tint::Flame);
        let p = floor(self.v, f.p);
        let hot = shade(col, 3.4);
        let white = shade(rgb(0xfff2c6), 3.9);
        let d = r * travel;
        self.soft(
            p,
            Vec3::X * d,
            Vec3::Z * d,
            translucent(hot, fade.powi(5) * 0.64),
        );
        if fire {
            let core = p + Vec3::Y * (0.3 + 2.1 * u);
            self.glint(core, r * 0.65, translucent(white, fade.powi(5)));
            for i in 0..38 {
                let dir = circle(i as f32 * 0.618);
                let at = p + ground(dir * d * rng.range(0.11, 0.72), rng.range(1.3, 4.4) * u);
                let w = r * rng.range(0.12, 0.44) * travel;
                let t = (u * rng.range(1.2, 2.5)).min(1.);
                self.glint(at, w * 1.4, translucent(rgb(0x633f3b), 0.61 * fade));
                self.glint(at, w, translucent(shade(rgb(0xff520b), 3.7), 1. - t));
                self.glint(at, w * 0.61, translucent(white, (1. - t).powi(2)));
            }
        }
        for i in 0..if blast { 78 } else { 30 } {
            let dir = circle(i as f32 * 0.618 + rng.range(-0.012, 0.012));
            let height = rng.range(0.24, 1.18) * if blast { 2.15 } else { 0.67 };
            let reach = rng.range(0.45, 1.11);
            let scale = rng.range(0.38, 1.38);
            let v = (u * rng.range(0.95, 1.54)).min(1.);
            if v >= 1. {
                continue;
            }
            let arc = |t: f32| {
                p + ground(
                    dir * (0.21 + r * reach * (1. - (1. - t).powi(2))),
                    height * (t * PI).sin() + 0.063,
                )
            };
            let spot = arc(v);
            let k = scale * (1. - v).sqrt();
            self.glint(spot, 0.113 * k, translucent(hot, k.min(1.)));
            self.mesh.taper(
                spot,
                arc((v - 0.051).max(0.)),
                [0.016 * k, 0.001],
                4,
                if i % 4 == 0 { white } else { hot },
            );
            if i % 3 == 0 {
                let w = (0.26 + 0.34 * u) * scale;
                let dust = floor(self.v, f.p + dir * (d * reach)) + Vec3::Y * v * 0.48;
                self.glint(
                    dust,
                    w,
                    translucent(if blast { rgb(0xc78754) } else { col }, 0.38 * fade),
                );
            }
        }
    }

    pub(super) fn sweep(&mut self, f: &Fx) {
        let t = f.age / f.life;
        let d = (f.end - f.p).normalize_or_zero();
        let p = floor(self.v, f.p);
        let tint = rgb(color(f.tint));
        let edge = shade(tint, 2.7);
        let fade = (1. - t).sqrt();
        let sweep = |k: f32| {
            let yaw = (k - 0.5) * 2.8;
            let dir = d.rotate(Vec2::from_angle(yaw));
            let r = f.radius * (0.71 + 0.13 * (1. - yaw.cos()) + 0.18 * t);
            let pos = p + ground(dir * r, 1.29 - k * 0.7 - 0.112 * t);
            let width = (k * PI).sin().max(0.).sqrt() * fade;
            (pos, ground(-dir, 0.32) * width)
        };
        for i in 0..40 {
            let u = i as f32 / 40.;
            let v = (i + 1) as f32 / 40.;
            let alpha = (1. - ((u + 0.12 - 1.38 * t).abs() * 1.68).powi(2)).max(0.) * fade;
            if alpha <= 0. {
                continue;
            }
            let (a, x) = sweep(u);
            let (b, y) = sweep(v);
            for (distance, opacity) in [(0.51, 0.084), (0.22, 0.27), (0.069, 0.58)] {
                self.mesh.quad(
                    a,
                    b,
                    b + y * distance,
                    a + x * distance,
                    translucent(edge, alpha * opacity),
                );
            }
            self.mesh.taper(
                a,
                b,
                [0.024 * alpha, 0.017 * alpha],
                5,
                translucent(shade(rgb(0xfff5db), 2.5), alpha),
            );
            if i % 2 == 0 {
                self.glint(a, alpha * 0.135, translucent(edge, alpha * 0.43));
            }
        }
    }
}
