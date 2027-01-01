use crate::{
    draw::*,
    sim::{
        Actor, BEAM_COOLING, BEAM_REACH, BEAM_WINDUP, Body, DT, Effect, Kind, Snapshot, Spell,
        beam_distance,
    },
    spells::{plasma::Jet, stream::Path},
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

fn living(state: &Snapshot, v: Effect) -> bool {
    state.play.is_some() && v.direct.is_some_and(|i| state.actors[i].kind.living())
}
fn struck_rock(state: &Snapshot, v: Effect) -> Option<&Actor> {
    if state.play.is_some() {
        v.direct
            .map(|j| &state.actors[j])
            .filter(|p| p.kind == Body::Rock)
    } else {
        state.actors.iter().find(|p| hits_rock(v, p))
    }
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
        if state.beam_study && (BEAM_WINDUP - 9..=BEAM_WINDUP).contains(&state.tick) {
            let power = smooth(1. - (BEAM_WINDUP - state.tick) as f32 / 9.);
            let palm = state.actors[0].hand();
            self.glow(palm, palm, PINK * power * 0.35, 0.9);
            self.inflow(
                pos(palm, 1.32),
                0.07,
                0.65,
                4.5 * self.time,
                0.4 * power,
                531,
            );
            self.knot(pos(palm, 1.32), Vec3::X, 1., power, 533);
        }
        // A swept beam leaves sparks where it was.
        for &(tick, ray) in &state.beam_history {
            if !self.show_cast(ray.a, ray.lift) {
                continue;
            }
            let k = tick as usize * 19 + ray.source * 5 + ray.owner * 11;
            let high = if ray.height > 0. { ray.height } else { 1.31 };
            let from = if state.play.is_some() {
                let part = ray.a.distance(ray.shed) / ray.a.distance(ray.b).max(0.01);
                pos(ray.shed, 1.31 + (high - 1.31) * part.min(1.))
            } else {
                pos(ray.a, 1.31).lerp(pos(ray.b, high), rand(k + 35))
            };
            let off = pos(circle(TAU * rand(k + 37)), rand(k + 81) - 0.5);
            let t = self.ticks(state.tick - tick) * DT;
            let r = 0.016 + 0.022 * rand(k + 3).powi(2);
            self.droplet(from + off * 0.14, off * 2.4, t, 0.33, r);
        }
        if state.play.is_some() {
            self.plasma(state);
        }
        // Thrown light follows its own path; a beam turned by a guard stays straight.
        for v in rays(state).filter(|v| state.play.is_none() || v.owner != v.source) {
            if self.show_cast(v.a, v.lift) {
                self.beam_ray(state, v);
            }
        }
    }

    fn beam_ray(&mut self, state: &Snapshot, v: Effect) {
        let release = v.age * BEAM_COOLING;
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
        let end = if living(state, v) {
            crate::spells::impact::entry(v)
        } else if v.height > 0. {
            pos(v.b, v.height)
        } else {
            struck_rock(state, v).map_or(pos(v.b, 1.29), |p| stone_contact(v, *p))
        };
        let loose = smooth(release / 0.55);
        let path = Path::new(vec![start, end]);
        let size = v.size() * if from_hand { 1. } else { 0.8 };
        let live = matches!(v.kind, Kind::Ray(Spell::Beam) | Kind::Tail(Spell::Beam));
        if live {
            self.beam_light(&path, 0., size);
        }
        self.jet_body(&Jet {
            core: 1.,
            path: &path,
            size,
            whole: 1. - smooth((release - 0.12) / 0.5),
            loose,
            root: from_hand,
            stopped: hit,
            seed: v.owner * 37,
        });
        if release == 0. {
            if from_hand {
                self.knot(start, path.dir(0.), v.size().sqrt(), 1., v.owner * 37 + 5);
            }
            if !hit && !v.quenched && beam_distance(v.beam_ticks) < BEAM_REACH {
                self.front(end, path.dir(path.length()), v.size(), v.owner * 37 + 9);
            }
        }
        if hit {
            self.beam_contact(
                state,
                v,
                end,
                (end - start).normalize_or(Vec3::X),
                impact,
                release,
            );
        }
    }

    /// Light a beam throws on what is close to it.
    pub(crate) fn beam_light(&mut self, path: &Path, bend: f32, size: f32) {
        let beat = 0.85 + 0.3 * self.throb(3);
        self.path_glow(
            path,
            bend,
            vec3(0.92, 0.03, 0.62) * (0.36 * beat),
            0.9 * size.sqrt(),
        );
        let end = flat(path.at(0.));
        self.plasma_glow(end, end, 0.22 * beat, 0.8);
    }
    pub(crate) fn beam_contact(
        &mut self,
        state: &Snapshot,
        v: Effect,
        end: Vec3,
        dir: Vec3,
        impact: f32,
        release: f32,
    ) {
        let rock = struck_rock(state, v);
        let person = living(state, v);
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
        let s = v.size().sqrt();
        let seed = v.source * 91 + v.direct.unwrap_or(40) * 7;
        if v.ward_normal.is_some() {
            // A ward answers with its own gold.
            let a = 0.8 * smooth(12. * elapsed) * (1. - smooth(release * 6.));
            self.ward_warmth(end + normal * 0.05, 0.9 * s, a);
        }
        let a = 1. - smooth(release * 5.);
        // It bites hardest at first.
        let bite = (-impact * 9.).exp();
        if a > 0. {
            let p = end + normal * 0.03;
            let beat = 0.8 + 0.4 * self.throb(seed);
            self.plasma_glow(v.b, v.b, (0.55 * beat + 0.5 * bite) * a, 1.15 * s);
            let bulk = v
                .direct
                .filter(|_| person)
                .map_or(0., |i| state.actors[i].bulk());
            self.breaks(p, normal, s * (1. + 0.45 * bite), bulk, a, seed);
        }
        if release > 0. {
            // What was pressed against it flies off.
            let t = release / BEAM_COOLING;
            for i in 0..7 {
                let k = seed + i * 43;
                let d = crate::spells::weft::round(normal, TAU * rand(k)) + normal * rand(k + 1);
                self.torn_off(
                    end + d * (0.3 * s + 1.1 * t),
                    d.normalize_or(normal),
                    s,
                    t,
                    k,
                );
            }
        }
    }

    pub(crate) fn beam_afterlight(&mut self, state: &Snapshot) {
        for v in rays(state)
            .rev()
            .filter(|v| matches!(v.kind, Kind::BeamTail))
        {
            if !self.show_cast(v.a, v.lift) {
                continue;
            }
            let light = 1. - smooth(v.age * BEAM_COOLING * 4.);
            if light > 0. {
                self.plasma_glow(v.a, v.b, light * 0.3, 0.85);
            }
        }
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
