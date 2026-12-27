use crate::{
    draw::*,
    sim::{
        DOME_HEIGHT, DT, Effect, GUARD_ANGLE, GUARD_BASE, GUARD_HEIGHT,
        Kind::*,
        NOVA_RADIUS, NOVA_TRAVEL, Snapshot,
        Spell::{self, *},
        WARD_FLOOR,
        memory::Wear,
        rules,
    },
    spells::beam::{GOLD, PINK, smooth},
};
use glam::{Vec3, vec3, vec4};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const HONEY: Vec3 = vec3(1., 0.36, 0.009);
/// Ticks a weak spot takes to close.
const WEAR_HEAL: f32 = 66.;
const HOT: Vec3 = vec3(3.6, 2.15, 0.64);

#[derive(Clone, Copy)]
struct Impact {
    point: Vec3,
    age: f32,
    sustained: bool,
    nova: bool,
    sky: bool,
    fire: bool,
}

/// A count of ticks as this picture shows it.
fn shown(count: u32, state: &Snapshot) -> f32 {
    (count as f32 - state.lag).max(0.)
}

fn beam_energy(age: f32) -> f32 {
    0.54 + 0.46 * (-age * 9.).exp()
}

impl Impact {
    fn energy(self) -> f32 {
        if self.sustained {
            beam_energy(self.age)
        } else {
            1. - smooth(self.age * 2.95)
        }
    }

    fn travel(self) -> f32 {
        if self.sustained {
            self.age % 0.46
        } else {
            self.age
        }
    }
    fn flex(self, p: Vec3, normal: Vec3) -> Vec3 {
        let age = self.travel();
        let t = p.distance(self.point);
        let pulse = age * if self.nova { 11. } else { 7.8 };
        let compression = (-t * t * 1.86).exp()
            * if self.sustained {
                0.128 + 0.059 * (self.age * 24.).cos()
            } else {
                0.27 * (-self.age * 9.).exp()
            };
        let phase = t - pulse;
        let shock = (phase * 7.).cos() * (-phase * phase * 2.5).exp() * (1. - smooth(age * 2.7));
        let shift = compression + shock * if self.nova { 0.21 } else { 0.124 };
        p - normal * shift * smooth(p.y * 4.)
    }
}

fn contact(v: Effect, state: &Snapshot) -> Option<Impact> {
    let key = (v.owner, v.born);
    for hit in state.effects.iter().rev().filter(|s| s.struck == Some(key)) {
        let (at, age, sustained) = match hit.kind {
            Ray(s) | Tail(s) if hit.arrived() => (
                hit.b,
                shown(hit.contact_ticks, state) * DT,
                matches!(s, Beam | Fire | Breath | Chain),
            ),
            OrbWard | Ricochet | Hit(Spark | Inferno) => (hit.a, hit.age, false),
            Hit(Strike) if hit.age < 0.39 => (hit.a, hit.age, false),
            _ => continue,
        };
        return Some(Impact {
            point: pos(
                at,
                hit.lift - v.lift + if hit.height > 0. { hit.height } else { 1.29 },
            ),
            age,
            sustained,
            nova: false,
            sky: matches!(hit.kind, Hit(Strike)),
            fire: matches!(
                hit.kind,
                Ray(Fire | Breath) | Tail(Fire | Breath) | Hit(Spark | Inferno)
            ),
        });
    }
    for cut in state.cover.iter().rev() {
        if (cut.ward.owner, cut.ward.born) != key {
            continue;
        }
        let ward = cut.ward;
        let delta = cut.wave.a - ward.a;
        let point = if matches!(ward.kind, Ward(Dome | Shield)) {
            let len = delta.length().max(0.001);
            let r = ward.radius();
            let angle = if cut.near > len - r {
                ((len * len + r * r - cut.near.powi(2)) / (2. * len * r))
                    .clamp(-1., 1.)
                    .acos()
            } else {
                0.
            };
            let direction = if matches!(ward.kind, Ward(Shield)) {
                let offset = ward.b.angle_to(delta);
                ward.b.rotate(circle(
                    (offset - angle * offset.signum()).clamp(-GUARD_ANGLE, GUARD_ANGLE),
                ))
            } else {
                circle(angle).rotate(delta / len)
            };
            ward.a + direction * r
        } else {
            let side = ward.b.perp();
            let x = side.dot(delta);
            let span = (cut.near.powi(2) - delta.dot(ward.b).powi(2))
                .max(0.)
                .sqrt();
            ward.a + side * (x - x.signum() * span).clamp(-ward.radius(), ward.radius())
        };
        let distance = point.distance(cut.wave.a);
        let arrival = NOVA_TRAVEL
            * (1.
                - (1. - distance / (NOVA_RADIUS * cut.wave.size()))
                    .max(0.)
                    .sqrt());
        let age = shown(state.tick - cut.wave.born, state) * DT - arrival;
        if (0.0..0.43).contains(&age) {
            return Some(Impact {
                point: pos(point, 0.56),
                age,
                sustained: false,
                nova: true,
                sky: false,
                fire: false,
            });
        }
    }
    None
}

fn pressure(v: Effect, impact: Option<Impact>, state: &Snapshot) -> f32 {
    if let Some(hit) = impact {
        return smooth((hit.age + DT) / 0.078) * hit.energy().sqrt();
    }
    let flame = state
        .fire_history
        .iter()
        .rev()
        .find(|f| f.ray.struck == Some((v.owner, v.born)))
        .and_then(|f| f.stopped.map(|t| (t, &f.ray)));
    let beam = state
        .beam_history
        .iter()
        .rev()
        .find(|(_, ray)| ray.struck == Some((v.owner, v.born)))
        .map(|(t, ray)| (*t, ray));
    beam.into_iter()
        .chain(flame)
        .max_by_key(|(t, _)| *t)
        .map_or(0., |(tick, ray)| {
            let dt = shown(state.tick - tick, state) * DT;
            let held = shown(ray.contact_ticks, state) * DT;
            smooth((held + DT) / 0.078) * beam_energy(held).sqrt() * (1. - smooth(dt / 0.18))
        })
}

pub(crate) fn brace(owner: usize, state: &Snapshot) -> f32 {
    state
        .effects
        .iter()
        .find(|v| v.owner == owner && matches!(v.kind, Ward(Shield)))
        .map_or(0., |&v| pressure(v, contact(v, state), state))
}

impl Frame {
    pub(crate) fn shield(&mut self, v: Effect, s: Spell, state: &Snapshot) {
        let age = shown(state.tick - v.born + 1, state) * DT;
        let mut wards = state.play.iter().flat_map(|p| &p.memory.wards);
        let kept = wards.find(|k| (k.owner, k.born) == (v.owner, v.born));
        // 0 for a tapped shield, which looks as it always did.
        let alive = kept.map_or(0., |k| smooth(shown(k.held, state) / 24.));
        let impact = contact(v, state);
        let release = if matches!(v.kind, WardFade) {
            v.progress()
        } else {
            let over = if alive > 0. { rules::FADE } else { 0.24 };
            1. - (v.life - v.age).min(over) / over
        };
        let raise = if v.born == 0 {
            1.
        } else {
            1. - (1. - age / if s == Shield { 0.105 } else { 0.235 })
                .max(0.)
                .powi(3)
        };
        // A shield that was held sinks back first and fades on the way down.
        let alpha = if alive > 0. {
            1. - smooth((release - 0.3) / 0.7)
        } else {
            1. - smooth(release)
        };
        let sink = if s == Shield {
            1.
        } else {
            1. - 0.9 * alive * smooth(release)
        };
        let energy = impact.map_or(0., Impact::energy);
        let strain = if s == Shield {
            pressure(v, impact, state)
        } else {
            0.
        };
        let center = pos(v.a, WARD_FLOOR);
        let d = pos(v.b, 0.);
        let side = pos(v.b.perp(), 0.);
        let r = v.radius();
        let t = self.time;
        let eye = self.cam.eye;
        // Pass the world-space contact and pulse clock through the surface vertices.
        let color = impact.map_or(Vec3::ZERO, |i| i.point).extend(alpha);
        let pulse = impact.map_or(-1., |hit| {
            if hit.fire {
                // The flames themselves show the contact.
                -1.
            } else {
                hit.travel()
            }
        });
        let lift = if impact.is_some() { 1. } else { raise } * sink;
        let wear = kept.filter(|_| alive > 0.).map_or(&[][..], |k| &k.wear);
        let healed = |w: &Wear| (shown(w.age, state) / WEAR_HEAL).min(1.);
        let worn = wear.iter().map(|w| w.force * (1. - healed(w))).sum::<f32>();
        // The surface breathes while it is held, and trembles when it is worn.
        let sway = |p: Vec3, n: Vec3| {
            let slow = (p.x * 1.3 + p.y * 1.7 + t * 1.1).sin()
                + 0.6 * (p.z * 1.9 - p.y * 1.2 - t * 0.83).sin();
            let quick = (p.x * 4.1 + p.z * 3.7 + p.y * 5. + t * 23.).sin();
            let high = smooth(p.y * 1.1);
            p + n * (alive * high * (0.040 * slow + 0.013 * worn.min(2.5) * quick))
        };
        // Bigger wards get heavier rims. A strong dome then thins toward its crown.
        let heft = v.size().sqrt();
        let calm = if v.stack > 1 && s == Dome {
            0.8 * smooth((age - 0.3) / 0.45) * (1. - energy)
        } else {
            0.
        };
        if s == Wall {
            let x = side * r;
            let y = UP * 2.26 * v.size().sqrt() * lift;
            let a = center - x;
            let b = center + x;
            self.glow(
                flat(a),
                flat(b),
                HONEY * alpha * (0.89 + 0.42 * energy),
                1.31,
            );
            let vertex = |i: usize, j: usize| {
                let u = i as f32 / 42.;
                let w = j as f32 / 16.;
                let p = a.lerp(b, u) + y * w;
                let p = sway(impact.map_or(p, |hit| hit.flex(p, d)), d);
                Vertex::new(p, color, 32., u, w * 2. - 1., pulse)
            };
            for j in 0..16 {
                let mut l = vertex(0, j);
                let mut h = vertex(0, j + 1);
                for i in 1..=42 {
                    let low = vertex(i, j);
                    let high = vertex(i, j + 1);
                    self.fx.extend([l, h, high, l, high, low]);
                    (l, h) = (low, high);
                }
            }
            for (from, to, width) in [
                (a, b, 0.125 * heft),
                (a + y, b + y, 0.076 * heft),
                (a, a + y, 0.066 * heft),
                (b, b + y, 0.066 * heft),
            ] {
                self.edge(45, alpha, width, |u| {
                    let p = from.lerp(to, u);
                    sway(impact.map_or(p, |hit| hit.flex(p, d)), d)
                });
            }
            for w in wear {
                let (x0, y0) = (side.dot(w.at), w.at.y);
                self.worn_spot(w, v.size(), healed(w), alpha * alive, |x, y| {
                    let q = (x0 + x).clamp(-r, r);
                    let h = (y0 + y).clamp(0., 2.26 * v.size().sqrt());
                    sway(center + side * q + UP * (h * lift), d) + d * 0.02
                });
            }
            for i in 0..64 {
                let base = a.lerp(b, rand(i + 211));
                let angle = rand(i + 14) * TAU;
                let drift = 0.5 + 0.5 * (t * 3.7 + angle).sin();
                let h = 0.12 + rand(i + 62).powi(3) * 0.66 + 0.23 * drift;
                let lean = -side * (0.13 + h * 0.6);
                self.tri(
                    [
                        base,
                        base + side * (0.04 + 0.25 * rand(i + 6)),
                        base + y * h * 0.58 + lean,
                    ],
                    (HONEY * 2.8).extend(alpha * 0.17),
                );
                self.ember(
                    base + UP * h * lift,
                    GOLD,
                    670 + i,
                    (t * 0.83 + rand(i + 254)).fract(),
                    0.65,
                );
            }
        } else {
            let dome = s == Dome;
            let pivot = center;
            let azimuth = |fraction: f32| {
                if dome {
                    fraction * TAU
                } else {
                    v.b.to_angle() + (fraction * 2. - 1.) * GUARD_ANGLE
                }
            };
            let point = |u: f32, theta: f32| {
                let a = u * FRAC_PI_2;
                let p = if dome {
                    pivot
                        + pos(
                            circle(theta) * a.sin(),
                            a.cos().max(0.).powf(0.81) * DOME_HEIGHT * lift,
                        ) * r
                } else {
                    let radial = pos(circle(theta), 0.);
                    let bent =
                        strain * (0.21 + 0.047 * (theta * 5. + t * 2.6).sin()) * (2. * a).sin();
                    pivot
                        + radial * (GUARD_BASE * v.size() * a.sin() - bent)
                        + UP * GUARD_HEIGHT
                            * v.size()
                            * a.cos().max(0.)
                            * lift
                            * (1. - smooth(release))
                };
                let n = (p - center).normalize_or_zero();
                sway(impact.map_or(p, |hit| hit.flex(p, n)), n)
            };
            for w in wear {
                let theta = w.at.z.atan2(w.at.x);
                let tall = if dome {
                    DOME_HEIGHT * r
                } else {
                    GUARD_HEIGHT * v.size()
                };
                let h = (w.at.y / tall).clamp(0., 0.98);
                let a = if dome { h.powf(1. / 0.81) } else { h }.acos();
                let wide = if dome { r } else { GUARD_BASE * v.size() };
                let off = v.b.to_angle();
                self.worn_spot(w, v.size(), healed(w), alpha * alive, |x, y| {
                    let mut turn = theta + x / (wide * a.sin().max(0.35));
                    if !dome {
                        let d = (turn - off + PI).rem_euclid(TAU) - PI;
                        turn = off + d.clamp(-GUARD_ANGLE, GUARD_ANGLE);
                    }
                    let u = ((a - y / wide) / FRAC_PI_2).clamp(0., 1.);
                    let p = point(u, turn);
                    p + (p - center).normalize_or_zero() * 0.02
                });
            }
            let shader = if dome { 33. } else { 9. };
            let vertex = |u: f32, fraction: f32| {
                let theta = azimuth(fraction);
                let uv = if dome {
                    circle(theta) * u
                } else {
                    glam::vec2(fraction * 2. - 1., u)
                };
                let mut color = color;
                color.w *= 1. - calm * (1. - u.powi(4));
                Vertex::new(point(u, theta), color, shader, uv.x, uv.y, pulse)
            };
            for j in 0..18 {
                let col = |i| {
                    let theta = i as f32 / 84.;
                    [
                        vertex(j as f32 / 18., theta),
                        vertex((j + 1) as f32 / 18., theta),
                    ]
                };
                let mut prev = col(0);
                for i in 1..=84 {
                    let next = col(i);
                    self.fx
                        .extend([prev[0], prev[1], next[0], prev[1], next[1], next[0]]);
                    prev = next;
                }
            }
            self.edge(
                144,
                alpha * if dome { 1. } else { 0.66 },
                if dome { 0.078 } else { 0.047 } * heft,
                |u| point(1., azimuth(u)),
            );
            if dome {
                self.wave_light(v.a, r, HONEY * 0.69 * alpha);
                let right = self.cam.right;
                let up = self.cam.up;
                // Trace the apparent horizon of the rising shell from the current camera.
                self.edge(96, alpha * 0.82, 0.063 * heft, |u| {
                    let angle = u * PI;
                    let direction = right * angle.cos() + up * angle.sin();
                    let normal = flat(direction);
                    let h = direction.y * lift;
                    let polar = normal.length().atan2(h * DOME_HEIGHT);
                    let theta = normal.to_angle();
                    point(polar / FRAC_PI_2, theta)
                });
            } else {
                for end in [0., 1.] {
                    self.edge(48, alpha * 0.88, 0.058 * heft, |u| point(u, azimuth(end)));
                }
                self.glow(
                    v.a + v.b * 0.65,
                    v.a + v.b * GUARD_BASE * v.size(),
                    HONEY * alpha * lift * (0.32 + energy * 0.81),
                    1.57,
                );
            }
            let (embers, tips) = if dome {
                (59, 8)
            } else if strain > 0. {
                (32, 5)
            } else {
                (0, 0)
            };
            for i in 0..embers {
                let a = azimuth(rand(i + 378));
                let p = point(1., a);
                let offset = (p - pivot).normalize_or_zero() * rand(i + 19) * 0.23;
                self.ember(
                    p + offset,
                    HONEY * 1.65 * if dome { 1. } else { strain },
                    800 + i,
                    (age + rand(i + 31)).fract(),
                    0.52,
                );
            }
            // Sheet-like swept tips, anchored to the rim with a tapered, split trailing edge.
            for i in 0..tips {
                let a = if dome {
                    i as f32 * 2.4
                } else {
                    azimuth(0.12 + i as f32 * 0.19)
                };
                let phase = i as f32 * 3.37 + t * 3.1;
                let sweep = 0.53 + rand(i + 5) * 0.81;
                let w = (0.125 + rand(i) * 0.16) * (1. + energy * 0.36);
                self.strip(
                    32,
                    (HONEY * 2.).extend(alpha * if dome { 0.46 } else { 0.92 * strain }),
                    34.,
                    phase,
                    |u| {
                        let curve =
                            a + if dome { sweep * u } else { 0. } + 0.091 * (phase + u * 4.).sin();
                        let reach = if dome {
                            0.97 - 0.44 * u
                        } else {
                            0.78 - u * 0.76
                        };
                        let mut p = point(reach, curve);
                        let outward = (p - pivot).normalize_or_zero();
                        if !dome {
                            let flick = u.powi(3) * (0.32 + rand(i) * 0.42 + 0.08 * phase.sin());
                            p += (outward * 0.32 - d) * flick * lift * strain;
                        }
                        let cross = if dome {
                            (p - pivot)
                                .cross(pos(circle(curve).perp(), 0.))
                                .normalize_or_zero()
                        } else {
                            eye.cross(d - outward * 0.62).normalize_or_zero()
                        };
                        (p, cross * w * (PI * u).sin() * lift)
                    },
                );
            }
        }
        if let Some(hit) = impact {
            self.ward_sparks(hit, v, alpha * energy);
            if !hit.sky && !hit.fire {
                self.ward_surge(hit, v, s, alpha);
            }
        }
    }

    /// A weak spot laid on the surface, larger on a larger shield.
    /// `at` gives the place for metres right and up of the hit.
    fn worn_spot(
        &mut self,
        w: &Wear,
        size: f32,
        healed: f32,
        alpha: f32,
        at: impl Fn(f32, f32) -> Vec3,
    ) {
        const N: usize = 7;
        if healed >= 1. || alpha <= 0.01 {
            return;
        }
        let half = 0.62 + 0.38 * w.force;
        let c = vec4(w.force, healed, 0., alpha);
        let seed = (w.at.x * 7.3 + w.at.y * 3.1 + w.at.z * 5.7).abs() % 40.;
        let vertex = |i: usize, j: usize| {
            let f = |k: usize| k as f32 / N as f32 * 2. - 1.;
            let p = at(f(i) * half * size, f(j) * half * size);
            Vertex::new(p, c, 174., f(i) * half, f(j) * half, seed)
        };
        for i in 0..N {
            for j in 0..N {
                let (a, b) = (vertex(i, j), vertex(i + 1, j));
                let (c, d) = (vertex(i + 1, j + 1), vertex(i, j + 1));
                self.fx.extend([a, b, c, a, c, d]);
            }
        }
    }

    fn ward_surge(&mut self, hit: Impact, ward: Effect, s: Spell, alpha: f32) {
        let base = pos(ward.a, 0.);
        let normal = if s == Dome || s == Shield {
            pos((flat(hit.point) - ward.a).normalize_or_zero(), 0.)
        } else {
            pos(ward.b, 0.)
        };
        let across = UP.cross(normal);
        let eye = self.cam.eye;
        let span = if hit.nova {
            2.95
        } else if hit.sustained {
            1.65
        } else {
            2.18
        };
        let time = hit.age;
        let radius = ward.radius();
        let center = hit.point;
        if hit.nova {
            for sign in [-1., 1.] {
                let q = (time / 0.34).min(1.);
                let sweep = 1. - (1. - q).powi(3);
                let run = if s == Dome { radius * 1.67 } else { radius };
                let fade = alpha * (1. - smooth((q - 0.48) / 0.52));
                let edge = |u: f32| {
                    let dist = sign * run * sweep * u;
                    if s == Dome || s == Shield {
                        let angle = dist / radius;
                        let out = normal * angle.cos() + across * angle.sin();
                        (
                            base + out
                                * (if s == Shield {
                                    GUARD_BASE * ward.size()
                                } else {
                                    radius
                                } + 0.035),
                            out,
                        )
                    } else {
                        (base + across * dist, normal)
                    }
                };
                let (front, _) = edge(1.);
                self.glow(flat(front), flat(front), HOT * 0.47 * fade, 1.45);
                for j in 0..3 {
                    let tint = if j == 2 { PINK * 1.68 } else { HOT };
                    let phase = j as f32 * 2.72 + sign;
                    self.strip(36, tint.extend(fade), 34., phase - time * 15., |u| {
                        let (p, out) = edge(u);
                        let fold = (u * 7. + phase - time * 12.).sin();
                        let wave = u.powi(3);
                        let peel = 0.13 + 0.32 * wave + 0.16 * fold + j as f32 * 0.095;
                        let height = 0.14 + 0.34 * wave + (0.11 + 0.08 * fold) * j as f32;
                        (
                            p + out * peel + UP * height,
                            (UP + out * 0.41) * (0.09 + 0.16 * wave) * (u * PI).sin(),
                        )
                    });
                }
                for j in 0..24 {
                    let shed = rand(j + 156) * 0.21;
                    let u = (time - shed) / 0.18;
                    if !(0.0..1.).contains(&u) {
                        continue;
                    }
                    let fraction = (1. - (1. - shed / 0.34).powi(3)) / sweep.max(0.001);
                    let (p, out) = edge(fraction);
                    let dir = out * (0.2 + rand(j + 7) * 0.47) + UP * (0.45 + 1.31 * rand(j + 12));
                    let origin = p + UP * 0.09 + dir * (1. - (1. - u).powi(2));
                    self.flare(
                        origin,
                        -dir * 0.34 * (1. - u),
                        0.028 * (1. - u),
                        HOT.extend(1. - u),
                    );
                }
            }
        }
        let point = |run: f32, rise: f32, peel: f32| {
            let h = (center.y + rise).max(0.04);
            match s {
                Dome | Shield => {
                    let elevation = if s == Shield {
                        (h / (GUARD_HEIGHT * ward.size())).min(1.).asin()
                    } else {
                        (h / radius).min(1.52)
                    };
                    let theta = run / radius;
                    let dir = normal * theta.cos() + across * theta.sin();
                    let (width, height) = if s == Shield {
                        (GUARD_BASE * ward.size(), GUARD_HEIGHT * ward.size())
                    } else {
                        (radius, radius)
                    };
                    base + dir * (width * elevation.cos() + peel) + UP * height * elevation.sin()
                }
                Wall => {
                    let x = (center - base).dot(across) + run;
                    base + across * x.clamp(-radius, radius) + UP * h.min(2.32) + normal * peel
                }
                _ => unreachable!(),
            }
        };
        for i in 0..if hit.nova { 16 } else { 11 } {
            let side = if i % 2 == 0 { 1. } else { -1. };
            let phase = rand(i + 198) * TAU;
            let clock = time - rand(i + 247) * 0.056;
            if clock < 0. {
                continue;
            }
            let u = if hit.sustained {
                (clock * (2.8 + rand(i) * 1.3) + rand(i + 7)).fract()
            } else {
                clock / (0.24 + 0.16 * rand(i + 61))
            };
            if u >= 1. {
                continue;
            }
            let amp = (1. - smooth((u - 0.42) / 0.58)) * smooth(u * 13.);
            let reach = span * (0.52 + 0.48 * rand(i + 17)) * (1. - (1. - u).powi(3));
            let bend = (rand(i + 63) - 0.37) * if hit.nova { 1.18 } else { 2.38 };
            let tint = if i % 4 == 2 { PINK * 1.4 } else { HONEY * 1.8 };
            let width = (0.048 + 0.105 * rand(i + 69)) * amp;
            self.strip(18, tint.extend(amp * alpha), 34., phase - time * 9., |q| {
                let f = q + (1. - q) * u * u;
                let run = side * reach * f;
                let rise =
                    bend * f * (u * 3.4).min(1.) + 0.24 * (f * 4.5 + phase + time * 6.).sin() * f;
                let peel = (0.19 + rand(i + 46) * 0.39) * f * f * amp;
                let p = point(run, rise, peel);
                let tangent = across * side + UP * bend * 0.62 + normal * f * 0.68;
                (
                    p,
                    eye.cross(tangent).normalize_or_zero() * width * (PI * q).sin(),
                )
            });
        }
    }

    fn edge(&mut self, n: usize, alpha: f32, width: f32, point: impl Fn(f32) -> Vec3) {
        let eye = self.cam.eye;
        self.strip(n, HOT.extend(alpha), 35., self.time, |u| {
            let tangent = point((u + 0.002).min(1.)) - point((u - 0.002).max(0.));
            (point(u), eye.cross(tangent).normalize_or_zero() * width)
        });
    }

    fn ward_sparks(&mut self, hit: Impact, ward: Effect, energy: f32) {
        let p = hit.point;
        let n = if hit.sky {
            pos(ward.b, 0.)
        } else if matches!(ward.kind, Ward(Dome | Shield)) {
            pos((flat(p) - ward.a).normalize_or_zero(), 0.)
        } else {
            pos(ward.b, 0.)
        };
        let side = UP.cross(n);
        self.glow(flat(p), flat(p), HONEY * (1.31 * energy), 1.47);
        if hit.nova {
            self.contact_light(p, side, GOLD, 1.26, hit.age, (hit.age - 0.095).max(0.));
        }
        let time = hit.age;
        for i in 0..if hit.nova { 53 } else { 32 } {
            let offset = rand(i + 77);
            let life = 0.094 + rand(i + 48) * 0.17;
            let elapsed = if hit.sustained {
                (time + offset * life) % life
            } else {
                time - offset * 0.065
            };
            let q = elapsed / life;
            if !(0.0..1.).contains(&q) {
                continue;
            }
            let angle = TAU * rand(i + 17);
            let dir =
                side * angle.sin() + UP * (angle.cos() + 0.21) + n * (rand(i + 23) * 1.11 + 0.17);
            let scale = (0.42 + rand(i + 349).powi(2) * 1.21) * if hit.nova { 1.18 } else { 1. };
            let head = p + dir * scale * (1. - (1. - q).powi(2)) - UP * 0.16 * q * q;
            let alpha = energy * (1. - q).sqrt();
            let tint = if i % 4 == 0 && hit.nova {
                PINK * 2.
            } else {
                HOT
            };
            self.flare(
                head,
                -dir * scale * 0.42 * (1. - q),
                0.022 * alpha,
                tint.extend(alpha),
            );
            if hit.nova {
                self.ember(p + dir * scale, GOLD, i + 1060, elapsed - 0.044, 0.28);
            }
        }
    }
}
