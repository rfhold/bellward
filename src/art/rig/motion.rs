use super::*;
use std::f32::consts::{PI, TAU};
mod stance;

fn spin(v: Vec3) -> Quat {
    Quat::from_euler(EulerRot::YXZ, v.y, v.x, v.z)
}
fn soft(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub(super) fn arc(from: Vec3, to: Vec3) -> Quat {
    if let (Some(a), Some(b)) = (from.try_normalize(), to.try_normalize()) {
        Quat::from_rotation_arc(a, b)
    } else {
        Quat::IDENTITY
    }
}
pub(super) fn rest(rig: &Skeleton, root: Transform) -> Vec<Transform> {
    rig.joints
        .iter()
        .map(|b| root.mul_transform(Transform::from_translation(b.bind)))
        .collect()
}

// Solve a bend on a plane through the target and the anatomical pole.
fn hinge(a: Vec3, b: Vec3, c: Vec3, target: Vec3, pole: Vec3) -> (Vec3, Vec3) {
    let (upper, lower) = (a.distance(b), b.distance(c));
    let reach = (target - a).normalize_or(-Vec3::Y);
    let dist = target
        .distance(a)
        .clamp((upper - lower).abs() + 0.0001, upper + lower - 0.0001);
    let run = (upper * upper - lower * lower + dist * dist) / (2. * dist);
    let lift = (upper * upper - run * run).max(0.).sqrt();
    let tangent = (pole - reach * reach.dot(pole)).normalize_or(reach.any_orthonormal_vector());
    (a + reach * run + tangent * lift, a + reach * dist)
}

struct Pose<'a> {
    rig: &'a Skeleton,
    bones: Vec<Transform>,
}
impl Pose<'_> {
    fn fk(&mut self, i: usize, rotation: Quat) {
        let bone = self.rig.joints[i];
        let parent = self.bones[bone.parent];
        self.bones[i] = parent.mul_transform(
            Transform::from_translation(bone.bind - self.rig.p(bone.parent))
                .with_rotation(rotation),
        );
    }
    fn bend(&mut self, i: usize, target: Vec3, pole: Vec3, tip: Quat) {
        self.fk(i, Quat::IDENTITY);
        let a = self.bones[i].translation;
        let [start, middle, end] = [i, i + 1, i + 2].map(|j| self.rig.p(j));
        let (b, c) = hinge(a, a + middle - start, a + end - start, target, pole);
        self.bones[i].rotation = arc(middle - start, b - a);
        self.bones[i + 1] = Transform::from_translation(b).with_rotation(arc(end - middle, c - b));
        self.bones[i + 2] = Transform::from_translation(c).with_rotation(tip);
    }
}

#[derive(Default)]
pub(super) struct Motion {
    speed: f32,
    legs: f32,
    weight: f32,
    pub(super) blocking: f32,
    kneel: f32,
    facing: Option<f32>,
    lean: f32,
    stride: f32,
    wind: f32,
    dive: f32,
    travel: Vec3,
    turn: f32,
    step: f32,
    run: f32,
    spring: f32,
    brace_leg: f32,
    channel: f32,
    cape_lift: f32,
    cycle: Option<f32>,
    pub(super) draw: f32,
    pub(super) nocked: bool,
}

#[derive(Default)]
struct Beat {
    t: f32,
    walk: Vec2,
    face: Vec2,
    p: Vec2,
    cycle: f32,
    scale: f32,
    hop: f32,
    rising: f32,
    jump_turn: f32,
    drive: f32,
    land: f32,
    plunge: f32,
    skid: f32,
    stop_dir: Vec3,
    gaze: f32,
    wind_up: f32,
    slice: f32,
    bash: f32,
    press: f32,
    flinch: Vec3,
    roll: f32,
    leap: f32,
    airborne: f32,
    aim: f32,
    strike: f32,
    load: f32,
    cast: f32,
    guard: f32,
    swing: f32,
    overhead: f32,
    ranged: bool,
    bow: bool,
    throwing: bool,
    recover: f32,
    recoil: f32,
    stun: f32,
    shield: bool,
    combat: bool,
    release: f32,
    scholar: bool,
    potion: bool,
    bow_draw: f32,
}

impl Beat {
    fn weapon(&mut self, h: &Hero, weapon: Item) {
        let t = 1. - (h.swing / SWING_TIME).clamp(0., 1.);
        self.release = t;
        if h.swing > 0. && h.stroke != Stroke::Shoot {
            self.bow = false;
            self.ranged = false;
            self.throwing = false;
            self.cast = 0.;
            let at = SWING_TIME - h.swing - h.stroke.contact();
            let backhand = h.stroke == Stroke::Backhand;
            let sweep = matches!(h.stroke, Stroke::Cleave | Stroke::Whirl);
            // The wrist slows at contact before the shoulders carry it through.
            let lead = soft((at + 0.046) / 0.046);
            let follow = soft((at - 0.012) / 0.083);
            let retreat = 1. - soft((t - 0.51) / 0.49);
            self.slice = (lead + follow - 1.) * if backhand { -1. } else { 1. };
            self.overhead = if matches!(h.stroke, Stroke::Slam | Stroke::Lunge) {
                1.
            } else if matches!(weapon, Item::Greatsword | Item::Hammer | Item::Cinderheart) {
                0.26
            } else {
                0.
            };
            self.wind_up = soft(t * 8.) * (1. - lead) * self.overhead;
            self.strike = soft(t * 9.) * retreat;
            self.swing = self.slice * self.strike * if sweep { 1.37 } else { 1. };
            self.press = soft((at + 0.062) / 0.09) * retreat;
            self.bash = f32::from(h.stroke == Stroke::Bash) * self.press;
            if h.stroke == Stroke::Whirl {
                self.jump_turn = TAU * soft((t - 0.035) / 0.83);
            }
        } else if self.ranged {
            self.strike = soft(t * 8.) * (1. - soft((t - 0.42) / 0.58));
            self.aim = h.charge.max(self.strike);
        }
        if self.bow {
            let release = soft(h.swing / 0.24);
            let engage = if self.combat { 0.68 } else { 0. };
            self.aim = soft(h.charge * 3.2).max(engage).max(release) * (1. - self.guard);
            self.bow_draw = (h.charge * 1.32)
                .clamp(0., 1.)
                .max(engage * soft(1. - h.weapon_cd * 5.6))
                * (1. - self.guard);
        }
    }
}

impl Motion {
    pub fn animate(
        &mut self,
        rig: &Skeleton,
        actor: &Actor,
        g: &Game,
        time: f32,
        dt: f32,
    ) -> Vec<Transform> {
        let mut m = Beat {
            scale: 1.,
            ..default()
        };
        let ease = |n: f32| 1. - (-dt * n).exp();
        let mut root = Transform::IDENTITY;
        match actor {
            Actor::Keeper {
                h,
                kit,
                at,
                display,
                yaw,
                preview,
                ..
            } => {
                m.t = time;
                m.p = *at;
                m.scale = match kit.calling {
                    crate::gear::Calling::Veteran => 1.,
                    crate::gear::Calling::Apothecary => 0.936,
                    crate::gear::Calling::Scholar => 0.976,
                };
                m.face = vec2(yaw.sin(), yaw.cos());
                let weapon = preview
                    .filter(|i| i.slot() == Some(Slot::Weapon))
                    .unwrap_or(kit.weapon);
                m.shield =
                    kit.shield.is_some() || preview.is_some_and(|i| i.slot() == Some(Slot::Guard));
                m.ranged = weapon.attack().2 >= 5.;
                m.bow = weapon == Item::Moonspool;
                m.throwing = weapon == Item::Retort;
                m.scholar = kit.calling == crate::gear::Calling::Scholar;
                m.potion = kit.calling == crate::gear::Calling::Apothecary;
                root.translation = g.valley.at(*at);
                if !display {
                    let speed = h.velocity.length();
                    m.walk = h.walk
                        * if speed > 0. {
                            (speed / 6.4).min(1.)
                        } else {
                            1.
                        };
                    m.cycle = h.stride;
                    m.skid = soft((0.28 - h.brake) * 16.) * soft(h.brake * 4.7);
                    m.stop_dir = ground(h.brake_dir, 0.);
                    m.land = soft(h.touchdown / 0.24);
                    self.dive = self.dive.lerp(f32::from(h.diving), ease(32.));
                    m.plunge = soft(h.slam / 0.37);
                    let u = 1. - h.vault / VAULT_TIME;
                    m.hop = if h.vault > 0. {
                        soft(u * 5. + if h.second_jump { 1. } else { 0. }) * soft((1. - u) * 4.)
                    } else {
                        0.
                    };
                    if h.vault > 0. {
                        root.translation.y = h.foot_y(&g.valley);
                        m.rising = (1. - 2. * u) * m.hop;
                        m.plunge = self.dive * soft((u - 0.72) * 3.65);
                        m.drive = self.dive * (1. - m.plunge);
                        if h.second_jump {
                            m.jump_turn = TAU * soft((u - 0.02) / 0.87);
                        }
                    }
                    m.roll = (PI * h.dash / 0.205).sin().max(0.);
                    m.guard = f32::from(h.guard);
                    m.recover = f32::from(h.revive > 0. || h.work > 0.);
                    m.recoil = (h.recoil() * 5.6).min(1.);
                    m.load = h.charge;
                    m.cast = (PI * (h.casting / 0.36).min(1.)).sin().max(0.);
                    self.channel = self.channel.lerp(f32::from(h.beam > 0.), ease(27.));
                    let running = speed > 1. || h.brake > 0. || h.vault > 0.;
                    let aiming = h.guard
                        || h.charge > 0.
                        || h.beam > 0.
                        || h.casting > 0.
                        || h.diving
                        || h.swing > 0.
                        || h.combo_left > 1.;
                    if running && !aiming && h.dash == 0. {
                        let travel = h.velocity.try_normalize().unwrap_or(h.brake_dir);
                        if travel.length_squared() > 0.5 {
                            let delta = (yaw - travel.x.atan2(travel.y) + PI).rem_euclid(TAU) - PI;
                            let track = delta.clamp(-0.87, 0.87);
                            m.gaze = track * (1. - soft((delta.abs() - 2.3) * 1.3));
                            m.face = travel;
                        }
                    }
                    m.combat = g.phase == Phase::Siege || h.combo_left > 0.;
                    m.weapon(h, weapon);
                    if h.dash > 0. {
                        let rot = Quat::from_axis_angle(
                            Vec3::Y.cross(ground(h.dash_dir, 0.)).normalize_or(Vec3::X),
                            -TAU * h.dash / 0.205,
                        );
                        root.translation += Vec3::Y * (0.83 + m.roll * 0.17) - rot * Vec3::Y * 0.83;
                        root.rotation = rot;
                    }
                }
            }
            Actor::Mob(e) => {
                m.t = time + e.id as f32 * 0.319;
                m.p = e.p;
                m.scale = e.scale();
                root.translation = g.valley.at(e.p);
                m.face = e.face;
                m.walk = if e.moving { e.face } else { Vec2::ZERO };
                m.cycle = e.stride;
                m.recoil = e.recoil();
                m.flinch = ground(e.impulse.clamp_length_max(6.), 0.) * (0.17 * m.recoil);
                root.translation.y += e.elevation(&g.valley);
                m.airborne = e.lift() * 2.4;
                m.stun = e.stun.min(1.);
                let w = e
                    .windup
                    .map_or(0., |w| 1. - w.left / w.strike.windup())
                    .clamp(0., 1.);
                m.load = soft(w * 1.74) * (1. - soft((w - 0.78) * 4.55));
                m.strike = if e.swing > 0. {
                    soft(e.swing / 0.36)
                } else {
                    soft((w - 0.76) * 4.17)
                };
                m.swing = m.strike - m.load;
                m.bow = e.family == Family::Skeleton && !e.alt;
                if m.bow {
                    m.aim = soft(w * 3.1).max(m.strike);
                    m.bow_draw = soft((w - 0.13) * 1.6);
                    m.load = m.bow_draw;
                }
                m.ranged = m.bow || matches!(e.family, Family::Ghost | Family::Serpent);
                m.overhead = if e.family == Family::Troll { 1. } else { 0. };
                m.leap = e.leap;
                if e.family.flies() {
                    if rig.dragon()
                        && let Some(f) =
                            g.fx.iter()
                                .find(|f| matches!(f.effect,Effect::Breath(id) if id==e.id))
                    {
                        m.face = (f.end - f.p).normalize_or(e.face);
                        m.strike = m.strike.max(soft((0.53 - f.age) / 0.29));
                    }
                    m.airborne = 1.;
                    root.translation.y += 0.21 * (m.t * 4.).sin() - 0.34 * m.strike;
                }
                if e.climb > 0. {
                    let a = roof(&g.valley, e.p + e.face * 0.19);
                    let b = roof(&g.valley, e.p - e.face * 0.19);
                    self.lean = self.lean.lerp(-(a - b).atan2(0.38), ease(26.));
                } else {
                    self.lean *= 1. - ease(17.);
                }
                if e.leap > 0. {
                    self.lean = 0.8 - 1.6 * e.leap;
                }
                if !m.bow {
                    root.translation += ground(m.face, 0.) * (m.strike * 0.41 - 0.14 * m.load);
                }
            }
            Actor::Body(b) => {
                return rest(
                    rig,
                    Transform::from_translation(g.valley.at(b.p) + Vec3::Y * b.height)
                        .with_rotation(Quat::from_rotation_y(b.face.x.atan2(b.face.y)))
                        .with_scale(Vec3::splat(b.scale)),
                );
            }
        }
        let yaw = m.face.x.atan2(m.face.y);
        let prev = self.facing.unwrap_or(yaw);
        let turn = ((yaw - prev + PI).rem_euclid(TAU) - PI)
            * if m.strike > 0. || m.guard > 0. || m.cast > 0. || self.channel > 0.01 {
                ease(55.)
            } else if rig.family.is_none() {
                ease(if m.walk == Vec2::ZERO { 13. } else { 22. })
            } else {
                ease(29.)
            };
        let facing = (prev + turn + PI).rem_euclid(TAU) - PI;
        self.facing = Some(facing);
        root.rotate_local_y(facing + m.jump_turn);
        root.rotate_local_x(self.lean);
        m.flinch = root.rotation.inverse() * m.flinch;
        root.scale = Vec3::splat(m.scale);
        let moving = m.walk.length().min(1.) * (1. - m.hop) * (1. - m.roll);
        self.speed = self.speed.lerp(
            moving,
            ease(if m.skid > 0. || m.hop > 0. { 30. } else { 19. }),
        );
        self.spring = self.spring.lerp(m.land, ease(35.));
        m.stop_dir = Quat::from_rotation_y(-facing) * m.stop_dir;
        self.weight = self.weight.lerp(m.load, ease(27.));
        self.blocking = self.blocking.lerp(m.guard, ease(27.));
        self.kneel = self.kneel.lerp(m.recover, ease(14.));
        self.draw = m.bow_draw;
        self.nocked =
            m.bow && (m.bow_draw > 0.01 || (m.strike == 0. && m.release >= 0.99 && m.guard == 0.));
        self.turn = self
            .turn
            .lerp((turn / dt.max(0.01) * 0.065).clamp(-1., 1.), ease(10.));
        self.travel = self.travel.lerp(ground(m.walk, 0.), ease(21.));
        let relative = Quat::from_rotation_y(-facing) * self.travel;
        let heading =
            relative.x.atan2(relative.z.abs() + 0.18) * ((relative.z + 0.06) * 4.).clamp(-1., 1.);
        self.legs = self.legs.lerp(heading * 0.44 * moving, ease(14.));
        self.step = self.step.lerp(f32::from(m.combat), ease(7.));
        self.wind = self.wind.lerp((-turn * 3.8).clamp(-0.56, 0.56), ease(18.));
        let step = m.cycle - self.cycle.replace(m.cycle).unwrap_or(m.cycle);
        if moving > 0. && dt > 0. {
            let rate = if rig.family.is_none() { 1.91 } else { 2.31 };
            let metres = step / (rate * m.scale);
            let length = if let Some(hip) = rig.legs[LEFT] {
                rig.p(hip).y
            } else {
                1.
            };
            let run = if rig.family.is_none() {
                ((metres / dt - 4.2) / 8.6).clamp(0., 1.)
            } else {
                ((metres / dt / length - 3.1) / 5.).clamp(0., 1.)
            };
            self.run = self.run.lerp(run, ease(13.));
            let cadence = if rig.family.is_none() {
                2.14 - 0.83 * self.run
            } else {
                (2.63 - 0.92 * self.run) * if rig.crawler() { 1.27 } else { 1. }
            };
            self.stride = (self.stride + cadence * metres / length).rem_euclid(TAU);
        } else {
            self.run = self.run.lerp(0., ease(14.));
        }
        let pace = self.stride;
        if m.skid == 0. {
            self.brace_leg = pace.cos().signum();
        }
        let walk = self.speed;
        let load = self.weight;
        let guard = self.blocking;
        let t = m.t;
        let tired = if rig.family == Some(Family::Zombie) {
            0.14 * (pace + 0.7).sin()
        } else {
            0.
        };
        let swing = if m.ranged { 0. } else { m.swing };
        let heavy = m.overhead;
        let mut pose = Pose {
            rig,
            bones: rest(rig, Transform::IDENTITY),
        };
        let breath = (t * 2.47).sin();
        let side = pace.sin() * walk;
        let bend = self.torso(&mut pose, &m, relative, tired, breath);
        pose.fk(
            JAW,
            Quat::from_rotation_x(
                0.04 + 0.5 * load
                    + (if rig.dragon() { 0.48 } else { 0.18 }) * m.strike
                    + 0.03 * breath,
            ),
        );
        for (i, s) in SIDES.into_iter().enumerate() {
            if let Some(j) = rig.legs[i] {
                stance::foot(self, &mut pose, &m, i, j, relative, |goal| {
                    let height =
                        g.valley.floor(root.transform_point(goal).xz()) - root.translation.y;
                    height.clamp(-0.23, 0.26) / m.scale
                });
            }
            if let Some(j) = rig.arms[i] {
                if let Some(k) = rig.clavicles[i] {
                    self.shoulder(&mut pose, &m, i, k, relative);
                }
                if m.bow
                    && self.channel < 0.05
                    && m.plunge < 0.01
                    && m.drive < 0.01
                    && m.cast < 0.01
                {
                    self.archer_arm(&mut pose, &m, i, j);
                    continue;
                }
                if rig.family.is_none() {
                    self.human_arm(&mut pose, &m, i, j, relative);
                    continue;
                }
                let right = i == RIGHT;
                let thrust = if right { m.strike } else { guard };
                let mut angle = vec3(
                    0.43 * s * pace.cos() * walk - 0.048 * breath,
                    0.,
                    s * 0.042 * breath,
                );
                let mut forearm = -0.24 * walk + 0.13 * breath;
                let mut wrist = Vec3::ZERO;
                if right {
                    let raise = if m.ranged {
                        0.61 * load + 0.42 * m.strike
                    } else {
                        1.41 * load + 0.3 * thrust
                    };
                    let fling = if m.throwing {
                        1.12 * load - 0.6 * m.strike
                    } else {
                        0.
                    };
                    angle += vec3(
                        -raise - fling + 0.49 * heavy * m.strike - 0.92 * m.cast,
                        0.98 * swing * (1. - 0.64 * heavy) + 0.21 * m.aim,
                        -0.64 * load - 0.26 * m.cast,
                    );
                    forearm += -0.36 * load - 0.22 * m.cast + 0.25 * thrust;
                    wrist += vec3(
                        0.23 * load + 0.46 * thrust,
                        0.42 * swing + 0.22 * m.aim,
                        0.14 * thrust,
                    );
                } else {
                    angle += vec3(
                        -0.59 * guard - 0.73 * m.cast + 0.13 * m.strike,
                        -0.6 * guard - 0.25 * load,
                        0.22 * m.cast,
                    );
                    forearm += -0.4 * guard;
                }
                if rig.family == Some(Family::Skeleton) && !m.bow && right {
                    angle = vec3(-0.17 * load + 0.19 * m.strike, 0.16 * m.strike, 0.13 * load);
                    forearm = 0.44 * m.strike;
                }
                if rig.family == Some(Family::Scorpion) {
                    angle = vec3(
                        -0.31 * load + 0.31 * m.strike,
                        s * (0.37 * load - 0.34 * m.strike),
                        0.,
                    );
                    forearm = 0.11 * breath;
                }
                if rig.dragon() {
                    angle = vec3(0.61 + 0.12 * breath - 0.47 * m.strike, 0., s * 0.18);
                    forearm = 0.29 + 0.11 * breath;
                }
                angle += vec3(-0.32, -s * 0.25, 0.21 * s) * m.recoil;
                forearm -= 0.29 * m.recoil;
                pose.fk(j, spin(angle));
                pose.fk(j + 1, Quat::from_rotation_x(forearm));
                pose.fk(j + 2, spin(wrist));
                pose.fk(j + 3, Quat::IDENTITY);
            }
            if let Some(j) = rig.wings[i] {
                for k in 0..4 {
                    let phase = t * 5.67 - 0.86 * k as f32;
                    let spread = if k == 0 { 0.45 } else { 0.25 };
                    let flap = (phase.sin() * spread + 0.11 + load * 0.21) * s;
                    pose.fk(
                        j + k,
                        spin(vec3(phase.cos() * 0.14, s * 0.16 * phase.cos(), flap)),
                    );
                }
            }
        }
        for (k, &j) in rig.crawlers.iter().enumerate() {
            let phase = pace + k as f32 * PI + if k >= 4 { PI } else { 0. };
            let goal = rig.p(j + 2)
                + vec3(0., (-phase.sin()).max(0.) * 0.33, phase.cos() * 0.36) * walk
                + vec3(0., 0.29, 0.41) * (m.leap * PI).sin();
            let pole = rig.p(j + 1) - rig.p(j).lerp(rig.p(j + 2), 0.5);
            pose.bend(j, goal, pole, Quat::IDENTITY);
        }
        if let Some(j) = rig.cape {
            let lift = 0.47 * walk + 0.28 * self.run + 0.79 * m.hop - 0.24 * m.rising
                + 0.63 * m.drive
                + 0.21 * m.skid
                + 0.29 * m.strike;
            self.cape_lift = self
                .cape_lift
                .lerp(lift, ease(if lift > self.cape_lift { 13. } else { 6.5 }));
            for k in 0..5 {
                let phase = 5. * t - k as f32 * 0.94 + (2. * pace).sin() * walk * 0.68;
                let gust = if k == 0 {
                    self.cape_lift - 0.64 * bend
                } else {
                    0.
                };
                pose.fk(
                    j + k,
                    spin(vec3(
                        gust + phase.sin() * (0.042 + 0.077 * walk),
                        0.37 * self.wind + 0.045 * phase.cos(),
                        0.04 * side,
                    )),
                );
            }
        }
        if let Some(j) = rig.tail {
            for k in 0..7 {
                let phase = t * 4.5 - k as f32 * 0.74;
                let flick = match rig.family {
                    Some(Family::Scorpion) => 0.19 * m.strike - 0.12 * load,
                    Some(Family::Serpent) => 0.,
                    _ => 0.068 * phase.cos(),
                };
                let amplitude = if rig.family == Some(Family::Serpent) {
                    0.078
                } else {
                    0.16
                };
                pose.fk(j + k, spin(vec3(flick, amplitude * phase.sin(), 0.)));
            }
        }
        for b in &mut pose.bones {
            *b = root.mul_transform(*b);
        }
        pose.bones
    }
}

#[cfg(test)]
#[test]
fn crawler_feet_cross_the_stride_boundary_without_a_jump() {
    use crate::{
        gear::{Calling, Patron},
        siege::Arrival,
    };
    let g = Game::new(1813, Calling::Veteran, Patron::Hearth);
    for family in [Family::Spider, Family::Scorpion] {
        let rig = super::test_rig(family.model(false));
        let mut e = Enemy::spawn(
            10,
            &g.valley,
            1,
            Arrival {
                family,
                alt: false,
                boss: false,
                road: 0,
                at: 0.,
            },
        );
        e.moving = true;
        let mut motion = Motion {
            speed: 1.,
            stride: TAU - 0.001,
            ..default()
        };
        let before = motion.animate(&rig, &Actor::Mob(&e), &g, 0., 0.001);
        e.stride += 0.005;
        let after = motion.animate(&rig, &Actor::Mob(&e), &g, 0.001, 0.001);
        assert!(motion.stride < 0.1 && !rig.crawlers.is_empty());
        for &j in &rig.crawlers {
            let d = before[j + 2].translation.distance(after[j + 2].translation);
            assert!(d < 0.02, "{family:?} leg {j}: discontinuity of {d}m");
        }
    }
}

#[cfg(test)]
#[test]
fn walking_has_independent_shoulders_hip_twist_and_flexion() {
    use crate::gear::{Calling, Patron};
    let mut g = Game::new(1813, Calling::Veteran, Patron::Hearth);
    let rig = super::test_rig("keeper");
    let mut motion = Motion::default();
    let mut motion_limits = [0_f32; 3];
    let mut standing = Vec::new();
    for tick in 0..=80 {
        if tick > 0 {
            g.hero.walk = Vec2::Y;
            g.hero.stride += 1.91 * 9. / 60.;
        }
        let actor = Actor::Keeper {
            h: &g.hero,
            kit: &g.kit,
            at: g.hero.p,
            yaw: 0.,
            guest: false,
            display: false,
            preview: None,
        };
        let pose = motion.animate(&rig, &actor, &g, tick as f32 / 60., 1. / 60.);
        let relative = |a: usize, b: usize| pose[a].rotation.inverse() * pose[b].rotation;
        let joints = [
            relative(CHEST, rig.clavicles[RIGHT].unwrap()),
            relative(PELVIS, CHEST),
            relative(SPINE, CHEST),
        ];
        if tick == 0 {
            standing = joints.to_vec();
        }
        for (i, q) in joints.into_iter().enumerate() {
            motion_limits[i] = motion_limits[i].max(q.angle_between(standing[i]));
        }
        for (i, b) in rig.joints.iter().enumerate() {
            let distance = pose[i].translation.distance(pose[b.parent].translation);
            assert!((distance - b.bind.distance(rig.p(b.parent))).abs() < 0.001);
        }
    }
    assert!(
        motion_limits[0] > 0.11 && motion_limits[1] > 0.25 && motion_limits[2] > 0.11,
        "{motion_limits:?}"
    );
}

#[cfg(test)]
#[test]
fn two_bone_reach_preserves_lengths_and_pole() {
    for p in [Vec3::ZERO, -Vec3::Y * 3., vec3(0., -0.61, 0.12), Vec3::Z] {
        let (b, c) = hinge(Vec3::ZERO, -Vec3::Y * 0.35, -Vec3::Y * 0.71, p, Vec3::Z);
        assert!((b.length() - 0.35).abs() < 0.0001);
        assert!((b.distance(c) - 0.36).abs() < 0.0001);
        assert!(b.is_finite() && c.is_finite());
    }
}
