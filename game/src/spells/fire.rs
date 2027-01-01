//! Fire. This file reads the snapshot; `blaze.rs` draws each flame.
use crate::{
    draw::*,
    sim::{Body, DT, Effect, Kind::*, Lull, Parcel, Snapshot, Spell::*, girth, size},
    spells::{beam::smooth, blaze::SCORCH},
};
use glam::{FloatExt, Vec2, Vec3, vec3, vec4};
use std::f32::consts::{PI, TAU};

/// Metres a second that a portion of a stream flies.
const PACE: f32 = 15.;
const HEAT: Vec3 = vec3(1.49, 0.34, 0.018);

/// One portion of a fire stream. It keeps the path on which it left the hand.
pub(crate) struct Flame {
    pub at: Vec3,
    pub dir: Vec3,
    /// Distance flown.
    pub run: f32,
    /// Half width of the spreading fire here.
    pub wide: f32,
    /// Seconds since it burned out in open air, 0 while it flies.
    pub spent: f32,
    pub key: usize,
    /// Rune power, 1 to 3.
    pub power: u8,
    /// How much fire this portion holds, 0 to 1. Neighbours share it, so fire flies in clumps.
    pub vigor: f32,
    /// How fast the aim swung as it left the hand, 0 to 1.
    pub swing: f32,
    /// Toward the fire thrown just after this portion. Swung tongues trail back along it.
    pub tail: Vec3,
}

impl Flame {
    /// How well strong fire hangs together in a sweep: 0 for one rune, 1 for three.
    pub fn bond(&self) -> f32 {
        0.5 * f32::from(self.power.saturating_sub(1))
    }
    /// Swung fire is thrown in uneven clumps. Between them there is little or nothing.
    pub fn full(&self) -> f32 {
        let fill = self.vigor + 0.05 * self.power as f32 + 0.14 * self.bond() - 0.17;
        1. - self.swing * (1. - smooth(fill / 0.26))
    }
}

/// Slow uneven noise over the ticks at which fire is thrown.
fn clump(born: u32, owner: usize) -> f32 {
    let x = born as f32 / 4.3 + owner as f32 * 31.;
    let i = x as usize % 4096;
    let wave = rand(i * 7 + 3).lerp(rand(i * 7 + 10), smooth(x.fract()));
    0.75 * wave + 0.25 * rand(born as usize % 8192 * 5 + 1)
}

/// Where a stopped parcel struck.
pub(crate) struct Landing {
    pub at: Vec3,
    pub dir: Vec3,
    pub age: f32,
    pub key: usize,
    pub order: usize,
    /// Ward normal, if a ward stopped it.
    pub surface: Option<Vec2>,
    /// Centre, radius and whether it is a character.
    pub target: Option<(Vec3, f32, bool)>,
    pub power: u8,
}

/// Something a portion of a stream left at one place of its way.
pub(crate) struct Shed {
    pub from: Vec3,
    pub dir: Vec3,
    pub age: f32,
    pub wide: f32,
    pub key: usize,
    pub order: usize,
}

pub(crate) struct Burst {
    pub at: Vec3,
    /// Full splash radius from the simulation.
    pub reach: f32,
    pub age: f32,
    pub t: f32,
    /// How far the shot had flown.
    pub flight: f32,
    pub charge: f32,
    pub heavy: bool,
    pub normal: Option<Vec2>,
    pub dir: Vec3,
    /// Who was struck, or the middle of the blast. The gas opens here first.
    pub struck: Vec2,
    pub key: usize,
    pub power: u8,
}
impl Burst {
    /// Radius of the shot as it struck.
    pub fn head(&self) -> f32 {
        shot_radius(self.heavy, self.charge, self.flight, self.power)
    }
}
fn shot_radius(heavy: bool, charge: f32, flight: f32, power: u8) -> f32 {
    let r = if heavy {
        // It leaves the hands as large as it was there and swells on its way.
        0.17 + charge * (0.08 + 0.26 * smooth(flight / 3.2))
    } else {
        0.25
    };
    r * size(power)
}

pub(crate) struct Ball {
    pub at: Vec3,
    pub dir: Vec3,
    pub radius: f32,
    pub flight: f32,
    pub heavy: bool,
    pub power: u8,
}

/// One burning spot on a character.
pub(crate) struct Lick {
    pub root: Vec3,
    pub out: Vec3,
    pub length: f32,
    pub key: usize,
}

impl Frame {
    pub(crate) fn across(&self, axis: Vec3) -> Vec3 {
        self.cam.eye.cross(axis).normalize_or(self.cam.right)
    }
    /// Every portion in the air or just burned out, oldest first.
    fn flames(&self, state: &Snapshot, owner: usize) -> Vec<Flame> {
        let turn = |f: &Parcel| {
            let near = state
                .fire_history
                .iter()
                .filter(|g| g.ray.owner == owner && g.ray.born.abs_diff(f.ray.born) == 1);
            near.map(|g| g.dir.angle_to(f.dir).abs()).fold(0., f32::max)
        };
        let tail = |f: &Parcel| {
            let next = state
                .fire_history
                .iter()
                .find(|g| g.ray.owner == owner && g.ray.born == f.ray.born + 4);
            next.map_or(pos(f.dir, 0.) * -0.6, |g| pos(g.ray.b - f.ray.b, 0.))
                .clamp_length_max(2.3)
        };
        state
            .fire_history
            .iter()
            .filter(|f| f.ray.owner == owner && !f.quenched && !self.covered(f.ray.a, f.ray.lift))
            .filter(|f| f.stopped.is_none() || f.target.is_none() && f.surface.is_none())
            .map(|f| {
                let v = f.ray;
                let mut at = pos(v.b, parcel_height(f) + self.rise(v.a, v.lift));
                if state.play.is_some() && self.posed(owner) {
                    // Fire starts in the palm and joins its straight path after a step.
                    let palm = self.hands[owner][v.hand] - pos(v.a, 1.3);
                    let near = 1. - smooth(v.flight / 1.6);
                    at += palm.clamp_length_max(0.5) * near;
                }
                // Portions fly unevenly, so a swung stream tears instead of forming a rope.
                let key = v.born as usize % 8192 * 97 + owner * 41;
                let far = smooth((v.flight - 1.5) / 6.);
                at += pos(f.dir, 0.) * ((rand(key + 70) - 0.6) * 1.1 * far);
                let vigor = clump(v.born, owner);
                Flame {
                    at,
                    dir: pos(f.dir, 0.),
                    run: v.flight,
                    wide: (0.06 + 0.04 * (v.size() - 1.) * smooth(v.flight / 1.5) + v.flight * 0.1)
                        * (1. + ((0.86 + 0.9 * vigor) * v.size().powf(-0.5) - 1.) * far)
                        * v.size().powf(0.88)
                        * if f.fanned.is_some() { 1.28 } else { 1. },
                    spent: f.stopped.map_or(0., |t| self.ticks(state.tick - t) * DT),
                    key,
                    power: v.stack,
                    vigor,
                    swing: smooth((turn(f) - 0.03) / 0.09),
                    tail: tail(f),
                }
            })
            .collect()
    }

    /// A Bolt that builds up in the casting hand and becomes the shot, or falls apart there.
    pub(crate) fn bolt_in_hand(&mut self, l: &Lull, t: f32, gone: f32) {
        let q = (t / (l.full.max(1) as f32 * DT)).min(1.);
        let power = l.stack.clamp(1, 3);
        // The place the shot starts from, as in `Server::cast_part`.
        let muzzle = pos(l.at + l.dir * 0.68 + l.dir.perp() * 0.145, 1.23);
        let palm = if l.ended.is_some() {
            l.palm
        } else {
            self.hands[l.owner][1]
        };
        // Beside the hand and away from the head, so the face stays free.
        let out = pos(l.dir.perp(), 0.) * 0.7 + pos(l.dir, 0.) * 0.5 - UP * 0.5;
        let near = palm + out * (0.12 + 0.3 * shot_radius(false, 0., 0., power) * q);
        let p = near.lerp(muzzle, smooth((q - 0.6) / 0.4));
        let r = shot_radius(false, 0., 0., power);
        let left = 1. - smooth(gone / 0.25);
        // The glow of one rune would be lost on the lit ground.
        let lift = if power == 1 { 0.45 * (1. - q) } else { 0. };
        let c = HEAT * ((0.25 + 0.9 * q + lift) * smooth(q * 5.) * left);
        self.fire_glow(l.at, flat(p), c, 1.0 + (0.35 + 0.8 * r) * (0.4 + 0.6 * q));
        let key = l.start as usize % 4096 * 13 + l.owner * 101;
        if l.ended.is_some() {
            self.blaze_drop(p, r, q, gone, key);
        } else {
            self.blaze_hand(p, r, q, power, l.dir, key);
        }
    }

    fn charging(&mut self, state: &Snapshot, i: usize) {
        let actor = state.actors[i];
        let q = actor.charge;
        let p = if let Some(play) = &state.play {
            let aim = play.fighters[i].aim.normalize_or(actor.dir);
            self.hands[i][0] + pos(aim * (0.12 + q * 0.18), 0.12)
        } else {
            self.hands[i][0].lerp(self.hands[i][1], 0.5) + pos(actor.dir * 0.17, 0.04)
        };
        let stack = state
            .play
            .as_ref()
            .map_or(1, |play| play.fighters[i].gesture.power);
        let r = (0.1 + 0.44 * q.sqrt()) * size(stack);
        self.fire_glow(actor.at, flat(p), HEAT * (0.42 + q), 1.4 + r);
        let away = (flat(p) - actor.at).normalize_or(actor.dir);
        self.blaze_charge(p, r, q, stack, away);
    }

    fn tongue(&mut self, arc: [Vec3; 3], width: f32, heat: f32, life: f32, key: usize) {
        if life < 0.01 || width < 0.004 {
            return;
        }
        let [a, b, c] = arc;
        let side = self.cam.eye.cross(c - a).normalize_or(self.cam.right);
        let seed = rand(key) * TAU;
        let phase = self.time * 9. + seed;
        // Taper in the shader so diagonal triangle edges cannot kink the flow.
        self.strip(14, vec4(heat, 0.13, 2.48, life), 20., seed, |u| {
            let center = a.lerp(b, u).lerp(b.lerp(c, u), u);
            let curl = (u * 6. - phase).sin() * 0.28 * width * u;
            (center + side * curl, side * width * 0.8)
        });
    }
    fn coal(&mut self, p: Vec3, velocity: Vec3, age: f32, key: usize) {
        let life = 1. - smooth(age / (0.31 + rand(key) * 0.47));
        let drag = (-3.4 * age).exp();
        let pt = p + velocity * ((1. - drag) * 0.296) + UP * (age * 0.87 - age * age * 1.16);
        if pt.y > 0.025 && life > 0. {
            self.flare(
                pt,
                -velocity * 0.037 * drag - UP * 0.027,
                0.012 + 0.017 * rand(key + 7),
                vec4(3.4, 0.75, 0.025, life),
            );
        }
    }
    pub(crate) fn burning_character(&mut self, state: &Snapshot, id: usize, joints: &[Vec3; 17]) {
        let actor = state.actors[id];
        if actor.heat <= 0. {
            return;
        }
        let heat = smooth((actor.heat / 0.7).min(1.) * 1.3);
        let spine = (joints[3] - joints[0]).normalize_or(UP);
        let front = (joints[14] - joints[8])
            .cross(spine)
            .normalize_or(pos(actor.dir, 0.));
        let side = spine.cross(front).normalize_or(self.cam.right);
        let air = state.airflow(actor.at) * 2.8 - (actor.locomotion + actor.velocity) * 0.67;
        let trail = pos(air.clamp_length_max(4.2), 0.);
        let bulk = actor.bulk();
        self.fire_glow(
            flat(joints[0]),
            flat(joints[2]),
            HEAT * heat * 0.4 * bulk,
            1.25 * bulk,
        );
        let mut licks = Vec::with_capacity(8);
        for (leg, sign) in [(5, -1.), (11, 1.)] {
            let arm = leg + 3;
            let out = side * sign * bulk;
            let roots = [
                (joints[arm] + out * 0.09, 0.62),
                (joints[arm].lerp(joints[arm + 1], 0.74) + out * 0.06, 0.45),
                (
                    joints[0].lerp(joints[2], 0.59) + out * 0.13 + front * (sign * 0.13 * bulk),
                    0.6,
                ),
                (joints[leg].lerp(joints[leg + 1], 0.53) + out * 0.11, 0.52),
            ];
            for (slot, (root, length)) in roots.into_iter().enumerate() {
                licks.push(Lick {
                    root,
                    out: side * sign,
                    length: length * bulk,
                    key: id * 517 + leg * 37 + slot * 13,
                });
            }
        }
        let chest = joints[0].lerp(joints[2], 0.6);
        self.blaze_character(&licks, chest, heat, trail, actor.heat_power.max(1));
    }

    /// The rules forget a blast long before its smoke is gone, so the picture remembers it. A staged
    /// study can jump to any tick and must look the same as if it had played, so it keeps nothing.
    fn remember_blasts(&mut self, state: &Snapshot) {
        const MOST: usize = 24;
        let tick = state.tick;
        let mut ashes = std::mem::take(&mut self.ashes);
        let keep = state.play.is_some();
        ashes.retain(|a| keep && a.seen <= tick && a.age(tick) < SCORCH);
        let hits = |v: &&Effect| matches!(v.kind, Hit(Spark | Inferno));
        for &blast in state.effects.iter().filter(hits) {
            let ash = Ash { seen: tick, blast };
            let same = |a: &&mut Ash| {
                let b = a.blast;
                (b.owner, b.kind) == (blast.owner, blast.kind)
                    && b.a.distance_squared(blast.a) < 0.01
                    && (a.age(tick) - blast.age).abs() < 0.1
            };
            match ashes.iter_mut().find(same) {
                Some(a) => *a = ash,
                None => ashes.push(ash),
            }
        }
        ashes.drain(..ashes.len().saturating_sub(MOST));
        self.ashes = ashes;
    }
    fn blasts(&mut self, state: &Snapshot) {
        self.remember_blasts(state);
        let ashes = std::mem::take(&mut self.ashes);
        let mut spared = vec![];
        for ash in &ashes {
            let v = ash.blast;
            if !self.show_cast(v.a, v.lift) {
                continue;
            }
            self.by = v.owner;
            let age = if ash.seen == state.tick {
                v.age
            } else {
                (ash.age(state.tick) - self.lag * DT).max(v.age)
            };
            let whom = v.direct.and_then(|id| state.actors.get(id));
            let away = whom.map_or(Vec2::ZERO, |a| a.at - v.a);
            let burst = Burst {
                struck: v.a + away.clamp_length_max(0.7 * v.radius()),
                at: pos(v.a, if v.height > 0. { v.height } else { 1.05 }),
                reach: v.radius(),
                age,
                t: age / v.life,
                flight: v.flight,
                heavy: v.kind == Hit(Inferno),
                charge: v.charge,
                normal: v.ward_normal,
                dir: pos(v.b.normalize_or(Vec2::X), 0.),
                key: v.born as usize % 4096 * 53,
                power: v.stack,
            };
            // A flash over everything near, then the light of the flames until they are smoke.
            let flash = 1. - smooth(age / 0.12);
            let glow = 1. - smooth(age / if burst.heavy { 0.7 } else { 0.5 });
            if glow > 0.01 {
                let c = HEAT * ((1.5 * glow + 1.4 * flash) / v.size().sqrt());
                self.fire_glow(v.a, v.a, c, burst.reach * (1.5 + 0.7 * flash));
            }
            // The gas opens round everybody inside, not only round who was struck.
            for (i, a) in state.actors.iter().enumerate() {
                let near = a.at.distance(v.a) < 1.25 * burst.reach && (a.lift - v.lift).abs() < 1.;
                if age < 0.6
                    && near
                    && a.kind.living()
                    && spared.len() < 16
                    && !spared.contains(&i)
                    && !self.covered(a.at, a.lift)
                {
                    spared.push(i);
                    let middle = pos(a.at, a.waist() + self.rise(a.at, a.lift));
                    self.spared.push(middle.extend(1.15 * a.bulk()));
                }
            }
            self.blaze_burst(&burst);
        }
        self.ashes = ashes;
    }

    pub(crate) fn fire(&mut self, state: &Snapshot) {
        for (i, actor) in state.actors.iter().enumerate() {
            if state.play.is_some() && (actor.charge <= 0. || !self.posed(i)) {
                continue;
            }
            if !self.show_cast(actor.at, actor.lift) {
                continue;
            }
            if actor.charge > 0. {
                self.charging(state, i);
            }
            if actor.heat <= 0. || state.play.is_some() {
                continue;
            }
            let heat = actor.heat / 0.7;
            let rock = actor.kind == Body::Rock;
            let radius = actor.radius();
            let center = pos(actor.at, 0.018);
            let wind = pos(state.airflow(actor.at), 0.);
            let moving = pos(actor.locomotion, 0.).clamp_length_max(4.);
            let drift = (wind * 1.35 - moving * 0.12) * heat;
            self.card(
                center,
                Vec3::X * (radius + 0.86),
                Vec3::Z * (radius + 0.86),
                vec4(0.013, 0.004, 0.001, heat * 0.84),
                36.,
                0.41,
            );
            for j in 0..if rock { 14 } else { 7 } {
                let k = j * 99 + i * 613;
                let normal = pos(circle(rand(k) * TAU), 0.);
                let at = center
                    + normal * (radius + 0.055)
                    + UP * (0.09 + rand(k + 1) * if rock { 0.13 } else { 0.68 });
                let t = (self.time * 2.36 + rand(k + 11)).fract();
                let rise = UP * (0.53 + rand(k + 5) * 0.85) * heat;
                let curl = normal.cross(UP) * (0.13 * (t * TAU).sin());
                self.tongue(
                    [
                        at,
                        at + rise * t + curl + drift * t * 0.33,
                        at + rise * (0.43 + t) - curl + drift * t,
                    ],
                    heat * (0.26 + 0.31 * rand(k + 3)),
                    0.67,
                    heat * (PI * t).sin(),
                    k,
                );
                self.coal(at, normal * 1.18 + UP * 3.35, t * 0.63, k);
            }
        }
        let mut owners: Vec<_> = state
            .fire_history
            .iter()
            .filter(|f| !self.covered(f.ray.a, f.ray.lift))
            .map(|f| (f.ray.owner, f.ray.lift))
            .collect();
        owners.sort_unstable_by_key(|f| f.0);
        owners.dedup_by_key(|f| f.0);
        for (owner, lift) in owners {
            // One stream may cross a few steps of a stair. All of it hangs on the height of its caster.
            let caster = (state.actors.get(owner)).filter(|a| !self.covered(a.at, a.lift));
            match caster {
                Some(a) => self.sloped(a.at, a.lift),
                None => self.level(lift),
            }
            self.by = owner;
            let mut hot: Option<(Vec2, f32)> = None;
            let mut landings = vec![];
            // Oldest first, so fresh fire paints over the fading pieces.
            for f in state.fire_history.iter().filter(|f| f.ray.owner == owner) {
                if self.covered(f.ray.a, f.ray.lift) {
                    continue;
                }
                let landed = f.surface.is_some() || f.target.is_some();
                let Some(stop) = f.stopped.filter(|_| !f.quenched && landed) else {
                    continue;
                };
                let age = self.ticks(state.tick - stop) * DT;
                hot = Some((f.ray.b, age));
                let order = f.ray.born as usize;
                let mut at = pos(f.ray.b, parcel_height(f) + self.rise(f.ray.a, f.ray.lift));
                let mut target = f.target;
                if let Some(a) = target.map(|j| state.actors[j]) {
                    // Fire clings to a character who walks on. A blink leaves it behind to fray.
                    let lag = a.at - f.ray.b;
                    let slack = lag.length() - a.radius() - girth(f.ray.stack, 0.) - 0.05;
                    if slack > 2. || self.covered(a.at, a.lift) {
                        target = None;
                    } else if slack > 0. && a.kind.living() {
                        at += pos(lag.normalize() * slack, 0.);
                    }
                }
                let land = Landing {
                    at,
                    dir: pos(f.dir, 0.),
                    age,
                    key: order % 4096 * 71 + owner * 13,
                    order,
                    surface: f.surface.map(|_| f.ray.ward_normal.unwrap_or(-f.dir)),
                    target: target.map(|j| {
                        let a = &state.actors[j];
                        let character = a.kind.living();
                        let h = if character { a.waist() } else { 0.62 };
                        (
                            pos(a.at, h + self.rise(a.at, a.lift)),
                            a.radius(),
                            character,
                        )
                    }),
                    power: f.ray.stack,
                };
                landings.push(land);
            }
            if let Some((at, age)) = hot {
                let c = HEAT * (1.1 * (1. - smooth(age / 0.5)));
                self.fire_glow(at, at, c, 2.3);
            }
            self.blaze_landings(&landings);
            let flames = self.flames(state, owner);
            // Three lights follow the fire round a bend.
            for third in 0..3 {
                let part = |f: &&Flame| f.spent == 0. && ((f.run / 2.95) as usize).min(2) == third;
                let mut some = flames.iter().filter(part);
                if let Some(a) = some.next() {
                    let b = some.next_back().unwrap_or(a);
                    self.fire_glow(flat(a.at), flat(b.at), HEAT * 0.4, 1.85);
                }
            }
            for f in state.fire_history.iter().filter(|f| f.ray.owner == owner) {
                let v = f.ray;
                let key = v.born as usize % 8192 * 97 + owner * 41;
                let place = 1.6 + 7. * rand(key + 90);
                if f.quenched || v.flight < place || self.covered(v.a, v.lift) {
                    continue;
                }
                let back = v.flight - place;
                let since = f.stopped.map_or(0., |t| self.ticks(state.tick - t) * DT);
                let high = 1.3 - 0.09 * place + 0.012 * place * place + self.rise(v.a, v.lift);
                self.blaze_shed(&Shed {
                    from: pos(v.b - f.dir * back, high),
                    dir: pos(f.dir, 0.),
                    age: back / PACE + since,
                    wide: (0.06 + 0.1 * place) * v.size().powf(0.88),
                    key,
                    order: v.born as usize,
                });
            }
            self.blaze_stream(&flames);
        }
        self.blasts(state);
        for &v in &state.effects {
            if !self.show_cast(v.a, v.lift) {
                continue;
            }
            self.by = v.owner;
            match v.kind {
                Shot(s @ (Spark | Inferno)) => {
                    let heavy = s == Inferno;
                    let ball = Ball {
                        at: pos(v.a, 1.23),
                        dir: pos(v.b, 0.),
                        radius: shot_radius(heavy, v.charge, v.flight, v.stack),
                        flight: v.flight,
                        heavy,
                        power: v.stack,
                    };
                    let tail = v.a - v.b * v.flight.min(2.2);
                    self.fire_glow(v.a, tail, HEAT * 1.15, 1.35 + ball.radius);
                    self.blaze_ball(&ball);
                }
                _ => {}
            }
        }
    }
}

/// A blast that has been seen, with the tick at which it was seen last.
pub(crate) struct Ash {
    seen: u32,
    blast: Effect,
}
impl Ash {
    /// Seconds since it went off.
    fn age(&self, tick: u32) -> f32 {
        self.blast.age + (tick - self.seen) as f32 * DT
    }
}

fn parcel_height(f: &Parcel) -> f32 {
    let v = f.ray;
    if v.height > 0. {
        v.height
    } else {
        1.3 - 0.09 * v.flight + 0.012 * v.flight * v.flight
    }
}
