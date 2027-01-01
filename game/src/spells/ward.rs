//! Shields: hard light with thickness that takes the blow. Guard is a thick braced plate, Wall a slab
//! out of the ground, Dome a wide vault. The surfaces stand where the rules have them. Every blow in
//! `memory.wards` dents them, sends a wave through them and leaves a scar that closes.
//! Shader kinds 9, 32, 33, 35 and 29 (`glass`), 34 (`caustic`) and 174 (`scar`) in `ink.wgsl`.
use crate::{
    draw::*,
    plume::{Plume, Show},
    sim::{
        DOME_HEIGHT, DT, Effect, GUARD_ANGLE, GUARD_BASE, GUARD_HEIGHT,
        Kind::*,
        NOVA_RADIUS, NOVA_TRAVEL, Snapshot,
        Spell::{self, *},
        WARD_FLOOR,
        memory::Wear,
        play::Cue,
        rules,
    },
    spells::{
        beam::smooth,
        storm::{bounced, cast_seed},
    },
};
use glam::{Quat, Vec2, Vec3, vec2, vec3, vec4};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const HONEY: Vec3 = vec3(1., 0.36, 0.009);
/// Ticks a weak spot takes to close.
const WEAR_HEAL: f32 = 66.;
const WHITE: Vec3 = vec3(1., 0.80, 0.46);
/// Height of a Wall of power 1.
const TALL: f32 = 2.26;
/// Speed of the wave that a blow sends through a shield, in m/s.
const WAVE: f32 = 9.5;
/// Fine enough for a dent, and always as many corners.
const FINE: [(usize, usize); 3] = [(36, 18), (46, 14), (84, 20)];

#[derive(Clone, Copy)]
struct Impact {
    point: Vec3,
    age: f32,
    sustained: bool,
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
}

fn contact(v: Effect, state: &Snapshot) -> Option<Impact> {
    let key = (v.owner, v.born);
    for hit in state.effects.iter().rev().filter(|s| s.struck == Some(key)) {
        let (at, age, sustained) = match hit.kind {
            Ray(s) | Tail(s) if hit.arrived() => (
                hit.b,
                shown(hit.contact_ticks, state) * DT,
                matches!(s, Beam | Fire | Breath | Chain | Ice | Link),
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
            });
        }
    }
    None
}

fn pressure(v: Effect, impact: Option<Impact>, state: &Snapshot) -> f32 {
    match impact {
        Some(hit) => smooth((hit.age + DT) / 0.078) * hit.energy().sqrt(),
        None => ebbing(v, state).map_or(0., |(_, p)| p),
    }
}

/// The loose end of a stream after the hand has let go: where it ended, and how hard it still pushes.
fn ebbing(v: Effect, state: &Snapshot) -> Option<(Impact, f32)> {
    let key = Some((v.owner, v.born));
    let mut flames = state.fire_history.iter().rev();
    let flame = flames
        .find(|f| f.ray.struck == key)
        .and_then(|f| f.stopped.map(|t| (t, &f.ray)));
    let mut beams = state.beam_history.iter().rev();
    let beam = beams.find(|(_, r)| r.struck == key).map(|(t, r)| (*t, r));
    let (tick, ray) = beam.into_iter().chain(flame).max_by_key(|(t, _)| *t)?;
    let dt = shown(state.tick - tick, state) * DT;
    let age = shown(ray.contact_ticks, state) * DT;
    let left = 1. - smooth(dt / 0.18);
    let point = pos(
        ray.b,
        ray.lift - v.lift + if ray.height > 0. { ray.height } else { 1.29 },
    );
    let hit = Impact {
        point,
        age: age + dt,
        sustained: true,
    };
    let push = smooth((age + DT) / 0.078) * beam_energy(age).sqrt() * left;
    (left > 0.).then_some((hit, push))
}

pub(crate) fn brace(owner: usize, state: &Snapshot) -> f32 {
    state
        .effects
        .iter()
        .find(|v| v.owner == owner && matches!(v.kind, Ward(Shield)))
        .map_or(0., |&v| pressure(v, contact(v, state), state))
}

/// A blow as this picture shows it: where on the surface, the way out of it, and its age in seconds.
#[derive(Clone, Copy)]
struct Blow {
    at: Vec3,
    out: Vec3,
    age: f32,
    force: f32,
    /// Something still pours on it: it holds its dent instead of springing back.
    stream: bool,
    /// How bright its wave runs: brighter on a wide shield.
    loud: f32,
    seed: usize,
}
impl Blow {
    /// A strong blow dents deeper and throws more, but it does not blind.
    fn bright(&self) -> f32 {
        self.force.min(0.55 + 0.35 * (self.force - 0.55).max(0.))
    }
    /// How far it pushes a place on the surface in, and how much light it stirs up there.
    fn push(&self, p: Vec3) -> (f32, f32) {
        let d = p.distance(self.at);
        let near = (-d * d * 2.3).exp();
        if self.stream {
            let shake = 0.185 + 0.025 * (self.age * 31.).sin();
            let run = d - WAVE * 0.5 * (self.age % 0.32);
            let ripple = (-run * run * 9.).exp() * (-d * 0.9).exp();
            let k = self.force / 0.7;
            return (
                k * (shake * near + 0.025 * ripple),
                k * (0.55 * near + 0.35 * ripple),
            );
        }
        let t = self.age;
        if t > 0.9 {
            return (0., 0.);
        }
        // In at once, back out past its place, then still.
        let dent = 0.34 * (-7.5 * t).exp() * (15. * t).cos();
        let run = d - WAVE * t;
        let left = (1. - t / 0.42).max(0.);
        let ring = (-run * run * 5.).exp() * left;
        let flash = 0.42 * (-t * 13.).exp() + 2.6 * near * near * (-t * 10.).exp();
        (
            self.force * (dent * near + 0.12 * ring * (run * 5.).cos()),
            self.bright() * (flash + self.loud * ring * (-0.45 * d).exp()),
        )
    }
}

/// The surface of one shield. `u` runs across it or round it, `w` from its top to its foot.
struct Shell {
    kind: Spell,
    base: Vec3,
    way: Vec2,
    r: f32,
    size: f32,
    seed: usize,
}
impl Shell {
    fn wide(&self) -> f32 {
        match self.kind {
            Shield => GUARD_BASE * self.size,
            _ => self.r,
        }
    }
    fn tall(&self) -> f32 {
        match self.kind {
            Shield => GUARD_HEIGHT * self.size,
            Dome => DOME_HEIGHT * self.r,
            _ => TALL * self.size.sqrt(),
        }
    }
    fn thick(&self) -> f32 {
        self.size.sqrt()
            * match self.kind {
                Wall => 0.21,
                Dome => 0.17,
                _ => 0.13,
            }
    }
    /// Slow uneven bends along an edge, -1 to 1.
    fn bend(&self, x: f32, key: usize) -> f32 {
        let phase = |i: usize| TAU * rand(self.seed + key + i);
        0.5 * (x * 2.3 + phase(0)).sin()
            + 0.3 * (x * 5.1 + phase(1)).sin()
            + 0.2 * (x * 9.7 + phase(2)).sin()
    }
    /// A round shell from its angle round the middle and down from the crown.
    fn round(&self, turn: f32, a: f32) -> Vec3 {
        let up = a.cos().max(0.);
        let up = if self.kind == Dome { up.powf(0.81) } else { up };
        self.base + pos(circle(turn) * (a.sin() * self.wide()), up * self.tall())
    }
    fn at(&self, u: f32, w: f32) -> Vec3 {
        match self.kind {
            Wall => {
                let x = (2. * u - 1.) * (self.r + 0.05 * self.bend(3. * w, 40) - 0.05);
                let top = self.tall() * (1. + 0.035 * self.bend(4. * u, 50));
                self.base + pos(self.way.perp() * x, (1. - w) * top)
            }
            Dome => self.round(TAU * u, w * FRAC_PI_2),
            _ => {
                // Its top is broad and its lower corners are lifted.
                let x = 2. * u - 1.;
                let (from, to) = (0.17 + 0.19 * x * x, 1. - 0.085 * x.powi(4));
                let a = (from + (to - from) * w) * FRAC_PI_2;
                self.round(self.way.to_angle() + x * GUARD_ANGLE, a)
            }
        }
    }
    /// The way out of the surface at a place on it.
    fn out(&self, p: Vec3) -> Vec3 {
        if self.kind == Wall {
            return pos(self.way, 0.);
        }
        let d = p - self.base;
        let (a, b) = (self.wide().powi(2), self.tall().powi(2));
        vec3(d.x / a, d.y / b, d.z / a).normalize_or(UP)
    }
    /// The place on the surface for something that struck at `d` from its middle.
    fn struck(&self, d: Vec3) -> Vec3 {
        if self.kind == Wall {
            let side = self.way.perp();
            let x = side.dot(flat(d)).clamp(-self.r, self.r);
            return self.base + pos(side * x, d.y.clamp(0., self.tall()));
        }
        let h = (d.y / self.tall()).clamp(0., 0.98);
        let a = if self.kind == Dome {
            h.powf(1. / 0.81)
        } else {
            h
        }
        .acos();
        self.round(self.turned(flat(d).to_angle()), a)
    }
    /// An angle that is still on this shell.
    fn turned(&self, turn: f32) -> f32 {
        if self.kind == Dome {
            return turn;
        }
        let off = self.way.to_angle();
        off + ((turn - off + PI).rem_euclid(TAU) - PI).clamp(-GUARD_ANGLE, GUARD_ANGLE)
    }
    /// The place some metres to the right of and above one on the surface.
    fn beside(&self, p: Vec3, x: f32, y: f32) -> Vec3 {
        let d = p - self.base;
        if self.kind == Wall {
            return self.struck(d + pos(self.way.perp() * x, y));
        }
        let h = (d.y / self.tall()).clamp(0., 1.);
        let a = if self.kind == Dome {
            h.powf(1. / 0.81)
        } else {
            h
        }
        .acos();
        let turn = flat(d).to_angle() + x / (self.wide() * a.sin().max(0.35));
        self.round(
            self.turned(turn),
            (a - y / self.wide()).clamp(0., FRAC_PI_2),
        )
    }
    /// Coordinates that turn with the shield, so that the streaks in it stay where they are.
    fn own(&self, p: Vec3) -> Vec2 {
        let d = flat(p - self.base);
        if self.kind == Dome {
            return d;
        }
        vec2(self.way.perp().dot(d), self.way.dot(d))
    }
    /// Where it starts to grow, and the longest way from there.
    fn root(&self) -> (Vec3, f32) {
        match self.kind {
            Wall => (self.base, 3.3),
            Dome => (self.base + UP * self.tall(), 1.45 * self.r),
            _ => (self.base + pos(self.way * self.wide() * 0.8, 1.15), 1.75),
        }
    }
}

impl Frame {
    pub(crate) fn shield(&mut self, v: Effect, s: Spell, state: &Snapshot) {
        let fighter = state.play.as_ref().and_then(|p| p.fighters.get(v.owner));
        if s == Shield && fighter.is_some_and(|f| f.broken && f.stagger > 0) {
            // `guard_breaks` shows its pieces.
            return;
        }
        let age = shown(state.tick - v.born + 1, state) * DT;
        let mut wards = state.play.iter().flat_map(|p| &p.memory.wards);
        let kept = wards.find(|k| (k.owner, k.born) == (v.owner, v.born));
        let gone = if matches!(v.kind, WardFade) {
            v.progress()
        } else {
            1. - ((v.life - v.age) / rules::FADE).clamp(0., 1.)
        };
        let left = 1. - gone;
        let shell = Shell {
            kind: s,
            base: pos(v.a, WARD_FLOOR),
            way: v.b,
            r: v.radius(),
            size: v.size(),
            seed: v.owner * 61 + 7,
        };
        let (root, long) = shell.root();
        let grown = if v.born == 0 {
            1.
        } else {
            (age / if s == Shield { 0.13 } else { 0.27 }).min(1.)
        };
        let front = (1. - (1. - grown).powi(2)) * long * shell.size + 4. * smooth(4. * grown - 3.);
        let wear = kept.map_or(&[][..], |k| &k.wear);
        let blows = self.blows(&shell, wear, v, state);
        // Whoever holds it on keeps it moving. After a tap it stands still.
        let alive = smooth(kept.map_or(0., |k| shown(k.held, state)) / 24.);
        self.panes(&shell, &blows, root, [front, left, alive]);
        if s == Wall {
            // What lies behind it is bent a little.
            let tall = 0.5 * shell.tall();
            let x = pos(shell.way.perp() * (0.97 * shell.r), 0.);
            let at = shell.base + UP * tall;
            let mut lens = Plume::new(Show::Lens, shell.seed, at, x, UP * tall, 0.);
            lens.cover = 0.42 * left * smooth(front / long);
            self.gas(lens);
        }
        for (w, b) in wear.iter().zip(&blows) {
            let healed = shown(w.age, state) / WEAR_HEAL;
            self.ward_scar(&shell, b, healed, left);
        }
        for b in &blows {
            self.ward_answer(&shell, b, left);
            if !b.stream {
                let light = 0.75 * b.bright() * (-9. * b.age).exp() * left;
                // A stream that stops at the shield lights nobody behind it.
                if light > 0.02
                    && b.force > 0.5
                    && let Some(l) = self.character_light.get_mut(v.owner)
                    && l[3] < light
                {
                    *l = vec3(1., 0.62, 0.22).extend(light).to_array();
                }
            }
        }
        self.crawling(&shell, v, state);
        self.foot(&shell, front, left, age);
        if gone > 0. {
            self.ward_motes(&shell, gone * if s == Shield { 0.29 } else { rules::FADE });
        }
    }

    /// Everything that strikes it now. The marks of `wear` come first and in their order.
    fn blows(&self, shell: &Shell, wear: &[Wear], v: Effect, state: &Snapshot) -> Vec<Blow> {
        let key = Some((v.owner, v.born));
        let contact = contact(v, state);
        let poured = contact.is_some_and(|c| c.sustained)
            || state.beam_history.iter().any(|(_, r)| r.struck == key)
            || state.fire_history.iter().any(|f| f.ray.struck == key)
            || state
                .effects
                .iter()
                .any(|e| e.struck == key && matches!(e.kind, Ray(Ice | Link) | Tail(Ice | Link)));
        let blow = |at: Vec3, age: f32, force: f32, stream: bool| Blow {
            at,
            out: shell.out(at),
            age,
            force,
            stream,
            loud: if shell.kind == Shield { 2.6 } else { 5.5 },
            seed: v.owner * 977 + (at.x * 131. + at.y * 71. + at.z * 37.).abs() as usize % 900,
        };
        let mut all: Vec<_> = wear
            .iter()
            .map(|w| {
                // A stream keeps its mark young.
                let small = ((w.force - 0.25) / 0.025).fract();
                let stream = poured && !(0.02..0.98).contains(&small) && w.force < 0.999;
                let age = shown(w.age, state) * DT;
                let mut b = blow(shell.struck(w.at), age, w.force, false);
                if stream {
                    b.age += 1.;
                }
                b
            })
            .collect();
        if let Some(c) = contact {
            let at = shell.struck(c.point - shell.base);
            let known = |b: &Blow| b.age < 0.5 && b.at.distance(at) < 1.4;
            if c.sustained {
                all.push(blow(at, c.age, 0.7, true));
            } else if !all.iter().any(known) {
                all.push(blow(at, c.age, 0.8, false));
            }
        } else if let Some((c, push)) = ebbing(v, state) {
            let at = shell.struck(c.point - shell.base);
            all.push(blow(at, c.age, 0.7 * push, true));
        }
        all
    }

    /// The body: what faces away first, then what faces the camera.
    fn panes(&mut self, shell: &Shell, blows: &[Blow], root: Vec3, now: [f32; 3]) {
        let [front, left, alive] = now;
        let which = [Shield, Wall, Dome]
            .iter()
            .position(|&k| k == shell.kind)
            .unwrap();
        let ((n, m), kind) = (FINE[which], [9., 32., 33.][which]);
        let (eye, thick, t) = (self.cam.eye, shell.thick(), self.time);
        let row = n + 1;
        let id = |i: usize, j: usize| j * row + i;
        let mut rest = Vec::with_capacity(row * (m + 1));
        let mut spots = Vec::with_capacity(row * (m + 1));
        for j in 0..=m {
            for i in 0..=n {
                let p = shell.at(i as f32 / n as f32, j as f32 / m as f32);
                let out = shell.out(p);
                let (mut push, mut stir) = (0., 0.);
                for b in blows {
                    let (d, l) = b.push(p);
                    push += d;
                    stir += l;
                }
                // It never stands quite still. The foot does.
                let own = shell.own(p);
                let sway = 0.020
                    * alive
                    * ((own.x * 1.3 + p.y * 1.7 + t * 1.6).sin()
                        + 0.6 * (own.y * 1.9 - t * 1.2).sin());
                let held = smooth((p.y - shell.base.y) * 3.);
                rest.push(out);
                spots.push((
                    p + out * ((sway - push.clamp(-0.3, 0.42)) * held),
                    stir * left,
                    own,
                ));
            }
        }
        let closed = shell.kind == Dome;
        let bent: Vec<Vec3> = (0..=m)
            .flat_map(|j| (0..=n).map(move |i| (i, j)))
            .map(|(i, j)| {
                let l = if i > 0 {
                    i - 1
                } else if closed {
                    n - 1
                } else {
                    0
                };
                let r = if i < n {
                    i + 1
                } else if closed {
                    1
                } else {
                    n
                };
                let x = spots[id(r, j)].0 - spots[id(l, j)].0;
                let y = spots[id(i, (j + 1).min(m))].0 - spots[id(i, j.max(1) - 1)].0;
                let out = rest[id(i, j)];
                let bent = x.cross(y).normalize_or(out);
                if bent.dot(out) < 0. { -bent } else { bent }
            })
            .collect();
        let vertex = |i: usize, inner: bool, normal: Vec3, kind: f32| {
            let (p, stir, own) = spots[i];
            let far = front - p.distance(root);
            let mut own = own;
            if shell.kind == Wall {
                // How far it is to the nearer end.
                own.y = shell.r - own.x.abs();
            }
            let p = if inner { p - bent[i] * thick } else { p };
            Vertex::new(
                p,
                (normal * (1. + stir)).extend(left),
                kind,
                own.x,
                own.y,
                far,
            )
        };
        let quad = |fx: &mut Vec<Vertex>, [a, b, c, d]: [Vertex; 4]| fx.extend([a, b, c, a, c, d]);
        let sheet = |fx: &mut Vec<Vertex>, inner: bool, near: bool| {
            for j in 0..m {
                for i in 0..n {
                    let faces = (rest[id(i, j)] + rest[id(i + 1, j + 1)]).dot(eye) > 0.;
                    if faces != near {
                        continue;
                    }
                    let four = [id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)];
                    quad(
                        fx,
                        four.map(|k| {
                            let out = if inner { -bent[k] } else { bent[k] };
                            vertex(k, inner, out, kind)
                        }),
                    );
                }
            }
        };
        sheet(&mut self.fx, false, false);
        sheet(&mut self.fx, true, !closed);
        if closed {
            sheet(&mut self.fx, true, true);
        } else {
            sheet(&mut self.fx, true, false);
            // The cut faces round it, where one sees how thick it is.
            let top = (0..n).map(|i| [id(i, 0), id(i + 1, 0)]);
            let foot = (0..n).map(|i| [id(i, m), id(i + 1, m)]);
            let ends = (0..m).flat_map(|j| [[id(0, j), id(0, j + 1)], [id(n, j), id(n, j + 1)]]);
            for [a, b] in top.chain(foot).chain(ends) {
                let along = spots[b].0 - spots[a].0;
                let mut out = along.cross(bent[a]).normalize_or(UP);
                if out.dot(spots[a].0 - shell.at(0.5, 0.5)) < 0. {
                    out = -out;
                }
                let four = [(a, false), (b, false), (b, true), (a, true)];
                quad(
                    &mut self.fx,
                    four.map(|(k, inner)| {
                        let round = if inner {
                            out - bent[k] * 0.5
                        } else {
                            out + bent[k] * 0.5
                        };
                        let kind = if shell.kind == Wall { 30. } else { 35. };
                        vertex(k, inner, round.normalize_or(out), kind)
                    }),
                );
            }
        }
        sheet(&mut self.fx, false, true);
    }

    /// The mark of a blow, laid on the surface.
    fn ward_scar(&mut self, shell: &Shell, b: &Blow, healed: f32, left: f32) {
        const N: usize = 10;
        if healed >= 1. || left <= 0.01 {
            return;
        }
        let c = vec4(b.force, healed, f32::from(b.stream), left);
        let half = 1.15 * shell.size.sqrt();
        let toward = if b.out.dot(self.cam.eye) > 0. {
            0.02
        } else {
            -0.02
        };
        let mut spots = vec![];
        for j in 0..=N {
            for i in 0..=N {
                let f = |k: usize| (k as f32 / N as f32 * 2. - 1.) * 1.15;
                let p = shell.beside(b.at, f(i) * half / 1.15, f(j) * half / 1.15);
                let out = shell.out(p);
                let (push, _) = b.push(p);
                let held = smooth((p.y - shell.base.y) * 3.);
                let p = p + out * (toward - push.clamp(-0.3, 0.42) * held);
                spots.push(Vertex::new(p, c, 174., f(i), f(j), (b.seed % 41) as f32));
            }
        }
        for j in 0..N {
            for i in 0..N {
                let k = j * (N + 1) + i;
                let [a, b, c, d] = [k, k + 1, k + N + 2, k + N + 1].map(|k| spots[k]);
                self.fx.extend([a, b, c, a, c, d]);
            }
        }
    }

    /// What a blow throws off, the light it makes, and the shock that bends the picture.
    fn ward_answer(&mut self, shell: &Shell, b: &Blow, left: f32) {
        let (t, seed) = (b.age, b.seed);
        let x = UP.cross(b.out).normalize_or(Vec3::X);
        let y = b.out.cross(x);
        let at = b.at + b.out * 0.05;
        // On a wide shield it has to be seen from farther off.
        let big = b.bright() * shell.size.sqrt() * if shell.kind == Shield { 0.95 } else { 1.5 };
        if b.stream {
            let left = left * b.force / 0.7;
            self.blush(at, 0.34, WHITE, 0.55 * left);
            self.blush(at, 0.95, HONEY, 0.22 * left);
            // Sparks slide off along the surface as long as it pours.
            for i in 0..(18. * left) as usize {
                let life = 0.16 + 0.22 * rand(seed + i * 7);
                let turns = t / life + rand(seed + i * 7 + 1);
                let k = seed + i * 7 + 131 * (turns as usize % 512);
                self.fly(at, [x, y, b.out], turns.fract() * life, life, 0.55, k);
            }
            return;
        }
        // Short and hard: a stronger blow is over sooner, not later.
        let flash = (1. - t / (0.15 - 0.07 * b.force)).max(0.) * left;
        self.blush(at, 0.46 * big, vec3(1., 0.92, 0.74), 3.1 * flash);
        self.blush(
            at,
            1.7 * big,
            HONEY,
            0.65 * (-(8. + 10. * b.force) * t).exp() * left,
        );
        // Its first splash: a few uneven tongues of light, flat on the surface.
        for i in 0..13 {
            let k = seed + 90 + i * 19;
            let u = t / (0.05 + 0.07 * rand(k));
            if u >= 1. {
                continue;
            }
            let turn = circle(TAU * rand(k + 1));
            let way = (x * turn.x + y * turn.y) + b.out * (0.5 * rand(k + 2));
            let long = big * (0.22 + 0.85 * rand(k + 3).powi(2)) * (0.45 + 0.55 * u);
            let from = at + way * (0.55 * u * long);
            self.lick_of_light(from, way * long, 0.030 * big * (1. - u), 1.9 - 0.8 * u, 1.);
        }
        let lamp = 1.3 * b.bright() * (-13. * t).exp() * left;
        if lamp > 0.03 {
            self.glow(flat(at), flat(at), HONEY * lamp * self.dim(flat(at)), 2.1);
        }
        let half = (0.35 + 8. * t) * shell.size.sqrt();
        let mut ring = Plume::new(Show::Shock, seed, at, x * half, y * half, 0.);
        ring.cover = 0.62 * b.force * (1. - t / 0.20).max(0.);
        self.gas(ring);
        for i in 0..(12. + 26. * b.force) as usize {
            let k = seed + 400 + i * 11;
            self.fly(
                at,
                [x, y, b.out],
                t,
                0.18 + 0.42 * rand(k + 5).powi(2),
                1.05 * b.force,
                k,
            );
        }
        for i in 0..(3. + 8. * b.force) as usize {
            let k = seed + 1200 + i * 17;
            let turn = circle(TAU * rand(k));
            let v = (x * turn.x + y * turn.y) * (1.4 + 2.8 * rand(k + 1)) * b.force
                + b.out * (0.7 + 1.9 * rand(k + 2))
                + UP * (0.8 + 1.4 * rand(k + 3));
            let from = at + (x * turn.x + y * turn.y) * (0.22 * rand(k + 4));
            let size = 0.030 + 0.075 * rand(k + 5).powi(2);
            self.splinter(from, v, t, 0.45 + 0.45 * rand(k + 6), size, k);
        }
    }

    /// One spark that leaves along the surface and falls. `way` is right, up and out.
    fn fly(&mut self, from: Vec3, way: [Vec3; 3], t: f32, life: f32, force: f32, k: usize) {
        let u = t / life;
        if !(0. ..1.).contains(&u) {
            return;
        }
        let turn = circle(TAU * rand(k + 1));
        let fast = (2.2 + 7. * rand(k + 2).powi(2)) * force;
        let v = (way[0] * turn.x + way[1] * turn.y) * fast
            + way[2] * (0.4 + 1.5 * rand(k + 3)) * force
            + UP * 0.6;
        let (p, now) = bounced(from, v, t);
        let size = (0.011 + 0.022 * rand(k + 4).powi(3)) * (1. - 0.5 * u);
        let tail = now * 0.050 * (1. - 0.4 * u);
        self.lick_of_light(p, tail, size, 1.85 - 1.1 * u, 1. - u.powi(3));
    }
    /// A streak of hot light that ends at `p`. `way` is its direction and length.
    fn lick_of_light(&mut self, p: Vec3, way: Vec3, wide: f32, heat: f32, left: f32) {
        let eye = self.cam.eye;
        let way = way - eye * way.dot(eye);
        let long = way.length().max(1.3 * wide);
        let way = way.normalize_or(self.cam.up);
        let side = eye.cross(way) * wide;
        let half = way * (0.5 * long);
        let mut s = Plume::new(Show::Spark, 0, p - half, half, side, 0.);
        (s.heat, s.cover, s.deep) = (heat, left, 0.08);
        self.gas(s);
    }

    /// A chip of the shield: solid, uneven, it tumbles, bounces, cools and goes out.
    fn splinter(&mut self, from: Vec3, v: Vec3, t: f32, life: f32, size: f32, k: usize) {
        let u = t / life;
        if !(0. ..1.).contains(&u) {
            return;
        }
        let (p, now) = bounced(from, v, t);
        // It lies still once it has landed.
        let spun = t.min(0.10 * v.length().min(5.)) * (6. + 9. * rand(k + 11));
        let axis = vec3(rand(k + 12) - 0.5, rand(k + 13) - 0.5, rand(k + 14) - 0.5);
        let mut turn = Quat::from_axis_angle(axis.normalize_or(Vec3::X), spun + 6. * rand(k + 15));
        if now == Vec3::ZERO {
            turn = Quat::from_rotation_y(6. * rand(k + 15));
        }
        let shrink = 1. - smooth(3. * u - 2.);
        let corner = |i: usize| {
            let c = circle(TAU * (i as f32 + 0.7 * rand(k + 20 + i)) / 4.);
            let far = size * shrink * (0.55 + 0.9 * rand(k + 30 + i));
            p + turn * vec3(c.x * far * 1.5, 0., c.y * far)
        };
        let out = turn * UP;
        let heat = 2.4 * (-7. * t).exp();
        let c = (out * (1. + heat)).extend(1.);
        let vertex = |i: usize| {
            let q = corner(i);
            Vertex::new(q, c, 29., q.x - p.x + rand(k) * 9., q.z - p.z, 9.)
        };
        let [a, b, c, d] = [0, 1, 2, 3].map(vertex);
        self.fx.extend([a, b, c, a, c, d]);
    }

    /// Lightning runs over the surface from where it struck.
    fn crawling(&mut self, shell: &Shell, v: Effect, state: &Snapshot) {
        let key = Some((v.owner, v.born));
        for hit in state.effects.iter().filter(|e| e.struck == key) {
            let (at, lit) = match hit.kind {
                Ray(Chain) | Tail(Chain) if hit.arrived() => (hit.b, 1.),
                Hit(Strike) if hit.age < 0.35 => (hit.a, 1. - hit.age / 0.35),
                _ => continue,
            };
            let h = if hit.height > 0. { hit.height } else { 1.29 };
            let from = shell.struck(pos(at, h) - shell.base);
            let seed = cast_seed(v.a, v.born) + hit.owner * 31;
            for i in 0..5 {
                let Some((k, a)) = self.beat(i, seed, 11., 0.7) else {
                    continue;
                };
                let mut p = from;
                let turn = circle(TAU * rand(k));
                for step in 0..2 {
                    let long = 0.30 + 0.75 * rand(k + 1 + step);
                    let bend = 0.5 * (rand(k + 3 + step) - 0.5);
                    let q = shell.beside(
                        p,
                        (turn.x - turn.y * bend) * long,
                        (turn.y + turn.x * bend) * long,
                    );
                    let off = shell.out(q) * 0.03;
                    let power = lit * a * (1. - 0.35 * step as f32);
                    self.arc(
                        p + off,
                        q + off,
                        off,
                        0.011 * power,
                        0.9 * power,
                        k + 40 * step,
                    );
                    p = q;
                }
            }
        }
    }

    /// Uneven light round the foot, dust while it rises, and its weak light at rest.
    fn foot(&mut self, shell: &Shell, front: f32, left: f32, age: f32) {
        let (root, _) = shell.root();
        let there = |p: Vec3| smooth((front - p.distance(root)) * 2.) * left;
        let n = [20, 26, 64][[Shield, Wall, Dome]
            .iter()
            .position(|&k| k == shell.kind)
            .unwrap()];
        let dim = self.dim(flat(shell.base)).sqrt();
        let half = 0.62 * shell.size.sqrt();
        let mut old: Option<[Vertex; 2]> = None;
        for i in 0..=n {
            let u = i as f32 / n as f32;
            let p = shell.at(u, 1.);
            let out = pos(flat(shell.out(p)).normalize_or(shell.way), 0.);
            let turn = if shell.kind == Dome {
                circle(TAU * u).x * 3.
            } else {
                4. * u
            };
            let wide = 0.8 * half * (1. + 0.45 * shell.bend(turn, 60));
            let ends = if shell.kind == Dome {
                1.
            } else {
                smooth(6. * u.min(1. - u) + 0.1)
            };
            let c = vec3(1.25, 0.56, 0.10).extend(0.42 * dim * there(p) * ends);
            let low = pos(flat(p), 0.036);
            let now = [
                Vertex::new(low - out * wide, c, 34., u, -1., 0.),
                Vertex::new(low + out * wide, c, 34., u, 1., 0.),
            ];
            if let Some([a, b]) = old {
                self.fx.extend([a, b, now[1], a, now[1], now[0]]);
            }
            old = Some(now);
        }
        let rest = HONEY * 0.24 * dim * left * smooth(front);
        match shell.kind {
            Wall => {
                let x = shell.way.perp() * (0.75 * shell.r);
                let at = flat(shell.base);
                self.glow(at - x, at + x, rest, 1.5);
            }
            Dome => {
                let at = flat(shell.base);
                self.glow(at, at, rest * 0.8, 0.95 * shell.r);
            }
            _ => {
                let at = flat(shell.base) + shell.way * (0.8 * shell.wide());
                self.glow(at, at, rest, 1.3);
            }
        }
        let t = age / 0.55;
        if t < 1. && shell.kind != Shield {
            for i in 0..14 {
                let k = shell.seed + 700 + i * 9;
                let p = shell.at(rand(k), 1.);
                let side = if rand(k + 1) < 0.35 { -1. } else { 1. };
                let out = pos(flat(shell.out(p)).normalize_or(shell.way), 0.) * side;
                let run = 0.75 * (1. - (1. - t).powi(2)) * (0.4 + 0.8 * rand(k + 2));
                let at = pos(flat(p + out * run), 0.10 + 0.22 * t * rand(k + 3));
                let tint = self.soil_thrown(flat(p), self.depth(flat(p)) > 0.);
                let size = (0.12 + 0.17 * rand(k + 4)) * (0.6 + 0.8 * t);
                self.dust(at, out, size, tint, 0.34 * smooth(8. * t) * (1. - t), k);
            }
        }
    }

    /// Bits of light that a lowered shield leaves behind.
    fn ward_motes(&mut self, shell: &Shell, t: f32) {
        let n = if shell.kind == Shield { 14 } else { 30 };
        for i in 0..n {
            let k = shell.seed + 1500 + i * 13;
            let p = shell.at(rand(k), rand(k + 1).sqrt());
            let v = shell.out(p) * (0.2 + 0.5 * rand(k + 2)) + UP * (0.5 * rand(k + 3));
            let from = p + v * 0.02;
            self.splinter(
                from,
                v,
                t,
                0.20 + 0.16 * rand(k + 4),
                0.02 + 0.04 * rand(k + 5).powi(2),
                k,
            );
        }
    }

    /// A guard that broke because its caster had no strength left. Its pieces fly off, away from the blow.
    pub(crate) fn guard_breaks(&mut self, cue: Cue) {
        self.by = cue.owner;
        let t = self.ticks(cue.age) * DT;
        let shell = Shell {
            kind: Shield,
            base: pos(cue.at, WARD_FLOOR),
            way: (cue.end - cue.at).normalize_or(Vec2::X),
            r: 1.18,
            size: 1.,
            seed: cue.owner * 61 + 7,
        };
        let hit = shell.at(0.5, 0.45);
        let back = -pos(shell.way, 0.);
        for i in 0..64 {
            let k = shell.seed + 2300 + i * 23;
            let p = shell.at(rand(k), rand(k + 1));
            let from_hit = p - hit;
            let near = (-from_hit.length() * 1.1).exp();
            let v = from_hit.normalize_or(UP) * (0.8 + 2.4 * rand(k + 2))
                + back * (0.3 + 3.6 * near * rand(k + 3))
                + UP * (0.4 + 1.6 * rand(k + 4));
            let size = 0.05 + 0.21 * rand(k + 5).powf(2.2);
            self.splinter(p, v, t, 0.36 + 0.14 * rand(k + 6), size, k);
        }
        let b = Blow {
            at: hit,
            out: -back,
            age: t,
            force: 1.,
            stream: false,
            loud: 0.,
            seed: cue.owner * 977 + 5,
        };
        self.ward_answer(&shell, &b, 1.);
    }
}
