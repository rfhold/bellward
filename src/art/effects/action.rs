use super::*;

fn blend(a: Paint, b: Paint, t: f32) -> Paint {
    std::array::from_fn(|i| a[i].lerp(b[i], t.clamp(0., 1.)))
}

#[derive(Default)]
pub(in crate::art) struct Trail {
    history: std::collections::VecDeque<(f32, Transform)>,
    previous: f32,
}

impl Trail {
    pub(super) fn draw(
        &mut self,
        fx: &mut Canvas,
        h: &Hero,
        kit: &crate::gear::Kit,
        grip: Option<Transform>,
        other: bool,
    ) {
        let reach = match kit.weapon {
            Item::Sword => 1.044,
            Item::Greatsword => 1.405,
            Item::Hammer | Item::Cinderheart => 0.832,
            _ => 0.,
        };
        let Some(grip) = grip.filter(|_| {
            reach > 0.
                && !h.down
                && h.vault == 0.
                && h.swing > 0.
                && h.beam == 0.
                && h.stroke != Stroke::Bash
        }) else {
            self.history.clear();
            return;
        };
        let now = fx.t;
        let time = SWING_TIME - h.swing;
        let finish = h.stroke == Stroke::Slam;
        let life = if finish { 0.14 } else { 0.109 };
        if self.previous > time
            || self.history.back().is_some_and(|&(t, pose)| {
                now < t || pose.translation.distance_squared(grip.translation) > 5.
            })
        {
            self.history.clear();
        }
        self.previous = time;
        while self.history.front().is_some_and(|(t, _)| now - t > life) {
            self.history.pop_front();
        }
        if self.history.back().is_none_or(|&(t, _)| now - t > 0.002) && time < 0.203 {
            self.history.push_back((now, grip));
        }
        let tint = if other {
            0xff6535
        } else if kit.weapon == Item::Cinderheart || kit.rune() == Some(Item::Ember) {
            0xff5117
        } else if kit.rune() == Some(Item::Silk) {
            0x58ebff
        } else if h.stroke == Stroke::Backhand {
            0xffb438
        } else {
            0xffdc83
        };
        let edge = shade(rgb(0xfffaed), 4.9);
        let light = shade(rgb(tint), 3.45);
        let fade = ((time - 0.012) * 23.).clamp(0., 1.) * (h.swing * 9.1).min(1.);
        let energy = if finish { 1.33 } else { 1. };
        for (&(ta, a), &(tb, b)) in self.history.iter().zip(self.history.iter().skip(1)) {
            let start = ordnance::point(a, reach);
            let stop = ordnance::point(b, reach);
            let n = (start.distance(stop) / 0.18).ceil().clamp(1., 10.) as usize;
            let sample = |u: f32| {
                let root = a.translation.lerp(b.translation, u);
                let axis = a.rotation.slerp(b.rotation, u) * vec3(-0.45, 0.59, 0.67).normalize();
                let age = (now - ta.lerp(tb, u)) / life;
                let strength = fade * (1. - age).max(0.).powf(1.15);
                let tip = root + axis * reach * grip.scale.x;
                (tip, axis, strength)
            };
            for i in 0..n {
                let (p, x, k) = sample(i as f32 / n as f32);
                let (q, y, l) = sample((i + 1) as f32 / n as f32);
                let width = reach * energy;
                for (length, col, alpha) in [
                    (-0.83, light, 0.56),
                    (0.58, light, 0.37),
                    (-0.117, edge, 0.95),
                    (0.07, edge, 0.9),
                ] {
                    let end = translucent(col, 0.);
                    fx.gradient(
                        [p, q, q + y * length * width, p + x * length * width],
                        [
                            translucent(col, k * alpha),
                            translucent(col, l * alpha),
                            end,
                            end,
                        ],
                    );
                }
                let band = 0.19 * width;
                fx.mesh.quad(
                    p - x * band,
                    q - y * band,
                    q - y * (band + 0.024),
                    p - x * (band + 0.024),
                    translucent(edge, k * 0.62),
                );
            }
            let speed = (start.distance(stop) / ((tb - ta) * 34.)).min(1.);
            let (p, d, k) = sample(0.);
            let dust = (now - ta) * 6.9;
            let drift = (d + Vec3::Y * (ta * 94.).sin()) * dust;
            fx.streak(
                p + drift * 0.53,
                p + drift,
                0.04,
                translucent(light, k * speed),
            );
            fx.glint(p + drift, 0.116 * k, translucent(edge, speed));
        }
        if time < 0.225 {
            let tip = ordnance::point(grip, reach);
            let bright = fade * ((0.225 - time) * 14.).min(1.);
            fx.star(tip, 0.43 * bright * energy, light);
            fx.streak(ordnance::point(grip, 0.19), tip, 0.074 * bright, light);
        }
    }
}

impl Canvas<'_> {
    fn across(&self, d: Vec3) -> Vec3 {
        let (s, c) = self.view.angle.sin_cos();
        d.cross(vec3(0., s, c)).normalize_or(Vec3::X)
    }

    pub(super) fn gradient(&mut self, corners: [Vec3; 4], paint: [Paint; 4]) {
        let base = self.mesh.points.len() as u32;
        self.mesh.points.extend(corners.map(|p| p.to_array()));
        self.mesh.normals.extend([[0., 1., 0.]; 4]);
        self.mesh.colors.extend(paint);
        self.mesh
            .indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    pub(super) fn streak(&mut self, p: Vec3, q: Vec3, thickness: f32, color: Paint) {
        let d = q - p;
        let w = self.across(d) * thickness;
        let a = translucent(color, 0.);
        let mid = p + d * 0.72;
        for s in [-1., 1.] {
            self.gradient([p, mid, mid + w * s, p + w * s * 0.12], [a, color, a, a]);
            self.gradient([mid, q, q, mid + w * s], [color, color, a, a]);
        }
    }

    pub(super) fn star(&mut self, p: Vec3, size: f32, paint: Paint) {
        let up = vec3(0., self.view.angle.cos(), -self.view.angle.sin());
        self.glint(p, size * 0.76, translucent(paint, 0.52));
        self.soft(
            p,
            (Vec3::X + up * 0.09) * size,
            up * size * 0.052,
            shade(paint, 2.5),
        );
        self.soft(
            p,
            Vec3::X * size * 0.058,
            (up - Vec3::X * 0.09) * size * 0.51,
            shade(paint, 1.9),
        );
        self.glint(p, size * 0.22, shade(rgb(0xfffff9), 5.7));
    }

    pub(super) fn laser(&mut self, h: &Hero, grip: Transform, weapon: Item, other: bool) {
        let reach = match weapon {
            Item::Moonspool | Item::Retort => 0.09,
            Item::Hammer | Item::Cinderheart => 0.67,
            Item::Tidefork | Item::Greatsword => 1.18,
            _ => 0.9,
        };
        let from = ordnance::point(grip, reach);
        let to = h.beam_end;
        let d = to - from;
        let r = (0.097 + 0.046 * h.beam_heat)
            * (0.92 + 0.08 * (self.t * 51.).sin())
            * (h.beam / 0.064).min(1.);
        let inner = shade(rgb(0xd9ffff), 6.);
        let plasma = shade(rgb(0x41eaff), 3.2);
        let outer = shade(rgb(if other { 0xff6337 } else { 0x326aff }), 2.65);
        let w = self.across(d);
        let deep = w.cross(d.normalize_or(Vec3::Z));
        for (size, alpha, paint) in [(5.2, 0.18, outer), (2.2, 0.53, plasma), (0.63, 0.98, inner)] {
            let side = w * (r * size);
            let edge = translucent(paint, 0.);
            let center = translucent(paint, alpha);
            for v in [side, -side] {
                self.gradient([from, to, to + v, from + v], [center, center, edge, edge]);
            }
        }
        self.mesh.taper(from, to, [r * 0.27, r * 0.4], 6, inner);
        let n = (d.length() * 3.4).ceil().clamp(9., 90.) as usize;
        for j in 0..2 {
            let at = |u: f32| {
                let (s, c) = (u * d.length() * 2.2 - self.t * 25. + j as f32 * PI).sin_cos();
                from + d * u
                    + (w * s + deep * c)
                        * r
                        * (1.68 + (u * 19. - self.t * 16.).sin() * 0.61)
                        * (PI * u).sin()
            };
            for i in 0..n {
                let a = i as f32 / n as f32;
                let b = (i + 1) as f32 / n as f32;
                let col = translucent(plasma, 0.41 + 0.35 * (self.t * 42. - a * 39.).sin());
                let x = w * r * 0.124;
                self.mesh
                    .quad(at(a) - x, at(a) + x, at(b) + x, at(b) - x, col);
            }
        }
        for i in 0..17 {
            let u = (self.t * 2.84 + i as f32 * 0.618).fract();
            let pos = from + d * u + w * r * (i as f32 * 1.73).sin() * 3.4;
            self.streak(pos - d * 0.074, pos, 0.021, plasma);
        }
        self.star(from, r * 6.4, plasma);
        self.star(to, r * 8.6, inner);
    }

    pub(super) fn fireball(&mut self, m: Missile, sockets: &ordnance::Sockets) {
        let hot = shade(rgb(0xff9025), 4.);
        let red = shade(rgb(0xff2d06), 3.3);
        let gold = shade(rgb(0xffeb78), 4.5);
        let core = shade(rgb(0xfffadb), 5.5);
        let p = sockets.shot(m, m.t);
        let path = |u: f32| sockets.shot(m, (m.t - u * 0.146 / m.duration).max(0.));
        let d = (p - path(0.28)).normalize_or(Vec3::X);
        let x = self.across(d);
        let y = d.cross(x);
        let radius = 0.36 + 0.023 * (self.t * 34.).sin();
        self.shadow(p.xz(), 0.52, 0.47);
        self.soft(
            floor(self.v, p.xz()),
            Vec3::X * 1.55,
            Vec3::Z * 1.55,
            translucent(red, 0.34),
        );
        // Layer the cool wake first, so the leading edge stays incandescent.
        for i in (0..18).rev() {
            let u = i as f32 / 18.;
            let q = path(u);
            let strength = (1. - u).powi(2);
            let offset = (self.t * 31. + i as f32 * 0.41).cos() * radius * 0.67 * u;
            let pos = q + Vec3::Y * u * u * 0.52 + x * offset;
            self.glint(pos, radius * (2.8 - u), translucent(red, 0.27 * strength));
            self.glint(
                pos,
                radius * (1.47 - u),
                translucent(blend(hot, red, u), strength),
            );
        }
        for k in 0..13 {
            let phi = k as f32 * 2.4 + self.t * (if k % 2 == 0 { 9. } else { -6. });
            let len = 0.42 + (k as f32 * 0.56 + self.t * 13.).sin() * 0.34;
            let tongue = |u: f32| {
                let (s, c) = (phi + u * 3.7).sin_cos();
                path(u * len)
                    + (x * s + y * c) * (radius * (0.64 + 0.84 * u + 0.2 * (u * 11. + phi).sin()))
            };
            for i in 0..10 {
                let u = i as f32 / 10.;
                let q = tongue(u);
                let b = tongue(u + 0.1);
                let w = x * radius * (1. - u) * 0.61;
                let paint = blend(gold, red, (u + 0.2) * 1.14);
                self.gradient(
                    [q - w, b - w * 0.83, b + w * 0.83, q + w],
                    [
                        translucent(paint, 0.),
                        translucent(paint, 0.),
                        translucent(paint, (1. - u) * 0.67),
                        translucent(paint, (1. - u) * 0.74),
                    ],
                );
            }
            let u = (k as f32 * 0.382 + self.t * 3.16).fract();
            let e = path(u * 1.14) + (x * phi.cos() + y * phi.sin()) * u * 0.83;
            self.streak(e + d * 0.42, e, 0.035 * (1. - u), gold);
        }
        self.glint(p, 1.08, translucent(red, 0.33));
        self.glint(p, radius * 1.49, hot);
        self.glint(p + d * 0.043, radius, core);
        self.glint(p + d * 0.09, radius * 0.61, core);
    }

    pub(super) fn detonate(&mut self, f: &Fx, rng: &mut Dice) {
        let t = f.age / f.life;
        let a = 1. - t;
        let r = f.radius;
        let center = self.v.at(f.p) + Vec3::Y * f.height.max(0.28);
        let hot = shade(rgb(0xff9a24), 3.9);
        let red = shade(rgb(0xff3908), 3.25);
        let white = shade(rgb(0xfff5ba), 6.5);
        let d = 1. - a.powi(6);
        let smoke = rgb(0x412731);
        let reach = r * d;
        self.soft(
            floor(self.v, f.p),
            Vec3::X * reach,
            Vec3::Z * reach,
            translucent(smoke, 0.65 * a),
        );
        for k in 0..19 {
            let dir = circle(k as f32 * 0.618);
            let spread = rng.range(0.62, 1.12);
            let size = rng.range(0.12, 0.25) * r;
            let p = floor(self.v, f.p + dir * spread * reach);
            self.soft(
                p + Vec3::Y * (0.27 + t * 0.54),
                ground(dir.perp() * size, 0.),
                Vec3::Y * size,
                translucent(rgb(0x98604a), a * 0.61),
            );
        }
        // Fast outward jets turn into rolling, backlit smoke.
        for k in 0..33 {
            let dir = circle(k as f32 * 0.618 + rng.range(-0.037, 0.037));
            let speed = rng.range(0.89, 1.67);
            let altitude = rng.range(0.12, 0.99);
            let spread = rng.range(0.23, 0.84) * (1. - altitude * 0.57);
            let extent = rng.range(0.18, 0.42);
            let u = (t * speed).min(1.);
            let life = 1. - u;
            let v = 1. - life.powi(4);
            let shock = ground(dir * spread * 0.95, altitude * 0.59);
            let q = center + shock * (v * r) + vec3(t * 0.68, t * t * r * 0.39, 0.);
            let puff = r * extent * (v * 0.68 + t * 0.73 + 0.19);
            let warm = blend(rgb(0xbb5022), smoke, u * 2.8);
            self.glint(q, puff * 1.34, translucent(warm, life * 0.62));
            self.glint(
                q + Vec3::Y * puff * 0.26,
                puff,
                translucent(rgb(0x68535b), life * 0.51),
            );
            let fire = (1. - u * 1.75).max(0.);
            if fire > 0. {
                self.glint(q, puff * 1.27, translucent(red, fire * 0.82));
                self.glint(
                    q - shock * 0.3,
                    puff * 0.95,
                    translucent(blend(hot, red, u * 1.91), fire),
                );
                self.streak(
                    center + shock * r * v * 0.24,
                    q,
                    fire * extent * 1.72,
                    translucent(hot, fire),
                );
            }
        }
        for k in 0..68 {
            let dir = circle(k as f32 * 0.618 + rng.range(-0.048, 0.048));
            let vel = ground(dir * rng.range(0.47, 1.32), rng.range(0.1, 1.31));
            let size = rng.range(0.016, 0.056);
            let u = (t * rng.range(1., 2.7)).min(1.);
            let at =
                |u: f32| center + vel * r * (1. - (1. - u).powi(2)) - Vec3::Y * (r * u * u * 1.2);
            let q = at(u);
            if u >= 1. || q.y < self.v.floor(q.xz()) {
                continue;
            }
            let prev = at((u - 0.13).max(0.));
            let col = blend(white, red, u);
            self.streak(prev, q, size * 1.6, col);
            self.glint(q, size * 3., col);
            if k % 5 == 0 {
                self.mesh
                    .stone(q, vec3(1., 1.23, 0.95) * size * 2.2, 6, rgb(0x442a25));
            }
        }
        let burst = a.powi(5);
        self.glint(center, reach * 1.13, translucent(red, burst * 0.69));
        self.glint(
            center + Vec3::Y * t * 1.8,
            r * 0.56,
            translucent(white, burst),
        );
        self.star(center, r * 1.48 * a.powi(8), hot);
    }

    pub(super) fn scatter(&mut self, f: &Fx, rng: &mut Dice) {
        let t = f.age / f.life;
        let r = f.radius;
        let q = self.v.at(f.p) + Vec3::Y * f.height.max(0.04);
        let dir = (f.end - f.p).normalize_or(Vec2::X);
        let lash = matches!(f.effect, Effect::Splash);
        let skid = matches!(f.effect, Effect::Skid);
        let wet = self.v.water(f.p);
        let gravel = matches!(f.effect, Effect::Fracture | Effect::Timber)
            || (matches!(f.effect, Effect::Crater) && !wet);
        let tint = if wet && !lash {
            rgb(0xb7edff)
        } else {
            rgb(color(f.tint))
        };
        let hot = shade(tint, 3.5);
        let alpha = 1. - t;
        if lash {
            self.glint(q, r * 0.69, translucent(hot, alpha.powi(4)));
            self.star(q, r * alpha.powi(6), hot);
        }
        if !wet && matches!(f.effect, Effect::Crater) {
            self.fissure(f, rng);
        }
        let n = if gravel {
            28
        } else if lash {
            25
        } else {
            12
        };
        for i in 0..n {
            let u = (t * rng.range(1., 1.82)).min(1.);
            let width = rng.range(0.015, 0.063);
            let spread = rng.range(0.3, 1.1);
            let speed = rng.range(0.35, 1.42);
            let mut side = circle(i as f32 * 0.618 + width);
            if lash {
                side = (side + dir * 0.67).normalize_or(dir)
            }
            if skid {
                side = dir * 1.43 + side * 0.69;
            }
            let high = if gravel {
                1.72
            } else if skid {
                0.28
            } else {
                0.7
            };
            let lift = high * speed;
            let floor_pos = floor(self.v, f.p + side * r * spread);
            let arc =
                |k: f32| q.lerp(floor_pos, 1. - (1. - k).powi(2)) + Vec3::Y * (k * PI).sin() * lift;
            let p = arc(u);
            let prev = arc((u - 0.14).max(0.));
            let size = width * (1. - u * u);
            if size < 0.001 {
                continue;
            }
            if !lash && i % 3 == 0 {
                let dust = ground(side * size * (5. + u * 13.), 0.);
                let col = if wet { tint } else { rgb(0xb99674) };
                self.soft(p, dust, Vec3::Y * size * 7., translucent(col, 0.48 * alpha));
            }
            if gravel && i % 2 == 0 {
                let wood = matches!(f.effect, Effect::Timber)
                    || f.tint == Tint::Gold && matches!(f.effect, Effect::Fracture);
                let paint = if wood {
                    [0x734333, 0xb68049, 0x563d32]
                } else {
                    [0x715752, 0x5b535a, 0x94806a]
                };
                let scale = size * r.min(3.2);
                if wood {
                    let axis = ground(side, (i as f32 + u * 14.).sin()) * scale * 1.83;
                    self.mesh.taper(
                        p - axis,
                        p + axis,
                        [0.43 * scale, 0.25 * scale],
                        5,
                        rgb(paint[i % 3]),
                    );
                } else {
                    self.mesh.stone(
                        p,
                        vec3(scale, scale * 1.57, scale * 0.87),
                        7,
                        rgb(paint[i % 3]),
                    );
                }
            } else if lash || wet || matches!(f.effect, Effect::Crater | Effect::Launch) {
                self.streak(prev, p, size * 1.54, hot);
                self.glint(p, size * 2.3, hot);
                if lash && i % 3 == 0 {
                    let bright = shade(rgb(0xfffce6), 2.54);
                    self.mesh
                        .taper(prev, p, [size * 0.14, size * 0.63], 5, bright);
                }
            } else {
                self.mesh.stone(p, Vec3::splat(size), 5, rgb(0x9e765b));
            }
        }
    }

    fn fissure(&mut self, f: &Fx, rng: &mut Dice) {
        let t = f.age / f.life;
        let a = 1. - t;
        let col = shade(rgb(color(f.tint)), 3.);
        let r = f.radius;
        let pos = floor(self.v, f.p);
        self.soft(pos, Vec3::X * r, Vec3::Z * r, translucent(col, a.powi(5)));
        for i in 0..12 {
            let dir = circle(i as f32 / 12. + rng.range(-0.031, 0.031));
            let width = ground(dir.perp(), 0.);
            let mut last = pos;
            let radius = r * rng.range(0.59, 1.08);
            for j in 1..=9 {
                let k = j as f32 / 9.;
                let q = floor(
                    self.v,
                    f.p + (dir * k + dir.perp() * rng.range(-0.065, 0.065)) * radius,
                );
                let w = width * (1. - k * 0.83) * a;
                if k <= (1. - a.powi(8)) {
                    self.mesh.quad(
                        last - w * 0.13,
                        last + w * 0.13,
                        q + w * 0.09,
                        q - w * 0.09,
                        translucent(rgb(0x30182a), a),
                    );
                    self.mesh.quad(
                        last - w * 0.046,
                        last + w * 0.046,
                        q + w * 0.029,
                        q - w * 0.029,
                        translucent(col, a),
                    );
                    let pulse = (1. - (t - k * 0.17) * 3.1).clamp(0., 1.);
                    self.glint(q, 0.38 * pulse, translucent(col, pulse * 0.59));
                }
                last = q;
            }
            let lift = rng.range(0.31, 1.23) * r;
            let q = pos + ground(dir * radius * 0.45, 0.);
            self.streak(
                q + ground(dir * 0.82, lift) * t,
                q + ground(dir * 1.53, lift) * (1. - a.powi(3)),
                0.24 * a,
                translucent(col, a.powi(3)),
            );
        }
        self.star(pos + Vec3::Y * 0.23, r * a.powi(6), col);
    }

    pub(super) fn aerial(&mut self, h: &Hero, other: bool) {
        let u = 1. - h.vault / VAULT_TIME;
        let glow = shade(rgb(if h.second_jump { 0x47f5ff } else { 0xffce63 }), 3.);
        let target = floor(self.v, h.landing);
        let p = ground(h.p, h.foot_y(self.v));
        let speed = h.velocity.normalize_or(h.face);
        let up = ((target.y - h.arc_base) / (1. - u).max(0.01)).clamp(-9., 9.);
        let arc = if h.second_jump { 2.12 } else { 2.52 };
        let fade = (u * PI).sin().max(0.).sqrt();
        for j in 0..3 {
            let at = |a: f32| {
                let t = u - a;
                let y = (up + 4. * arc * (1. - u - t)) * a;
                let offset = if h.second_jump {
                    circle(t + 0.33 * j as f32)
                } else {
                    speed.perp() * (j as f32 - 1.)
                };
                p + ground(
                    offset * (0.32 + 0.24 * fade) - h.velocity * a * VAULT_TIME,
                    0.84 - y + 0.17 * (j as f32 - 1.),
                )
            };
            for i in 0..10 {
                let k = i as f32 / 10.;
                let w = Vec3::Y * 0.058 * fade * (1. - k);
                let a = at(k * u.min(0.29));
                let b = at((k + 0.1) * u.min(0.29));
                let col = translucent(glow, (1. - k) * fade * 0.56);
                let edge = translucent(glow, 0.);
                self.gradient([a, b, b + w, a + w], [col, col, edge, edge]);
                self.gradient([a, b, b - w, a - w], [col, col, edge, edge]);
            }
        }
        if h.diving {
            if other {
                self.danger(
                    h.landing,
                    if h.second_jump { 4.85 } else { 3.7 },
                    rgb(0xff481e),
                    u,
                );
            }
            for i in 0..11 {
                let phi = i as f32 * 0.618;
                let t = (self.t * 3.45 + phi).fract();
                let dir = ground(circle(phi), 0.);
                let a = p + dir * 0.92 + Vec3::Y * 1.8;
                self.streak(
                    a.lerp(target, t * 0.72),
                    a.lerp(target, t),
                    0.061,
                    translucent(glow, fade),
                );
            }
        }
    }

    pub(super) fn danger(&mut self, p: Vec2, r: f32, color: Paint, progress: f32) {
        let u = progress.clamp(0., 1.);
        let alpha = (0.25 + 0.42 * u) * color[3];
        let hot = shade(color, 1.55);
        let pulse = 0.84 + 0.16 * (self.t * 15.).sin();
        let center = floor(self.v, p);
        self.soft(center, Vec3::X * r, Vec3::Z * r, translucent(hot, alpha));
        // A few tongues of light at the edge keep the danger radius readable.
        for j in 0..15 {
            let d = circle(j as f32 * 0.618);
            let phase = (j as f32 * 3.174 + self.t * 2.03).fract();
            let at = floor(self.v, p + d * r * (0.97 - 0.2 * phase));
            let len = (0.17 + 0.23 * (phase * PI).sin()) * pulse;
            self.soft(
                at,
                ground(d.perp() * len * r * 0.74, 0.),
                ground(d * r * 0.17, 0.),
                translucent(hot, alpha * pulse),
            );
            self.streak(
                at,
                at + ground(-d * 0.24, phase * 0.29),
                0.042,
                translucent(hot, alpha * phase),
            );
        }
    }

    pub(super) fn dash(&mut self, f: &Fx, rng: &mut Dice) {
        let p = floor(self.v, f.p);
        let q = floor(self.v, f.end);
        let side = ground((f.end - f.p).normalize_or_zero().perp(), 0.);
        let t = f.age / f.life;
        let fade = (1. - t).powi(2);
        let front = if f.tint == Tint::White {
            (1.4 * t + 0.09).min(1.)
        } else {
            1.
        };
        let color = shade(rgb(color(f.tint)), 2.4);
        for i in 0..12 {
            let angle = rng.range(0., TAU);
            let spread = side * angle.cos() + Vec3::Y * angle.sin();
            let lift = if f.tint == Tint::Toxic { 1.9 } else { 0.21 };
            let at = |u: f32| {
                let arc = (u * PI).sin();
                p.lerp(q, u)
                    + Vec3::Y * (0.74 + lift * arc)
                    + spread * (0.36 + 0.21 * arc + t * 0.41)
            };
            let tip = front * rng.range(0.6, 1.);
            let back = (tip - rng.range(0.13, 0.53) * (1. - t)).max(0.);
            let width = rng.range(0.026, 0.139) * fade;
            let col = translucent(color, fade * 0.63);
            let mid = back.lerp(tip, 0.57);
            self.streak(at(back), at(mid), width * 0.67, col);
            self.streak(at(mid), at(tip), width, col);
            if i % 3 == 0 {
                self.glint(at(tip), 0.093 * fade, col);
            }
        }
    }

    pub(super) fn contact(&mut self, f: &Fx, stroke: Stroke, rng: &mut Dice) {
        let t = f.age / f.life;
        let a = 1. - t;
        let p = self.v.at(f.p) + Vec3::Y * f.height;
        let d = (f.p - f.end).normalize_or(Vec2::X);
        let forward = ground(d, 0.);
        let side = ground(d.perp(), 0.);
        let r = f.radius;
        let cut = match stroke {
            Stroke::Slam => forward * 0.37 - Vec3::Y,
            Stroke::Backhand => side + Vec3::Y * 0.55,
            Stroke::Bash => forward + Vec3::Y * 0.38,
            _ => -side - Vec3::Y * 0.37,
        };
        let hot = shade(rgb(color(f.tint)), 3.52);
        let bright = shade(rgb(0xfff7df), 5.);
        let flash = a.powi(5) * r;
        self.glint(p, 0.75 * flash, translucent(hot, 0.72));
        self.glint(p, 0.28 * flash, bright);
        let reach = p.distance(self.v.at(f.end) + Vec3::Y);
        if reach > 1.65 {
            let tip = p - forward * (reach - 1.65);
            self.streak(tip, p + cut * 0.21, flash * 0.19, hot);
        }
        for i in 0..21 {
            let velocity = cut * rng.range(-0.27, 0.99)
                + side * rng.range(-0.57, 0.57)
                + ground(d * rng.range(-0.71, 0.95), rng.range(-0.58, 1.19));
            let u = (t * rng.range(1., 1.92)).min(1.);
            let width = rng.range(0.018, 0.059) * (1. - u) * r;
            if u >= 1. {
                continue;
            }
            let at = |v: f32| p + (velocity * (1. - (1. - v).powi(3)) - Vec3::Y * v * v * 0.48) * r;
            let col = blend(bright, hot, u * 2.3);
            let q = at(u);
            self.streak(at((u - 0.21).max(0.)), q, width, col);
            if i % 3 == 0 {
                self.glint(q, width * 2.81, col);
            }
        }
    }

    pub(super) fn blade(&mut self, f: &Fx, stroke: Stroke) {
        let t = f.age / f.life;
        let p = self.v.at(f.p);
        let dir = (f.end - f.p).normalize_or(Vec2::X);
        let hot = shade(rgb(color(f.tint)), 3.);
        let white = shade(rgb(0xfffaeb), 4.2);
        let rim = blend(
            rgb(0xff6716),
            hot,
            if f.tint == Tint::Frost { 0.82 } else { 0.13 },
        );
        let spin = stroke == Stroke::Whirl;
        let slam = stroke == Stroke::Slam;
        let bash = stroke == Stroke::Bash;
        let fade = (1. - t * t).sqrt();
        let head = 1.15 - (1. - t).powi(2) * 1.03;
        let location = |u: f32| {
            let travel = if bash { 1. - u } else { u };
            let angle = if spin {
                travel * TAU - 1.42
            } else if slam {
                0.47 - u * 0.76
            } else {
                (travel - 0.5) * 3.07
            };
            let d = dir.rotate(Vec2::from_angle(angle));
            let h = if slam {
                1.16 + (u * 1.73 + 0.12).cos() * 1.82
            } else if spin {
                1.06 + 0.45 * (angle + 0.62).sin()
            } else if bash {
                0.31 + 1.22 * u
            } else {
                1.73 - 1.34 * u
            };
            let stretch = if slam {
                (u * 1.62 + 0.052).sin()
            } else {
                0.99 - 0.065 * (angle * 1.45).sin()
            };
            let r = f.radius * (0.29 + 0.71 * (1. - (1. - t).powi(3))) * stretch;
            let a = p + ground(d * r, h.max(0.08));
            let tilt = if slam {
                (p + Vec3::Y - a).normalize_or(Vec3::Y)
            } else {
                ground(-d, if bash { -0.26 } else { 0.38 })
            };
            let alpha =
                ((head - u) * 7.).clamp(0., 1.) * (1. - (head - u) * 1.12).max(0.).powf(1.5);
            (a, tilt * (u * PI).sin().max(0.).sqrt() * fade, alpha * fade)
        };
        let n = if spin { 96 } else { 54 };
        for i in 0..n {
            let (a, x, k) = location(i as f32 / n as f32);
            let (b, y, l) = location((i + 1) as f32 / n as f32);
            if k + l <= 0.002 {
                continue;
            }
            for (inner, outer, c, opacity) in [
                (-0.27, 0., rim, 0.43),
                (1.06, 0., rim, 0.33),
                (0.61, 0., hot, 0.65),
                (0.123, 0., white, 1.0),
            ] {
                let e = translucent(c, 0.);
                self.gradient(
                    [a + x * inner, b + y * inner, b + y * outer, a + x * outer],
                    [
                        e,
                        e,
                        translucent(c, opacity * l),
                        translucent(c, opacity * k),
                    ],
                );
            }
            for side in [-0.16, 0.34, 0.57] {
                let depth = side + 0.08 * (i as f32 * 0.075 + side * 13.).sin();
                let col = translucent(hot, 0.65 * k);
                let w = 0.031 * (1. - side.abs());
                self.mesh.quad(
                    a + x * depth,
                    b + y * depth,
                    b + y * (depth + w),
                    a + x * (depth + w),
                    col,
                );
            }
            if i % 2 == 0 {
                let factor = (i as f32 * 12.13).cos();
                let tail = (a - p).normalize_or(Vec3::X) + Vec3::Y * factor * 0.56;
                let to = a + tail * t * (0.41 + factor * 0.57);
                self.streak(a, to, 0.044 * k, hot);
                self.glint(to, 0.16 * k, white);
            }
        }
        let tip = location((head - 0.09).clamp(0., 1.)).0;
        self.star(tip, 0.64 * fade.powi(3), hot);
    }
}
