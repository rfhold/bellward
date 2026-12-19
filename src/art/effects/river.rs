use super::*;

impl Canvas<'_> {
    pub(super) fn spray(&mut self, f: &Fx, rng: &mut Dice) {
        let t = f.age / f.life;
        let r = f.radius;
        let center = self.v.downstream(f.p, f.age);
        let jets = (r * 14.).clamp(9., 64.) as usize;
        let foam = rgb(0xe5fcff);
        let spray = rgb(0x70cbe9);
        for i in 0..jets {
            let dir = circle(i as f32 * 0.618 + rng.range(-0.05, 0.05));
            let reach = r * rng.range(0.39, 1.16);
            let height = r * rng.range(0.24, 0.81);
            let speed = rng.range(1.13, 2.05);
            let width = r.sqrt() * rng.range(0.015, 0.06);
            let u = (t * speed).min(1.);
            let pos = |a: f32| {
                let q = center + dir * reach * (0.16 + 0.84 * a);
                ground(q, height * 4. * a * (1. - a))
            };
            if u < 1. {
                let a = pos(u);
                let b = pos((u - 0.11).max(0.));
                let size = width * (1. - u * u);
                self.mesh.taper(b, a, [0.23 * size, size], 5, foam);
                self.glint(a, size * 2.7, translucent(foam, 0.47));
                if i % 2 == 0 && u < 0.52 {
                    let foot = floor(self.v, center + dir * reach * (0.16 + 0.5 * u));
                    let fan = ground(dir.perp() * width * 2.6, 0.);
                    self.mesh.tri(
                        foot - fan,
                        foot + fan,
                        a,
                        translucent(spray, (0.52 - u) * 1.56),
                    );
                }
            }
            let edge = center + dir * (r * 0.62 + 0.41 * reach) * (1. - (1. - t).powi(3));
            if self.v.water(edge) {
                let q = floor(self.v, edge);
                let along = ground(dir.perp(), 0.) * width * (1. + 5. * t);
                let across = ground(dir, 0.) * width;
                self.soft(
                    q,
                    along * 2.3,
                    across * 3.,
                    translucent(spray, 0.7 * (1. - t)),
                );
                self.mesh.quad(
                    q - along,
                    q + across,
                    q + along,
                    q - across,
                    translucent(foam, 1. - t * t),
                );
            }
        }
    }

    pub(super) fn dilute(&mut self, p: Vec2, size: f32, ink: Paint, age: f32) {
        let fade = (1. - age / 4.6).max(0.).powi(2);
        if fade <= 0. {
            return;
        }
        let at = self.v.downstream(p, age);
        let flow = ground(self.v.downstream(at, 1.) - at, 0.).normalize_or(Vec3::Z);
        let width = flow.cross(Vec3::Y) * size * (1. + age * 0.37);
        let length = flow * size * (1.21 + age);
        self.soft(
            ground(at, -0.021),
            length,
            width,
            translucent(ink, 0.92 * fade),
        );
        self.soft(
            ground(at, -0.019) - length * 0.45 + width * 0.36,
            length * 0.64,
            width * 0.38,
            translucent(ink, 0.71 * fade),
        );
    }
}
