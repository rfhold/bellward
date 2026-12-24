//! Fire. This file reads the snapshot; `blaze.rs` draws each flame.
use crate::{
    draw::*,
    sim::{Body, DT, Kind::*, Parcel, Snapshot, Spell::*, girth, size},
    spells::beam::smooth,
};
use glam::{Vec2, Vec3, vec3, vec4};
use std::f32::consts::{PI, TAU};

const HEAT: Vec3 = vec3(1.49, 0.34, 0.018);

/// An unbroken run of travelling fire. `at` measures flight distance from the hand.
pub(crate) struct Jet {
    points: Vec<(Vec3, f32, f32)>,
    pub start: f32,
    pub end: f32,
    /// Ticks since the caster last fed the stream.
    pub since: f32,
    /// Rune power, 1 to 3.
    pub power: u8,
}
impl Jet {
    /// Centre, half width and direction at a flight distance.
    pub fn at(&self, d: f32) -> (Vec3, f32, Vec3) {
        let i = self
            .points
            .windows(2)
            .position(|w| d <= w[1].2)
            .unwrap_or(self.points.len() - 2);
        let (a, b) = (self.points[i], self.points[i + 1]);
        let f = ((d - a.2) / (b.2 - a.2).max(0.001)).clamp(0., 1.);
        let before = self.points[i.saturating_sub(1)].0;
        let after = self.points[(i + 2).min(self.points.len() - 1)].0;
        (
            a.0.lerp(b.0, f),
            a.1 + (b.1 - a.1) * f,
            (after - before).normalize_or(Vec3::X),
        )
    }
    pub fn length(&self) -> f32 {
        self.end - self.start
    }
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
    /// Centre, radius and whether it is a Keeper.
    pub target: Option<(Vec3, f32, bool)>,
    pub power: u8,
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
        0.34 + charge * (0.23 + 0.25 * smooth(flight / 2.3))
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

/// One burning spot on a Keeper.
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
    fn jets(&self, state: &Snapshot, owner: usize) -> Vec<Jet> {
        let mut jets: Vec<Jet> = vec![];
        let mut last: Option<(u32, Vec3, Vec2, u8)> = None;
        for f in state
            .fire_history
            .iter()
            .rev()
            .filter(|f| f.ray.owner == owner && f.stopped.is_none_or(|t| t == state.tick))
        {
            let v = f.ray;
            let end = pos(v.b, parcel_height(f));
            let width = (0.1 + v.flight.min(6.) * 0.115)
                * v.size()
                * if f.fanned.is_some() { 1.28 } else { 1. };
            let joined = last.is_some_and(|(tick, p, d, power)| {
                v.stack == power
                    && v.born + 1 == tick
                    && end.distance(p) < 1.25
                    && d.dot(f.dir) > 0.985
            });
            if !joined {
                let fresh = v.born == state.tick && state.play.is_some();
                let back = (v.b - v.a).length().min(1.04);
                let first = if fresh {
                    (self.hands[owner][v.hand], width, 0.)
                } else {
                    (
                        end - pos(f.dir, 0.) * back,
                        width * 0.7,
                        (v.flight - back).max(0.),
                    )
                };
                jets.push(Jet {
                    points: vec![first],
                    start: first.2,
                    end: first.2,
                    since: (state.tick - v.born) as f32,
                    power: v.stack,
                });
            }
            let jet = jets.last_mut().unwrap();
            jet.points.push((end, width, v.flight.max(jet.end + 0.001)));
            jet.end = v.flight.max(jet.end + 0.001);
            last = Some((v.born, end, f.dir, v.stack));
        }
        jets.retain(|j| j.length() > 0.05);
        jets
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
        self.blaze_charge(p, r, q, stack);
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
    pub(crate) fn burning_keeper(&mut self, state: &Snapshot, id: usize, joints: &[Vec3; 17]) {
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
        self.fire_glow(flat(joints[0]), flat(joints[2]), HEAT * heat * 0.4, 1.25);
        let mut licks = Vec::with_capacity(8);
        for (leg, sign) in [(5, -1.), (11, 1.)] {
            let arm = leg + 3;
            let out = side * sign;
            let roots = [
                (joints[arm] + out * 0.09, 0.62),
                (joints[arm].lerp(joints[arm + 1], 0.74) + out * 0.06, 0.45),
                (
                    joints[0].lerp(joints[2], 0.59) + out * 0.13 + front * (sign * 0.13),
                    0.6,
                ),
                (joints[leg].lerp(joints[leg + 1], 0.53) + out * 0.11, 0.52),
            ];
            for (slot, (root, length)) in roots.into_iter().enumerate() {
                licks.push(Lick {
                    root,
                    out,
                    length,
                    key: id * 517 + leg * 37 + slot * 13,
                });
            }
        }
        self.blaze_keeper(&licks, heat, trail, actor.heat_power.max(1));
    }

    pub(crate) fn fire(&mut self, state: &Snapshot) {
        for (i, actor) in state.actors.iter().enumerate() {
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
        for owner in 0..2 {
            let mut hot: Option<(Vec2, f32)> = None;
            let mut landings = vec![];
            // Oldest first, so fresh fire paints over the fading pieces.
            for f in state.fire_history.iter().filter(|f| f.ray.owner == owner) {
                let Some(stop) = f.stopped.filter(|_| !f.quenched) else {
                    continue;
                };
                let age = (state.tick - stop) as f32 * DT;
                if f.surface.is_some() || f.target.is_some() {
                    hot = Some((f.ray.b, age));
                }
                let order = f.ray.born as usize;
                let mut at = pos(f.ray.b, parcel_height(f));
                let mut target = f.target;
                if let Some(a) = target.map(|j| state.actors[j]) {
                    // Fire clings to a Keeper who walks on. A blink leaves it behind to fray.
                    let lag = a.at - f.ray.b;
                    let slack = lag.length() - a.radius() - girth(f.ray.stack, 0.) - 0.05;
                    if slack > 2. {
                        target = None;
                    } else if slack > 0. && a.kind == Body::Person {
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
                        let keeper = a.kind == Body::Person;
                        let h = if keeper { 0.95 } else { 0.62 };
                        (pos(a.at, h), a.radius(), keeper)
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
            for jet in self.jets(state, owner) {
                let (a, b) = (jet.at(jet.start).0, jet.at(jet.end).0);
                self.fire_glow(flat(a), flat(b), HEAT * 0.52, 1.85);
                self.blaze_jet(&jet, owner);
            }
        }
        for &v in &state.effects {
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
                Hit(s @ (Spark | Inferno)) => {
                    let burst = Burst {
                        at: pos(v.a, if v.height > 0. { v.height } else { 1.05 }),
                        reach: v.radius(),
                        age: v.age,
                        t: v.progress(),
                        flight: v.flight,
                        charge: v.charge,
                        heavy: s == Inferno,
                        normal: v.ward_normal,
                        dir: pos(v.b.normalize_or(Vec2::X), 0.),
                        key: v.born as usize % 4096 * 53,
                        power: v.stack,
                    };
                    let fade = 1. - smooth(burst.t);
                    // A larger blast lights more ground, so it rises over a few frames and spreads thinner.
                    let wide = v.size();
                    let rise = 1. / wide + (1. - 1. / wide) * smooth(v.age / 0.12);
                    let c = HEAT * (1.35 * fade * rise / wide.sqrt());
                    self.fire_glow(v.a, v.a, c, burst.reach * 1.35);
                    self.blaze_burst(&burst);
                }
                _ => {}
            }
        }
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
