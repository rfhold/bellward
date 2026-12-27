use crate::{
    draw::*,
    sim::{
        Actor, BEAM_COOLING, BEAM_REACH, BEAM_WINDUP, Body, DT, Effect, Kind, Snapshot, Spell,
        beam_distance,
    },
};
use glam::{Quat, Vec3, vec3, vec4};
use std::f32::consts::TAU;

pub(crate) const PINK: Vec3 = vec3(1., 0.001, 0.34);
pub(crate) const GOLD: Vec3 = vec3(1., 0.51, 0.052);

pub(crate) fn smooth(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn rays(state: &Snapshot) -> impl DoubleEndedIterator<Item = Effect> + '_ {
    state.effects.iter().copied().filter(|v| {
        matches!(
            v.kind,
            Kind::Ray(Spell::Beam) | Kind::Tail(Spell::Beam) | Kind::BeamTail
        )
    })
}

pub(crate) fn hits_rock(ray: Effect, actor: &Actor) -> bool {
    let (point, padding) = if matches!(ray.kind, Kind::Hit(Spell::Orb)) {
        (ray.a, 0.1)
    } else {
        (ray.b, 0.)
    };
    actor.kind == Body::Rock
        && ray.power >= 1.
        && ray.ward_normal.is_none()
        && (point.distance(actor.at) - actor.radius() - padding).abs() < 0.01
}

pub(crate) fn stone_contact(ray: Effect, rock: Actor) -> Vec3 {
    // The boulder tapers above its collision disk.
    let point = if matches!(ray.kind, Kind::Hit(Spell::Orb)) {
        ray.a
    } else {
        ray.b
    };
    pos(
        rock.at + (point - rock.at).normalize_or_zero() * rock.radius() * 0.86,
        0.96,
    )
}

fn contact_time(ray: Effect, study: bool) -> f32 {
    let travel = if study { 1 } else { 0 };
    ray.contact_ticks.saturating_sub(travel) as f32 / 60.
}

impl Frame {
    pub(crate) fn ember(&mut self, origin: Vec3, tint: Vec3, seed: usize, age: f32, lifetime: f32) {
        let life = lifetime * (0.54 + 0.46 * rand(seed + 924));
        let u = age / life;
        if !(0.0..1.).contains(&u) {
            return;
        }
        let phase = TAU * rand(seed + 40);
        let drift = pos(circle(phase), 0.) * (0.051 * ((phase + age * 8.).sin() - phase.sin()));
        let rise = age * (0.42 + 0.5 * rand(seed + 29));
        let p = origin + drift + UP * rise;
        let heat = 1. - smooth((u - 0.14) / 0.86);
        let flicker = 0.78 + 0.22 * (phase + age * (21. + 16. * rand(seed))).sin();
        let alpha = heat * flicker * smooth(age * 44.);
        let r = (0.049 + 0.067 * rand(seed + 305).powi(2)) * (0.54 + 0.46 * heat);
        self.card(
            p,
            self.cam.right * r,
            self.cam.up * r,
            tint.extend(alpha),
            31.,
            phase,
        );
    }

    pub(crate) fn arcane_fractures(&mut self, state: &Snapshot, rock: Actor, first: usize) {
        let mut center = rock.at;
        let mut heat = 0.;
        for v in state.effects.iter().copied() {
            if !matches!(
                v.kind,
                Kind::Ray(Spell::Beam)
                    | Kind::Tail(Spell::Beam)
                    | Kind::BeamTail
                    | Kind::Hit(Spell::Orb)
            ) || !hits_rock(v, &rock)
            {
                continue;
            }
            let value = if matches!(v.kind, Kind::Hit(Spell::Orb)) {
                smooth(0.35 + v.age * 12.) * (1. - smooth(v.age / 0.44))
            } else {
                let t = contact_time(v, state.beam_study);
                smooth((t + v.age) * 5.8) * (1. - smooth((v.age - 0.045) / 0.28))
            };
            if value >= heat {
                heat = value;
                center = flat(stone_contact(v, rock));
            }
        }
        if heat == 0. && !state.arcane_study {
            return;
        }
        let facing = (center - rock.at).to_angle();
        for vert in &mut self.solid[first..] {
            if vert.ink[2] == 1. {
                vert.ink = [center.x, center.y, 25., heat];
                vert.color[3] = facing;
            }
        }
    }

    pub(crate) fn arcane(&mut self, state: &Snapshot) {
        for &(tick, ray) in &state.beam_history {
            if !self.show_cast(ray.a, ray.lift) {
                continue;
            }
            let dt = self.ticks(state.tick - tick) * DT;
            let seed = tick as usize * 19 + ray.source * 5 + ray.owner * 11;
            let fraction = rand(seed + 35);
            let height = if ray.height > 0. { ray.height } else { 1.31 };
            let center = if state.play.is_some() {
                let reach = ray.a.distance(ray.shed) / ray.a.distance(ray.b).max(0.01);
                pos(ray.shed, 1.31 + (height - 1.31) * reach.min(1.))
            } else {
                pos(ray.a, 1.31).lerp(pos(ray.b, height), fraction)
            };
            let offset = pos(
                circle(TAU * rand(seed + 37)) * 0.31,
                (rand(seed + 81) - 0.5) * 0.62,
            );
            self.ember(center + offset, PINK, seed, dt, 0.31);
            if ray.power >= 1. {
                let tint = if ray.ward_normal.is_some() {
                    GOLD
                } else {
                    PINK
                };
                let point = pos(ray.b, height);
                let count = if ray.contact_ticks <= 3 { 7 } else { 1 };
                for j in 1..=count {
                    let angle = TAU * rand(seed + j + 384);
                    let d = pos(circle(angle), rand(seed + j + 90) * 1.8 - 0.9);
                    self.ember(
                        point + d * (0.34 + rand(seed + j) * 0.54),
                        tint,
                        seed + j + 12345,
                        dt,
                        0.33,
                    );
                }
            }
        }
        if state.beam_study && (BEAM_WINDUP - 9..=BEAM_WINDUP).contains(&state.tick) {
            let power = smooth(1. - (BEAM_WINDUP - state.tick) as f32 / 9.);
            let palm = state.actors[0].hand();
            let center = pos(palm, 1.32);
            self.glow(palm, palm, PINK * power * 0.49, 1.18);
            self.beam_star(center, 0.53 * power, 1.);
            for i in 0..8 {
                let angle = i as f32 * 2.4;
                let dir = self.cam.up * angle.sin() + self.cam.right * angle.cos();
                let p = center + dir * (0.22 + 0.25 * rand(i));
                let elapsed = (state.tick - (BEAM_WINDUP - 9)) as f32 / 60.;
                self.ember(p, PINK, i + 531, elapsed, 0.15);
            }
        }
        if state.play.is_some() {
            self.plasma(state);
        }
        // Thrown plasma follows its own path; a beam turned by a guard stays straight.
        for v in rays(state).filter(|v| state.play.is_none() || v.owner != v.source) {
            if !self.show_cast(v.a, v.lift) {
                continue;
            }
            let mark = self.mark();
            self.beam_ray(state, v);
            let end = pos(v.b, if v.height > 0. { v.height } else { 1.29 });
            self.swell(mark, pos(v.a, 1.32), end, v.size());
        }
    }

    fn beam_ray(&mut self, state: &Snapshot, v: Effect) {
        let age = self.ticks(v.beam_ticks) / 60.;
        let release = v.age * BEAM_COOLING;
        let clock = age + release;
        let t = clock + 0.048 * (1. - (-clock * 18.).exp()) + 0.019 * (clock * 8.7).sin();
        let impact = contact_time(v, state.beam_study);
        let hit = v.power >= 1.;
        let from_hand = v.owner == v.source;
        let start = if state.play.is_some()
            && from_hand
            && matches!(v.kind, Kind::Ray(_))
            && self.posed(v.owner)
        {
            self.hands[v.owner][v.hand]
        } else {
            pos(v.a, 1.32)
        };
        let rock = if state.play.is_some() {
            v.direct
                .map(|j| &state.actors[j])
                .filter(|p| p.kind == Body::Rock)
        } else {
            state.actors.iter().find(|p| hits_rock(v, p))
        };
        let character =
            state.play.is_some() && v.direct.is_some_and(|i| state.actors[i].kind.living());
        let end = if character {
            crate::spells::impact::entry(v)
        } else if v.height > 0. {
            pos(v.b, v.height)
        } else {
            rock.map_or(pos(v.b, 1.29), |p| stone_contact(v, *p))
        };
        let dir = (end - start).normalize_or_zero();
        let side = self.cam.eye.cross(dir).normalize_or_zero();
        let power = 1. - smooth(release * 7.);
        let surge = if hit || state.beam_study {
            (-impact * 11.).exp()
        } else {
            (-age * 11.).exp()
        };
        let width = if !from_hand || v.ward_normal.is_some() {
            0.63
        } else {
            1.
        };
        let scale = width * (1. + 0.12 * surge + 0.033 * (17. * t).sin() + 0.018 * (29. * t).sin());
        let throb = (0.5 + 0.5 * (t * 11.2 - 4.2).cos()).powi(5);
        let b = end;
        if matches!(v.kind, Kind::Ray(Spell::Beam) | Kind::Tail(Spell::Beam)) {
            let light = scale;
            self.glow(v.a, flat(b), PINK * light * 0.81, 1.42);
            if hit {
                self.glow(v.b, v.b, PINK * light * (0.78 + 0.26 * throb), 1.24);
            }
            if from_hand {
                self.glow(v.a, v.a, PINK * light * 0.33, 0.84);
            }
        }
        if release > 0. {
            let count = (start.distance(b) * 3.3).ceil() as usize;
            for i in 0..count {
                let q = (i as f32 + rand(i + 22)) / count as f32;
                let at =
                    start.lerp(b, q) + pos(circle(rand(i + 18) * TAU), rand(i + 36) - 0.5) * 0.28;
                self.ember(at, PINK, i + 600, v.age - 0.037 * q, 0.29);
            }
        }
        if power > 0. {
            let n = side * scale * 0.65 * power;
            // Past 10 the red channel tells the shader how thick the plasma body is.
            let tint = if v.stack > 1 {
                vec4(9. + v.size(), 0., 0., power)
            } else {
                PINK.extend(power)
            };
            self.strip(20, tint, 24., t, |u| (start.lerp(b, u), n));
            if from_hand {
                self.beam_star(start + self.cam.eye * 0.13, 0.59 * scale, power);
            }
        }
        if !hit {
            if !v.quenched && beam_distance(v.beam_ticks) < BEAM_REACH && power > 0. {
                self.beam_star(b, 0.38, power);
            }
            return;
        }
        self.beam_contact(
            state, v, end, dir, side, scale, surge, throb, impact, release,
        );
    }

    /// Where a beam meets a body or ward.
    pub(crate) fn beam_contact(
        &mut self,
        state: &Snapshot,
        v: Effect,
        end: Vec3,
        dir: Vec3,
        side: Vec3,
        scale: f32,
        surge: f32,
        throb: f32,
        impact: f32,
        release: f32,
    ) {
        let rock = if state.play.is_some() {
            v.direct
                .map(|j| &state.actors[j])
                .filter(|p| p.kind == Body::Rock)
        } else {
            state.actors.iter().find(|p| hits_rock(v, p))
        };
        let character =
            state.play.is_some() && v.direct.is_some_and(|i| state.actors[i].kind.living());
        let elapsed = impact + release;
        let normal = match (rock, v.ward_normal) {
            (Some(_), _) if state.play.is_some() => -dir,
            (Some(p), _) => pos((v.b - p.at).normalize_or_zero(), 0.),
            (_, Some(n)) => pos(n, 0.),
            _ => pos(-flat(dir), 0.).normalize_or_zero(),
        };
        if rock.is_some() {
            self.quarry(end, -normal, elapsed, release);
        }
        let depth = if character {
            0.12
        } else if rock.is_some() {
            0.31
        } else {
            0.34
        };
        let contact = end + self.cam.eye * depth;
        let tint = if v.ward_normal.is_some() { GOLD } else { PINK };
        let radius = (0.81 + surge * 0.32 + throb * 0.08) * scale;
        self.contact_light(
            contact,
            side,
            tint,
            if character { radius * 0.54 } else { radius },
            elapsed,
            release,
        );
    }

    pub(crate) fn contact_light(
        &mut self,
        p: Vec3,
        side: Vec3,
        tint: Vec3,
        r: f32,
        t: f32,
        release: f32,
    ) {
        let alpha = 1. - smooth(release * 7.);
        if alpha > 0. {
            // Keep the soft fringe from cutting a sharp silhouette into the lit facet.
            self.halo(
                p + self.cam.eye * (r * 0.51),
                r * 1.54,
                (tint * 1.34).extend(0.49 * alpha),
            );
            self.card(
                p,
                side * r,
                side.cross(self.cam.eye) * r * 0.69,
                tint.extend(alpha),
                27.,
                t,
            );
            self.halo(p, r * 0.27, vec4(3.6, 1.66, 1.88, alpha));
        }
    }

    pub(crate) fn spray(&mut self, p: Vec3, normal: Vec3, tint: Vec3, elapsed: f32, release: f32) {
        let tangent = normal.cross(UP);
        for i in 0..48 {
            let burst = i < 21;
            let Some((age, seed)) = emission(
                i,
                elapsed,
                release,
                burst,
                0.23,
                0.22 + rand(i + 569) * 0.31,
            ) else {
                continue;
            };
            let angle = rand(seed + 72) * TAU;
            let offset = (tangent * angle.cos()
                + UP * (angle.sin() + 0.19)
                + normal * (rand(seed + 10) * 0.83 + 0.08))
                * (0.26 + rand(seed + 388) * if burst { 0.92 } else { 0.56 });
            self.ember(p + offset, tint, seed, age, 0.33);
        }
    }

    // Active effects have first claim on the eight light slots.
    pub(crate) fn beam_afterlight(&mut self, state: &Snapshot) {
        for v in rays(state)
            .rev()
            .filter(|v| matches!(v.kind, Kind::BeamTail))
        {
            if !self.show_cast(v.a, v.lift) {
                continue;
            }
            let release = v.age * BEAM_COOLING;
            let light = (1. - smooth(release * 7.)) * 0.82 + (1. - smooth(release * 2.05)) * 0.18;
            if light > 0. {
                self.glow(v.a, v.b, PINK * light * 0.81, 1.42);
                if v.power >= 1. {
                    self.glow(v.b, v.b, PINK * light * 0.78, 1.24);
                }
                if v.source == v.owner {
                    self.glow(v.a, v.a, PINK * light * 0.33, 0.84);
                }
            }
        }
    }

    pub(crate) fn beam_star(&mut self, center: Vec3, radius: f32, alpha: f32) {
        if alpha <= 0. {
            return;
        }
        let cam = self.cam;
        self.halo(center, radius * 1.38, (PINK * 1.8).extend(alpha * 0.36));
        let phase = self.time * 9.;
        for i in 0..26 {
            let a =
                TAU * (i as f32 + rand(i * 9) * 0.76) / 26. + 0.081 * (phase + rand(i) * TAU).sin();
            let dir = cam.right * a.cos() + cam.up * a.sin();
            let pulse = 0.84 + 0.16 * (phase * 1.4 + i as f32 * 2.4).sin();
            let len = radius * pulse * (0.25 + rand(i * 37).powi(2) * 0.92);
            let w = radius * (0.021 + rand(i * 74) * 0.11);
            let n = cam.eye.cross(dir) * w;
            let elbow =
                center + dir * len * (0.33 + 0.29 * rand(i * 236)) + n * (rand(i * 67) - 0.5);
            let tip = center + dir * len;
            let rose = vec4(2.6, 0.019, 0.68, alpha * 0.92);
            self.tri([center + n, elbow - n * 0.5, tip], rose);
            self.tri([center + n, center - n, elbow - n * 0.5], rose);
            self.flare(
                center,
                dir * len * (0.44 + 0.55 * rand(i * 37 + 22)),
                w * 0.46,
                vec4(2.6, 1.56, 1.85, alpha),
            );
        }
        self.halo(center, radius * 0.49, vec4(4., 1.8, 2.8, alpha));
    }

    pub(crate) fn quarry(&mut self, origin: Vec3, dir: Vec3, elapsed: f32, release: f32) {
        let across = dir.cross(UP);
        for i in 0..88 {
            let burst = i < 29;
            let life = 0.41 + rand(i + 27) * 0.25;
            let Some((age, seed)) = emission(i + 351, elapsed, release, burst, 0.4, life) else {
                continue;
            };
            let u = age / life;
            let side = across * if rand(seed + 357) > 0.4 { 1. } else { -1. };
            if i % 2 != 0 {
                let front = 1. - (1. - u).powi(2);
                let travel = front * (1.35 + 2.61 * rand(seed + 21));
                let sweep = (1. - (-front * 5.).exp()) * (0.77 + rand(seed + 73) * 0.95);
                let height = 0.06 + (0.21 + u * u) * (0.29 + rand(seed + 505) * 1.35);
                let p = if i % 5 == 0 {
                    origin + side * front * 1.26 - dir * (0.12 + u * 0.56) + UP * u * 0.98
                } else {
                    pos(flat(origin), height) + dir * (travel - 0.31) + side * sweep
                };
                let r = (0.22 + 0.82 * u) * (0.74 + 0.57 * rand(seed + 712));
                let opacity = smooth(age * 18.) * (1. - smooth((u - 0.24) * 1.32));
                let tint = vec3(0.18, 0.125, 0.126) + PINK * (0.38 * (1. - u).powi(2));
                let axis = (dir + side * 0.34 + UP * (0.06 + 0.45 * u)).normalize_or_zero();
                self.card(
                    p,
                    axis * r * 1.4,
                    self.cam.eye.cross(axis).normalize_or_zero() * r * 0.7,
                    tint.extend(opacity * if burst { 0.65 } else { 0.39 }),
                    26.,
                    rand(seed + 41) * 61.,
                );
            } else {
                let force = if burst { 1.32 } else { 1. };
                let v = side * (1.8 + rand(seed + 290) * 3.43)
                    + dir * (rand(seed + 23) * 7.4 - 1.58)
                    + UP * (1.2 + rand(seed + 71) * 3.17);
                let p = origin + v * force * age - UP * (10.4 * age * age);
                if p.y > 0. {
                    let size = (0.019 + 0.095 * rand(seed * 43).powi(2))
                        * force
                        * (1. - smooth((u - 0.73) * 3.71));
                    self.chip(p, origin, size, seed, age, PINK);
                }
            }
        }
    }

    pub(crate) fn chip(
        &mut self,
        p: Vec3,
        source: Vec3,
        r: f32,
        seed: usize,
        age: f32,
        tint: Vec3,
    ) {
        let shadow = pos(flat(p) + flat(p - source) * p.y * 0.18, 0.021);
        self.card(
            shadow,
            Vec3::X * r * 1.58,
            Vec3::Z * r * 1.28,
            vec4(0.004, 0.002, 0.006, 0.81 / (1. + p.y)),
            12.,
            0.,
        );
        let spin = Quat::from_rotation_y(rand(seed) * TAU + age * 8.)
            * Quat::from_rotation_x(rand(seed + 53) * TAU + age * 13.);
        let x = spin * Vec3::X * r;
        let y = spin * UP * r * (0.36 + rand(seed + 217) * 0.56);
        let z = spin * Vec3::Z * r * 0.57;
        let rim = [x, z - x * 0.25, -x * 0.84, -z];
        let light = (source - p).normalize_or_zero();
        for j in 0..4 {
            let a = rim[j];
            let b = rim[(j + 1) % 4];
            for c in [y + x * 0.32, -y * 0.66] {
                let mut n = (b - a).cross(c - a).normalize_or_zero();
                n *= n.dot(c).signum();
                let glow = n.dot(light).max(0.).powi(3) * (-age * 5.).exp();
                let col = vec3(0.025, 0.016, 0.024) * self.sun(n) + tint * glow * 0.74;
                self.face([p + a, p + b, p + c], col, 2.);
            }
        }
    }
}

// Reconstruct the same particles when stepping or scrubbing in either direction.
fn emission(
    i: usize,
    elapsed: f32,
    release: f32,
    burst: bool,
    delay: f32,
    period: f32,
) -> Option<(f32, usize)> {
    let start = rand(i + 174) * if burst { 0.044 } else { delay };
    let cycle = ((elapsed - start) / period).floor();
    if cycle < 0. || (burst && cycle > 0.) {
        return None;
    }
    let age = elapsed - start - period * cycle;
    (age >= release).then_some((age, i + cycle as usize * 113))
}
