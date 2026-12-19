use super::*;

pub(super) fn lanterns(g: &Game, view: &View, sky: &Sky, mut emit: impl FnMut(Vec3, f32)) {
    let strength = sky.lamplight();
    if strength <= 0.01 {
        return;
    }
    let v = &g.valley;
    let mut flame = |p: Vec3, k: f32| {
        let flicker = (p.x * 7.7 + g.time * 13.1).sin() * (g.time * 6.7 + p.z).cos();
        emit(p, strength * k * (1. + 0.055 * flicker));
    };
    if g.fort.walls[0] > 0. && view.visible(GATE) {
        for x in [-2.4, 2.4] {
            flame(v.at(KEEP) + vec3(x, 2.62, 5.61), 1.05);
        }
    }
    for (i, prop) in v.props.iter().enumerate() {
        if prop.model == "lamp" && !g.fort.broken[i] && view.visible(prop.p) {
            let base = props::root(v.at(prop.p), prop.yaw, prop.scale);
            flame(base.transform_point(vec3(0.63, 1.99, 0.)), 0.92);
        }
    }
    for (i, plot) in v.plots.iter().enumerate() {
        if v.wrecked[i] || !view.visible(plot.p) {
            continue;
        }
        let local = match plot.model {
            "inn" => vec3(0.99, 1.44, 2.02),
            "cottage" => vec3(1.08, 1.49, 2.25),
            "smithy" => vec3(1.44, 0.78, 0.36),
            "mill" => vec3(0., 1.76, 2.19),
            _ => continue,
        };
        flame(v.at(plot.p) + Quat::from_rotation_y(plot.yaw) * local, 0.57);
    }
}

impl Canvas<'_> {
    pub(super) fn weather(&mut self) {
        let sky = Sky::over(self.g);
        lanterns(self.g, self.view, &sky, |p, k| {
            let o = p + vec3(0., self.view.angle.sin(), self.view.angle.cos()) * 0.23;
            self.glint(o, 0.66, translucent(shade(rgb(0xffa436), 2.1), 0.44 * k));
            self.glint(o, 0.21, translucent(shade(rgb(0xffdd87), 4.7), 0.72 * k));
        });
        let center = (self.view.focus.xz() / 4.).floor().as_ivec2();
        let wide = (self.view.span * self.view.aspect * 0.125).ceil() as i32 + 2;
        let deep = (self.view.span * 0.125 / self.view.angle.sin()).ceil() as i32 + 3;
        for x in -wide..=wide {
            for z in -deep..=deep + 2 {
                let cell = center + ivec2(x, z);
                let mut rng = Dice(
                    (cell.x as u64)
                        .wrapping_mul(9451)
                        .wrapping_add_signed(cell.y as i64),
                );
                let corner = cell.as_vec2() * 4.;
                if sky.rain > 0. {
                    self.rain(corner, &mut rng, sky.rain);
                } else if rng.pick(3) == 0 || sky.moon + sky.sunset > 0. {
                    let a = (self.t * rng.range(0.16, 0.32) + rng.range(0., 1.)).fract();
                    let q = corner + vec2(rng.range(0., 4.), rng.range(0., 4.));
                    let wind = 2.2 + 5.6 * sky.sunset;
                    let p = q + vec2(a * wind, (a * TAU + q.x).sin() * 0.74);
                    let lift =
                        0.74 + 0.64 * (a * TAU).sin() + rng.range(0., 2.4) + 1.84 * sky.sunset * a;
                    let o = self.v.at(p) + Vec3::Y * lift;
                    let color = if sky.moon > 0. {
                        rgb(0x86ffbb)
                    } else if sky.sunset > 0. {
                        rgb(0xff8d29)
                    } else {
                        rgb(0xfff9ce)
                    };
                    let glow = sky.moon + sky.sunset;
                    let size = (PI * a).sin() * (0.025 + 0.009 * glow);
                    self.mesh.stone(
                        o,
                        vec3(size, size * (1. + sky.sunset), size),
                        3,
                        translucent(shade(color, 1. + 3.6 * glow), 0.68),
                    );
                    if glow > 0. {
                        self.glint(o, size * 6.7, translucent(color, glow * 0.36));
                    }
                }
            }
        }
    }

    fn rain(&mut self, corner: Vec2, rng: &mut Dice, strength: f32) {
        let color = rgb(0xb8e8ff);
        let gust = 0.24 + 0.062 * (self.t * 1.83 + corner.y * 0.037).sin();
        let width = Vec3::X * (self.view.span * 0.00055).clamp(0.004, 0.014);
        for _ in 0..11 {
            let hit = corner + vec2(rng.range(0., 4.), rng.range(0., 4.));
            let t = (self.t * rng.range(1.43, 1.91) + rng.range(0., 1.)).fract();
            let surface = floor(self.v, hit);
            let alpha = strength * rng.range(0.12, 0.34);
            if t < 0.84 {
                let dir = vec3(-gust, 1., -0.07);
                let base = surface + dir * ((0.84 - t) * 10.);
                let tip = base + dir * rng.range(0.28, 0.61);
                self.mesh
                    .tri(base - width, tip, base + width, translucent(color, alpha));
            } else {
                let u = (t - 0.84) * 6.25;
                let rise = Vec3::Y * (u * (1. - u) * 0.48);
                let streak = translucent(color, alpha * (1. - u));
                for d in [-1., 1.] {
                    let p = surface + Vec3::X * (d * u * 0.16);
                    self.mesh.tri(p - width, p + rise, p + width, streak);
                }
            }
        }
    }
}
