//! Living character pose. Local X points left, Y up and Z along the aim.
//!
//! `plan` decides where hips, chest, hands and feet go, `solve` bends the limbs to reach them.
//! Whenever an action starts, stops or is cut short, `settle` keeps the difference to the last
//! plan and lets it fade, so nothing jumps and limbs keep their length.
use crate::{
    character::{
        crafting, picking,
        strokes::{Act, act, ease},
    },
    sim::{
        Actor, DASH_TICKS, ROLL_TICKS, cadence,
        items::{CAPE, CHEST, ITEMS, Kind, MAIN, OFF},
        play::{Action, CHOP_CONTACT, CHOP_PERIOD, Deed, Fighter, PICKUP_TICKS, VEER},
        teleport::Travel,
    },
};
use glam::{Quat, Vec2, Vec3, vec3};
use std::f32::consts::{PI, TAU};

// Keep a little flex at full reach. The pole points towards the elbow or knee.
pub(crate) fn limb(root: Vec3, end: Vec3, pole: Vec3, a: f32, b: f32) -> [Vec3; 3] {
    let delta = end - root;
    let axis = delta.normalize_or(Vec3::NEG_Y);
    let span = delta.length().clamp((a - b).abs() + 0.015, a + b - 0.004);
    let along = (span * span + a * a - b * b) / (2. * span);
    let bend = (pole - axis * axis.dot(pole))
        .try_normalize()
        .unwrap_or_else(|| axis.any_orthonormal_vector());
    let mid = root + axis * along + bend * (a * a - along * along).max(0.).sqrt();
    [root, mid, root + axis * span]
}

pub(crate) struct Chop {
    pub lead: usize,
    pub tool: Action,
    pub weight: f32,
    age: f32,
    load: f32,
    drive: f32,
    follow: f32,
    sign: f32,
}
impl Chop {
    pub fn current(f: &Fighter) -> Option<Self> {
        if f.doll.is_some() || f.roll != 0 || f.depth > 1.04 || f.frozen > 0. {
            return None;
        }
        let h = f.gesture;
        let tool = h.action.filter(|a| a.tool())?;
        let lead = tool.lead();
        if h.release != 0 && h.age < CHOP_CONTACT || h.age + h.release >= CHOP_PERIOD {
            return None;
        }
        let age = (h.age + h.release) as f32;
        let t = age - CHOP_CONTACT as f32;
        Some(Self {
            lead,
            tool,
            age,
            sign: if lead == 0 { 1. } else { -1. },
            weight: ease(0., 5., age) * (1. - ease(9., 19., t)),
            load: ease(2., 10., age),
            drive: ease(-8., 1., t),
            follow: ease(0., 6., t) * (1. - ease(6., 15., t)),
        })
    }
    fn grip(&self, slot: usize, reach: f32) -> Vec3 {
        let drive = self.drive;
        let over = self.tool == Action::Pick;
        let near = (1.32 - reach).clamp(0., 0.66);
        let high = vec3(0.21 * self.sign, 0.145, 0.24);
        let ready = vec3(0.08 * self.sign, -0.245, 0.30);
        let low = vec3(
            -0.076 * self.sign,
            if over { -0.067 } else { -0.20 } - 0.12 * self.follow,
            0.34 - near * 0.24,
        );
        let center = ready.lerp(high, self.load).lerp(low, drive)
            + vec3(0.03 * self.sign, 0.11, 0.14) * 4. * drive * (1. - drive);
        let pitch =
            0.76 + 1.31 * self.load - (if over { 1.98 } else { 2.13 }) * drive - 0.19 * self.follow;
        let yaw = self.sign * (0.56 * (1. - drive) + 0.072 - 0.20 * self.follow);
        let dir = vec3(
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            yaw.cos() * pitch.cos(),
        );
        let span = 0.16 - 0.067 * drive;
        center + dir * (if slot == self.lead { span } else { -span })
    }
}

pub(super) const HIPS: usize = 0;
pub(super) const UP: usize = 1;
/// Turn of chest and hips, and pitch of the head.
pub(super) const TURN: usize = 2;
pub(super) const WRIST: usize = 3;
pub(super) const POLE: usize = 5;
pub(super) const FOOT: usize = 7;
/// Hips, torso direction, turns, then left and right wrist from the shoulder, elbow poles and feet.
pub(crate) type Plan = [Vec3; 9];

/// What is left of the pose before a change.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Slip {
    from: Plan,
    age: u32,
    len: u32,
}
/// Anything that changes the pose at once. Compared before and after each tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Moment {
    action: Option<Action>,
    off: bool,
    step: u8,
    age: u32,
    bursting: bool,
    picking: bool,
    walking: bool,
    pub dir: Vec2,
    pace: Vec2,
}
impl Moment {
    pub fn of(a: &Actor, f: &Fighter) -> Self {
        let h = f.gesture;
        Self {
            action: h.action,
            off: h.off,
            step: h.step,
            age: h.age,
            bursting: f.bursting(),
            picking: f.picks().is_some() || f.crafts().is_some() || f.travel.is_some(),
            walking: walking(a, f),
            dir: a.dir,
            pace: a.locomotion,
        }
    }
}
fn walking(a: &Actor, f: &Fighter) -> bool {
    a.speed > 0.12 && f.depth < 1.42
}
/// A turn to the right-hand side of `Quat`: positive brings the left side forward.
fn turned(v: Vec3, angle: f32) -> Vec3 {
    Quat::from_rotation_y(-angle) * v
}
fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}
/// Direction in the frame of the aim.
fn local(dir: Vec2, d: Vec2) -> Vec3 {
    let forward = dir.normalize_or(Vec2::Y);
    vec3(-d.dot(forward.perp()), 0., d.dot(forward))
}
const PIVOT: u32 = 13;
/// Least height of the feet in a dash.
const HOP: f32 = 0.05;
/// Change of pace in one tick that leans the body fully.
const SURGE: f32 = 1.2;

impl Fighter {
    /// The pose this tick, before it is bent into limbs. None while something else holds the body.
    pub(crate) fn outline(&self, a: &Actor, tick: u32) -> Option<Plan> {
        (self.doll.is_none() && self.frozen == 0. && self.clips().is_none())
            .then(|| settled(a, self, tick))
    }
    /// Turn the feet after the aim, and carry the old pose into a new action.
    pub(crate) fn settle(&mut self, was: Moment, old: Option<Plan>, a: &Actor, tick: u32) {
        let now = Moment::of(a, self);
        let d = local(now.dir, was.dir);
        let turn = -(-d.x).atan2(d.z);
        self.follow(a, turn);
        let spin = if self.veer && !self.bursting() {
            (turn.abs() / VEER).min(1.)
        } else {
            0.
        };
        self.spin += (spin - self.spin) * if spin > self.spin { 0.7 } else { 0.3 };
        // A lean into the start, against the stop. Rolls and dashes have their own.
        let gain = if self.bursting() || was.bursting {
            Vec2::ZERO
        } else {
            ((now.pace - was.pace) / SURGE).clamp_length_max(1.)
        };
        self.surge += (gain - self.surge) * if gain == Vec2::ZERO { 0.14 } else { 0.3 };
        if let Some(s) = &mut self.slip {
            s.age += 1;
            // Feet stay where they are in the world while the body turns over them.
            for foot in &mut s.from[FOOT..] {
                *foot = turned(*foot, turn);
            }
            if s.age >= s.len.max(10) {
                self.slip = None;
            }
        }
        let Some(mut old) = old.filter(|_| {
            self.doll.is_none()
                && self.frozen == 0.
                && self.blink_cd != crate::sim::rules::BLINK_TICKS
        }) else {
            self.slip = None;
            return;
        };
        let begun = now.action.is_some()
            && (now.action != was.action
                || now.off != was.off
                || now.step != was.step
                || now.age < was.age);
        let ended = now.action.is_none() && was.action.is_some();
        // The stride changes sides when the way turns round.
        let back = now.pace.dot(was.pace) < 0.5 * now.pace.length() * was.pace.length();
        let reversed = back && now.walking && was.walking;
        let bent = now.picking != was.picking;
        if !(begun || ended || reversed || bent || now.walking != was.walking) {
            return;
        }
        self.slip = None;
        let new = plan(a, self, tick);
        for foot in &mut old[FOOT..] {
            *foot = turned(*foot, turn);
        }
        let len = match now.action {
            // The offset is gone by the tick that counts.
            Some(action) if begun => action.delay().saturating_sub(1).clamp(2, 7),
            // Down on a knee or up again.
            _ if bent => 16,
            _ => 9,
        };
        self.slip = Some(Slip {
            from: std::array::from_fn(|i| old[i] - new[i]),
            // Three ticks to the hit: a knife is on its way back at once.
            age: u32::from(begun && now.action == Some(Action::Knife)),
            len,
        });
    }
    /// Planted feet keep their direction until the body has turned too far over them.
    /// Then they step round one after the other. Walking feet turn towards the way they go.
    fn follow(&mut self, a: &Actor, turn: f32) {
        for yaw in &mut self.feet {
            *yaw = wrap(*yaw + turn);
        }
        if walking(a, self) {
            self.pivot = 0;
            let d = local(a.dir, a.locomotion);
            let way = (-d.x).atan2(d.z);
            // Past the side the feet point backwards instead. The gap keeps them from flickering.
            let limit = if way * self.feet[0] > 0. { 1.95 } else { 1.3 };
            let goal = if way.abs() <= limit {
                way * 0.62
            } else {
                (way - PI * way.signum()) * 0.62
            };
            for yaw in &mut self.feet {
                *yaw += (goal - *yaw) * 0.24;
            }
        } else {
            let far = self.feet[0].abs().max(self.feet[1].abs());
            if self.pivot == 0 && far > 0.55 {
                self.pivot = 1;
            } else if self.pivot > 0 {
                self.pivot += 1;
                let first = usize::from(self.feet[0] + self.feet[1] > 0.);
                for (yaw, from) in [(first, 1), (1 - first, 6)] {
                    if (from..from + 7).contains(&self.pivot) {
                        self.feet[yaw] *= 1. - 1. / (from + 7 - self.pivot) as f32;
                    }
                }
                if self.pivot >= PIVOT {
                    self.pivot = 0;
                }
            }
        }
        // Too fast a spin drags the feet along.
        for yaw in &mut self.feet {
            *yaw = yaw.clamp(-1.25, 1.25);
        }
    }
    /// How far the body has got up again after a fall or a thaw, 1 when it stands.
    pub(crate) fn risen(&self) -> f32 {
        if self.start_pose.is_none() {
            return 1.;
        }
        1. - (self.recovery as f32 / self.rising.max(1) as f32).min(1.)
    }
    /// Directions of the aim and of each foot in the world, left first.
    #[cfg(feature = "native")]
    pub(crate) fn facing(&self, a: &Actor) -> (Vec3, [Vec3; 2]) {
        let forward = a.dir.normalize_or(Vec2::Y);
        let left = -forward.perp();
        let world = |v: Vec3| {
            let p = left * v.x + forward * v.z;
            vec3(p.x, 0., p.y)
        };
        (
            world(Vec3::Z),
            self.feet.map(|yaw| world(turned(Vec3::Z, yaw))),
        )
    }
}

/// One foot of a stride in the direction of travel: along, height above the ankle's rest.
/// While it is down it moves back exactly as fast as the body goes forward.
fn tread(phase: f32, speed: f32, ahead: f32) -> (f32, f32) {
    let run = ease(1., 1.66, speed);
    let travel = 4.3 * speed * TAU / cadence(speed);
    let down = (0.76 / travel).min(0.58);
    let span = travel * down;
    let (front, back) = (span * ahead, span * (ahead - 1.));
    let heel = 0.045 + 0.055 * run;
    if phase < down {
        let u = phase / down;
        return (front - span * u, heel * ease(0.62, 1., u));
    }
    let u = (phase - down) / (1. - down);
    let m = -span * 0.55;
    let (u2, u3) = (u * u, u * u * u);
    let along = back * (2. * u3 - 3. * u2 + 1.)
        + m * (u3 - 2. * u2 + u)
        + front * (3. * u2 - 2. * u3)
        + m * (u3 - u2);
    // The heel folds up early, then the knee swings through.
    let kick = (PI * u.powf(0.72)).sin();
    let small = ease(0.1, 0.8, speed);
    (
        along,
        heel * (1. - ease(0., 0.5, u)) + kick * (0.055 + 0.075 * small + 0.17 * run),
    )
}

fn busy_hands(f: &Fighter) -> f32 {
    f32::from(f.gesture.action.is_some())
}
/// Share of the low dash pose, 0 to 1.
fn dashing(f: &Fighter) -> f32 {
    let u = f.dash as f32 / DASH_TICKS as f32;
    ease(-0.2, 0.2, u) * (1. - ease(0.62, 1., u)) * f32::from(f.dash > 0)
}
/// How far a roll or a dash has the whole body, 0 to 1.
pub(crate) fn tumbling(f: &Fighter) -> f32 {
    let roll = f.roll.saturating_sub(1) as f32 / (ROLL_TICKS - 1) as f32;
    let tuck = ease(0., 0.27, roll) * (1. - ease(0.73, 1., roll));
    tuck.max(dashing(f))
}
/// Room between a carried item and the cloth around the legs.
fn carry(f: &Fighter, slot: usize) -> Vec3 {
    let worn = |slot: usize| f.gear.worn[slot].map(|i| ITEMS[usize::from(i)]);
    let Some(item) = f.held(if slot == 0 { OFF } else { MAIN }) else {
        return Vec3::ZERO;
    };
    // Coats, robes and the plain tunic stand out over the thighs. Plates do not.
    let wide = worn(CHEST).is_none_or(|i| matches!(i.id, "K06" | "K07" | "K08" | "K10"));
    let room = if wide { 0.075 } else { 0.035 };
    match item.kind {
        Kind::Axe | Kind::Pick => vec3(room, 0.02, 0.09),
        Kind::Wand | Kind::Knife => vec3(room, 0.02, 0.05),
        kind if kind.small_tool() => vec3(room, 0.02, 0.05),
        Kind::Staff | Kind::Maul | Kind::Sword => vec3(room, 0., 0.03),
        _ => Vec3::ZERO,
    }
}

/// How far a bottle is at the lips, 0 to 1.
pub(crate) fn sip(f: &Fighter) -> f32 {
    let drank = f
        .notice
        .filter(|n| matches!(n.deed, Deed::Drank | Deed::Ate) && n.age < 42);
    drank.map_or(0., |n| {
        let t = n.age as f32;
        ease(0., 10., t) * (1. - ease(27., 41., t))
    })
}

/// Pace of breath, and how heavily each human moves.
const NATURE: [[f32; 2]; 6] = [
    [1.06, 0.92],
    [0.9, 1.14],
    [1., 1.],
    [0.8, 1.24],
    [1.2, 0.8],
    [0.94, 1.1],
];

pub(crate) fn shoulder(p: &Plan, slot: usize) -> Vec3 {
    let up = p[UP].normalize();
    let side = turned(Vec3::X, p[TURN].x);
    let side = (side - up * side.dot(up)).normalize();
    waist(p) + up * 0.22 + side * if slot == 0 { 0.175 } else { -0.175 }
}
/// The spine bends: the lower half leans less than the chest.
fn waist(p: &Plan) -> Vec3 {
    let up = p[UP].normalize();
    p[HIPS] + (up * 0.65 + Vec3::Y * 0.35 * up.y.max(0.)).normalize() * 0.28
}

/// Where everything goes, with nothing left over from before.
pub(crate) fn plan(actor: &Actor, body: &Fighter, tick: u32) -> Plan {
    let forward = actor.dir.normalize_or(Vec2::Y);
    let left = -forward.perp();
    let [breathing, heft] = NATURE[body.human % 6];
    let time = tick as f32 / 60. + body.human as f32 * 1.87;
    let swim = ease(1.04, 1.42, body.depth);
    let crawl = ease(0., 0.46, actor.speed);
    let (pull, reach) = (time * 5.2).sin_cos();
    let walk = walking(actor, body);
    let gait = if walk { 1. - swim } else { 0. };
    let pace = actor.speed.clamp(0., 1.) * gait;
    let run = ease(1., 1.66, actor.speed) * gait;
    let still = 1. - ease(0., 0.4, pace);
    let breath = (time * 2.5 * breathing).sin();
    let sway = (time * 0.83 * breathing).sin() * heft * still * (1. - swim);
    let movement = actor.locomotion.normalize_or_zero();
    let travel = vec3(movement.dot(left), 0., movement.dot(forward));
    let surge = local(forward, body.surge) * (1. - swim) * (1. - 0.6 * busy_hands(body));
    let step = actor.stride.sin();
    let caped = body.gear.worn[CAPE].is_some();

    let mut act = act(body, time);
    if let Some(c) = Chop::current(body) {
        chopping(&mut act, &c);
    }
    let busy = act.weight[0].max(act.weight[1]);
    let stoop = ease(0., 8., body.reaching as f32)
        * (1. - ease(12., PICKUP_TICKS as f32, body.reaching as f32));
    let sip = sip(body) * (1. - busy) * (1. - swim);
    let hit = (actor.flinch * 20.94).sin().max(0.);
    let shock = (time * 47.).sin() * ease(0., 0.2, actor.shock);

    // Lowest over the planted foot, highest in the air.
    let bob = -(2. * (actor.stride - 0.95)).cos();
    let mut hips = vec3(
        sway * 0.022 - pace * (actor.stride - 0.5).sin() * 0.02 * (1. - run * 0.6),
        0.853 + breath * 0.005 - pace * 0.055 - run * 0.03
            + bob * pace * (0.012 + 0.016 * run) * heft,
        0.,
    ) + act.hips * vec3(1. - gait, 1. - 0.5 * gait, 1. - 0.6 * gait);
    hips += vec3(0., -0.3, -0.07) * stoop + vec3(0., -0.055, -0.085) * hit;
    let feet = (body.feet[0] + body.feet[1]) * 0.5;
    let chest = act.turn[0] - step * pace * (0.15 + 0.12 * run) * travel.z
        + swim * crawl * pull * 0.34
        + hit * 0.34
        - sway * 0.03
        - stoop * 0.35
        + shock * 0.05;
    let pelvis = feet * (1. - 0.25 * still)
        + act.turn[1] * (1. - 0.5 * gait)
        + step * pace * (0.09 + 0.05 * run) * travel.z;
    let lean = travel * (0.07 * pace + 0.21 * run)
        + vec3(
            act.lean[1] - sway * 0.02 + pace * (actor.stride - 0.5).sin() * 0.025,
            1.,
            0.035 + 0.012 * breath + act.lean[0] - hit * 0.36 + stoop * 1.05 - sip * 0.1,
        )
        + surge * 0.3;
    hips.y -= 0.05 * surge.length();
    let roll = if body.roll == 0 {
        0.
    } else {
        (body.roll - 1) as f32 / (ROLL_TICKS - 1) as f32
    };
    let tuck = ease(0., 0.27, roll) * (1. - ease(0.73, 1., roll));
    let up = lean
        .normalize()
        .lerp(vec3(0., 0.91 - crawl * 0.44, 0.41 + crawl * 0.47), swim)
        .lerp(vec3(0., 0.55, 0.84), tuck)
        .normalize();
    let hips = hips.lerp(
        vec3(0., body.depth - 0.398 + crawl * 0.26 + breath * 0.03, 0.),
        swim,
    );
    let mut p: Plan = [Vec3::ZERO; 9];
    p[HIPS] = hips;
    p[UP] = up;
    p[TURN] = vec3(
        chest,
        pelvis,
        sip * -0.55 + stoop * 0.35 + hit * 0.25 + run * -0.05,
    );

    for slot in 0..2 {
        let s = if slot == 0 { 1. } else { -1. };
        let yaw = body.feet[slot];
        let thigh = hips + turned(vec3(s * 0.08, 0., 0.), pelvis);
        let brace = (-act.hips.y * 0.5).clamp(0., 0.07) * (1. - gait);
        let mut foot = turned(vec3(s * (0.13 + brace), 0., s * 0.05 * (1. - gait)), yaw)
            + vec3(0., 0.1, act.step[slot] * (1. - gait));
        let last = usize::from(body.feet[0] + body.feet[1] > 0.) != slot;
        let from = if last { 6. } else { 1. };
        let turn = ((body.pivot as f32 - from) / 7.).clamp(0., 1.);
        let lift = act.lift[slot] + 0.05 * (turn * PI).sin() * f32::from(body.pivot > 0);
        // The heel of a foot that trails behind comes up.
        let trail = (hips.z - foot.z - 0.06).max(0.);
        foot.y += (lift + (trail * 0.85).min(0.11)) * (1. - gait);
        if walk {
            let phase = (actor.stride / TAU - 0.25 + slot as f32 * 0.5).rem_euclid(1.);
            let (along, height) = tread(phase, actor.speed, 0.5 - 0.1 * travel.z);
            // Feet keep near the line of travel instead of beside it.
            let beside = turned(vec3(s * (0.1 - 0.03 * run), 0., 0.), yaw);
            let beside = beside - travel * (beside.dot(travel) * 0.5);
            foot = beside + vec3(0., 0.1 + height, 0.) + travel * along;
        }
        let kick = s * (time * 8.6).sin();
        let paddle = thigh
            + vec3(
                0.13 * s,
                -0.59 + crawl * 0.31 + kick * 0.13,
                -0.26 - 0.41 * crawl,
            );
        p[FOOT + slot] = foot
            .lerp(paddle, swim)
            .lerp(thigh + vec3(s * 0.09, -0.24, 0.02 + s * 0.085), tuck);

        let pump = -s * (actor.stride - 0.18).sin() * pace * travel.z;
        // Arms stay inside a cape.
        let free = if caped { 0.62 } else { 1. };
        let idle = vec3(
            0.1 + 0.012 * breath + 0.012 * (time * 1.3 + s).sin()
                - 0.05 * step * pace * travel.x
                - 0.075 * run * pump.max(0.),
            -0.495 + 0.05 * pace + run * (0.17 + 0.17 * pump * free),
            0.075 + 0.05 * run + pump * (0.27 + 0.11 * run) * free + 0.02 * sway * s,
        );
        let idle = idle + carry(body, slot) * (1. - swim);
        let scull = vec3(0.29 + 0.13 * pull, -0.22, 0.16 + 0.13 * reach);
        let stroke = scull.lerp(
            vec3(
                0.19 + 0.13 * pull * s,
                -0.055 - s * pull * 0.32,
                0.075 + reach * s * 0.45,
            ),
            crawl,
        );
        let mut hand = act.hand[slot];
        if caped && act.tip.is_none() {
            // Out through the front of the cape, not through its side.
            hand.x = hand.x.min(0.02 + hand.x * 0.25);
            if let Some(Action::Cast(spell)) = body.gesture.action {
                let up = ease(-0.3, 0.1, hand.y);
                if spell.braced() {
                    hand.x = hand.x.min(-0.09);
                } else {
                    hand.x -= 0.06 * up;
                }
                // Soft ceiling: a raised arm would lift through the cloth.
                hand.y = hand.y.min(0.05 + (hand.y - 0.05) * 0.3);
                hand.z = hand.z.max(0.4 * up);
            }
        }
        if !act.fixed && body.aim != Vec2::ZERO {
            let yaw = body.aim.dot(left).atan2(body.aim.dot(forward));
            hand = Quat::from_rotation_y(yaw.clamp(-1.55, 1.55) * s) * hand;
        }
        let weight = act.weight[slot];
        let mut wrist = idle
            .lerp(stroke, swim)
            .lerp(hand, weight)
            .lerp(vec3(-0.07, -0.35 + s * 0.045, 0.15 + s * 0.045), tuck);
        wrist.x *= s;
        let loose =
            vec3(0.68, -0.72, -1.).lerp(vec3(0.3, -0.9, -0.8), if caped { 1. } else { 0.4 * pace });
        let mut pole = loose.lerp(act.pole[slot], weight);
        pole.x *= s;
        p[WRIST + slot] = wrist;
        p[POLE + slot] = pole;
    }
    if stoop > 0. {
        // Down to the grass with the main hand, the other one on the knee.
        for (slot, at) in [(1, vec3(-0.1, 0.17, 0.42)), (0, vec3(0.17, 0.5, 0.2))] {
            let to = at - shoulder(&p, slot);
            p[WRIST + slot] = p[WRIST + slot].lerp(to, stoop);
        }
        p[FOOT + 1].z -= 0.16 * stoop * still;
        p[FOOT].z += 0.1 * stoop * still;
        p[FOOT + 1].y += 0.05 * stoop * still;
    }
    if sip > 0. {
        let to = vec3(0.1, shoulder(&p, 0).y + 0.165, 0.215) - shoulder(&p, 0);
        p[WRIST] = p[WRIST].lerp(to, sip);
        p[POLE] = p[POLE].lerp(vec3(0.7, -0.8, 0.1), sip);
    }
    if let Some(c) = Chop::current(body) {
        for slot in 0..2 {
            let s = if slot == 0 { 1. } else { -1. };
            let root = shoulder(&p, slot);
            let palm = waist(&p) + p[UP] * 0.22 + c.grip(slot, body.chop_reach);
            let [_, mid, grip] = limb(root, palm, vec3(0.93 * s, -0.8, -0.46), 0.286, 0.35);
            let to = mid.lerp(grip, 0.245 / 0.35) - root;
            p[WRIST + slot] = p[WRIST + slot].lerp(to, c.weight);
            p[POLE + slot] = p[POLE + slot].lerp((mid - root) * 3., c.weight);
        }
    }
    if let Some(t) = body.picks() {
        picking::bend(&mut p, t);
    }
    if let Some(m) = body.crafts() {
        crafting::bend(&mut p, m, actor.at);
    }
    if let Some(t) = &body.travel {
        offer(&mut p, t, breath);
    }
    let dash = dashing(body) * (1. - swim);
    if dash > 0. {
        lunge(&mut p, local(forward, body.roll_dir), dash);
    }
    p
}
/// Both hands hold a tablet before the chest, and lift it while its light grows.
fn offer(p: &mut Plan, t: &Travel, breath: f32) {
    let up = ease(0.1, 1., t.done());
    p[UP] = vec3(0., 1., 0.09 - 0.12 * up);
    p[TURN] = vec3(0., 0., 0.42 - 0.34 * up);
    for slot in 0..2 {
        let s = if slot == 0 { 1. } else { -1. };
        let root = shoulder(p, slot);
        let high = root.y - 0.27 + 0.2 * up + 0.006 * breath;
        p[WRIST + slot] = vec3(0.15 * s, high, root.z + 0.31 + 0.03 * up) - root;
        p[POLE + slot] = vec3(0.8 * s, -0.8, -0.3);
    }
}
/// One long low stride along `way`, arms swept back.
fn lunge(p: &mut Plan, way: Vec3, t: f32) {
    p[HIPS] = p[HIPS].lerp(vec3(0., 0.66, 0.) + way * 0.06, t);
    p[UP] = p[UP]
        .normalize()
        .lerp((way * 0.85 + Vec3::Y).normalize(), t);
    p[TURN].z -= 0.3 * t * way.z;
    let front = usize::from(way.x < -0.3);
    for slot in 0..2 {
        let s = if slot == 0 { 1. } else { -1. };
        let beside = vec3(s * 0.09, 0., 0.);
        let beside = beside - way * (beside.dot(way) * 0.6);
        let foot = if slot == front {
            way * 0.47 + Vec3::Y * 0.17
        } else {
            way * -0.52 + Vec3::Y * 0.27
        };
        p[FOOT + slot] = p[FOOT + slot].lerp(beside + foot, t);
        let hand = vec3(s * 0.2, -0.36, 0.06) - way * 0.26;
        p[WRIST + slot] = p[WRIST + slot].lerp(hand, t);
        p[POLE + slot] = p[POLE + slot].lerp(vec3(s * 0.6, 0.2, 0.) - way, t);
    }
}
/// Body and feet behind an axe or a pick.
fn chopping(act: &mut Act, c: &Chop) {
    let t = c.weight;
    let load = c.load * (1. - c.drive);
    act.turn = [
        t * c.sign * (0.62 * c.load - 0.95 * c.drive - 0.16 * c.follow),
        t * c.sign * (0.3 * c.load - 0.5 * c.drive),
    ];
    act.lean = [t * (-0.1 * load + 0.24 * c.drive + 0.1 * c.follow), 0.];
    act.hips = vec3(
        -c.sign * 0.03 * load,
        -0.03 - 0.11 * c.drive - 0.035 * c.follow,
        -0.06 * load + 0.09 * c.drive,
    ) * t;
    // The front foot steps into the wood and stays there until the tool comes back.
    let on = ease(3., 10., c.age);
    let off = ease(28., 35., c.age);
    let front = usize::from(c.lead == 0);
    act.step[front] = 0.18 * on * (1. - off);
    act.lift[front] = 0.2 * (on * (1. - on) + off * (1. - off));
}

/// What is left of the pose before a change.
fn carry_over(p: &mut Plan, slip: Slip, f: &Fighter) {
    let age = slip.age as f32;
    let k = 1. - ease(0., slip.len as f32, age);
    for (q, from) in p.iter_mut().zip(slip.from).take(FOOT) {
        *q += from * k;
    }
    for slot in 0..2 {
        // One foot, then the other, each off the ground while it moves.
        let from = slip.from[FOOT + slot];
        let hurried = f
            .gesture
            .action
            .is_some_and(|a| !a.channel() && !matches!(a, Action::Cast(_) | Action::Bow));
        let time = if hurried { slip.len as f32 } else { 9. };
        let start = slot as f32 * time * 0.3;
        let u = ease(start, start + time * 0.7, age);
        p[FOOT + slot] += from * (1. - u)
            + Vec3::Y * (0.24 * u * (1. - u) * (Vec2::new(from.x, from.z).length() * 6.).min(1.));
    }
}
fn settled(a: &Actor, f: &Fighter, tick: u32) -> Plan {
    let mut p = plan(a, f, tick);
    if let Some(slip) = f.slip {
        carry_over(&mut p, slip, f);
    }
    for foot in &mut p[FOOT..] {
        foot.y += 0.055 * f.spin;
    }
    p[HIPS].y += 0.02 * f.spin;
    if let Some(leap) = f.leap {
        falling(&mut p, leap, a.lift, tick);
    }
    if f.dash > 0 {
        // Both feet keep off the ground until the landing.
        let u = f.dash as f32 / DASH_TICKS as f32;
        let hop = 0.1 + HOP * (1. - ease(0.8, 1., u));
        for foot in &mut p[FOOT..] {
            foot.y = foot.y.max(hop);
        }
    }
    p
}

/// The way over the edge, the spread body in the air, and the landing flat on the face.
fn falling(p: &mut Plan, leap: crate::sim::isle::Leap, lift: f32, tick: u32) {
    use crate::sim::isle::Off;
    let time = tick as f32 / 60.;
    let mut to = |t: f32, hips: Vec3, up: Vec3, arms: [Vec3; 2], feet: [Vec3; 2], nod: f32| {
        p[HIPS] = p[HIPS].lerp(hips, t);
        p[UP] = p[UP].normalize().lerp(up, t).normalize_or(Vec3::Y);
        p[TURN] = p[TURN].lerp(vec3(0., 0., nod), t);
        for slot in 0..2 {
            let s = if slot == 0 { 1. } else { -1. };
            p[WRIST + slot] = p[WRIST + slot].lerp(arms[slot], t);
            p[POLE + slot] = p[POLE + slot].lerp(vec3(s, -0.5, -0.5), t);
            p[FOOT + slot] = p[FOOT + slot].lerp(feet[slot], t);
        }
    };
    let both = |v: Vec3| [v, vec3(-v.x, v.y, v.z)];
    if leap.down > 0 {
        faceplant(p, leap.down as f32);
        return;
    }
    if leap.off == Off::Bell {
        // Upright in the light: the arms float beside the body, the toes point down.
        let t = leap.age as f32;
        let near = if leap.below() {
            1. - ease(0.02, 0.16, leap.left(lift))
        } else {
            0.
        };
        let float = |k: f32| 0.03 * (time * 1.7 + k).sin();
        let arms = [1., -1.].map(|s| vec3(s * 0.40, -0.06 + float(s), 0.10));
        let feet = [
            vec3(0.09, 0.07, -0.04),
            vec3(-0.10, 0.15 + float(4.), -0.13),
        ];
        let up = vec3(0.05 * (time * 0.9).sin(), 1., -0.10);
        let look = -0.45 + 0.75 * ease(110., 190., t);
        let on = ease(8., 46., t) * (1. - near);
        to(on, vec3(0., 0.97, 0.), up, arms, feet, look);
        return;
    }
    let t = leap.age as f32;
    let beat = |k: f32| (time * 11. + k).sin() * 0.045 + (time * 7.3 + 2. * k).cos() * 0.035;
    match leap.off {
        Off::Run => {
            // Off one foot, the other knee high, both arms up.
            let arms = [vec3(0.26, 0.46, 0.10), vec3(-0.30, 0.42, 0.02)];
            let feet = [vec3(0.10, 0.56, 0.44), vec3(-0.10, 0.22, -0.52)];
            to(
                ease(0., 7., t),
                vec3(0., 0.95, 0.),
                vec3(0., 0.97, 0.20),
                arms,
                feet,
                -0.1,
            );
        }
        Off::Tip => {
            // The arms go round and find nothing.
            let round = |s: f32| {
                let (y, z) = (t * 0.42 + s).sin_cos();
                vec3(s * 0.34, 0.14 + 0.34 * y, 0.34 * z)
            };
            let feet = [
                vec3(0.10, 0.10, 0.06),
                vec3(-0.11, 0.10 + 0.012 * t.min(20.), -0.12),
            ];
            let lean = 0.5 * ease(2., 22., t);
            let up = vec3(0., 1. - lean * 0.4, 0.15 + lean);
            to(
                ease(0., 6., t),
                vec3(0., 0.90, 0.10 * lean),
                up,
                [round(1.), round(-1.)],
                feet,
                0.35,
            );
        }
        Off::Roll | Off::Thrown | Off::Bell => {}
    }
    let (from, end) = tumble(leap.off);
    let tuck = ease(from - 4., from + 14., t) * (1. - ease(end - 20., end, t));
    let ball = [vec3(0.17, 0.60, 0.34), vec3(-0.15, 0.52, 0.30)];
    let arms = both(vec3(0.20, -0.36, 0.14));
    to(
        tuck,
        vec3(0., 0.92, 0.),
        vec3(0., 0.62, 0.78),
        arms,
        ball,
        0.5,
    );
    // It catches itself and lies on the air.
    let near = leap.prone(lift);
    let flat = ease(end - 14., end + 8., t);
    let arms = [1., -1.].map(|s| vec3(s * 0.42, 0.22 + beat(s), 0.18 - 0.3 * beat(-s)));
    let feet = [1., -1.].map(|s| vec3(s * 0.29, 1.12 + 1.4 * beat(s + 3.), -0.64));
    to(
        flat,
        vec3(0., 0.92, 0.),
        vec3(0., 0.22, 0.97),
        arms,
        feet,
        -0.45,
    );
    if leap.below() {
        // Out of the cloud head first, then arms and legs brake and fight the wind.
        let left = leap.left(lift);
        let dive = ease(0.55, 0.85, left);
        let arms = [1., -1.].map(|s| vec3(s * 0.24, -0.34 + beat(s), -0.24));
        let feet = [1., -1.].map(|s| vec3(s * 0.12, 1.42 + beat(s + 3.), -0.52));
        let up = vec3(0.10 * (time * 5.).sin(), -0.42, 0.90);
        to(dive, vec3(0., 0.92, 0.), up, arms, feet, -0.6);
        let fight = ease(0.62, 0.5, left);
        let arms = [1., -1.].map(|s| {
            let (y, z) = (time * 13. + s * 1.3).sin_cos();
            vec3(s * 0.43, 0.08 + 0.22 * y, 0.10 + 0.24 * z)
        });
        let feet = [1., -1.].map(|s| {
            let kick = (time * 11. + s * 1.6).sin();
            vec3(s * 0.21, 0.84 + 0.20 * kick, -0.46 + 0.24 * kick)
        });
        let up = vec3(0.16 * (time * 6.).sin(), 0.42, 0.90);
        to(fight, vec3(0., 0.92, 0.), up, arms, feet, -0.1);
    }
    // Arms and legs still row when the ground comes.
    if near > 0. {
        let was = *p;
        faceplant(p, 0.);
        for (q, was) in p.iter_mut().zip(was) {
            *q = was.lerp(*q, near);
        }
    }
}
/// One moment on the ground: hips, direction of the torso, hands and feet in the frame of the body, nod.
struct Lying(f32, Vec3, Vec3, [Vec3; 2], [Vec3; 2]);
/// Flat on the face, the legs a moment later. It lies there, draws in its hands, pushes itself up over
/// one knee, stands and shakes its head. `t` counts ticks since the thud.
fn faceplant(p: &mut Plan, t: f32) {
    let live = *p;
    let both = |x: f32, y: f32, z: f32| [vec3(x, y, z), vec3(-x, y, z)];
    let ahead = [vec3(0.36, 0.07, 1.02), vec3(-0.27, 0.07, 1.08)];
    let spread = [vec3(0.22, 0.15, -0.74), vec3(-0.17, 0.15, -0.76)];
    let keys = [
        // The thud: belly and face are down, the shins still up.
        Lying(
            0.,
            vec3(0., 0.17, 0.),
            vec3(0., -0.01, 1.),
            ahead,
            both(0.20, 0.72, -0.44),
        ),
        Lying(
            3.,
            vec3(0., 0.16, 0.),
            vec3(0., 0., 1.),
            ahead,
            both(0.20, 0.78, -0.36),
        ),
        // A tiny bounce, and the legs flop down.
        Lying(
            8.,
            vec3(0., 0.225, 0.02),
            vec3(0., -0.03, 1.),
            ahead,
            both(0.20, 0.50, -0.62),
        ),
        Lying(13., vec3(0., 0.17, 0.02), vec3(0., 0., 1.), ahead, spread),
        Lying(
            16.,
            vec3(0., 0.17, 0.02),
            vec3(0., 0., 1.),
            ahead,
            spread.map(|v| v + Vec3::Y * 0.06),
        ),
        Lying(19., vec3(0., 0.17, 0.02), vec3(0., 0., 1.), ahead, spread),
        Lying(30., vec3(0., 0.17, 0.02), vec3(0., 0., 1.), ahead, spread),
        // Hands beside the shoulders, chest up.
        Lying(
            39.,
            vec3(0., 0.17, 0.),
            vec3(0., 0.10, 1.),
            both(0.40, 0.07, 0.40),
            spread,
        ),
        Lying(
            49.,
            vec3(0., 0.34, -0.10),
            vec3(0., 0.50, 0.86),
            both(0.30, 0.07, 0.46),
            both(0.14, 0.14, -0.50),
        ),
        Lying(
            59.,
            vec3(0., 0.52, -0.05),
            vec3(0., 0.74, 0.67),
            [vec3(0.20, 0.44, 0.34), vec3(-0.24, 0.10, 0.44)],
            [vec3(0.13, 0.06, 0.16), vec3(-0.13, 0.14, -0.36)],
        ),
    ];
    let next = keys.iter().position(|k| k.0 > t).unwrap_or(keys.len());
    let from = &keys[next.max(1) - 1];
    let to = &keys[next.min(keys.len() - 1)];
    let u = ease(from.0, to.0.max(from.0 + 1.), t);
    p[HIPS] = from.1.lerp(to.1, u);
    p[UP] = from.2.lerp(to.2, u);
    p[TURN] = Vec3::ZERO;
    for slot in 0..2 {
        let s = if slot == 0 { 1. } else { -1. };
        p[WRIST + slot] = from.3[slot].lerp(to.3[slot], u) - shoulder(p, slot);
        p[POLE + slot] = vec3(s, 0.1, -0.8);
        p[FOOT + slot] = from.4[slot].lerp(to.4[slot], u);
    }
    let stands = ease(59., 72., t);
    for (q, live) in p.iter_mut().zip(live) {
        *q = q.lerp(live, stands);
    }
    // A little shaken.
    let dazed = ease(70., 80., t) * (1. - ease(90., 104., t));
    p[TURN] += vec3(0.16 * ((t - 72.) * 0.55).sin(), 0., 0.34) * dazed;
    p[HIPS].x += 0.02 * ((t - 70.) * 0.2).sin() * dazed;
    p[UP] += vec3(0.05 * ((t - 70.) * 0.2).sin(), 0., 0.12) * dazed;
}
/// Ticks from which to which the body goes head over heels.
fn tumble(off: crate::sim::isle::Off) -> (f32, f32) {
    use crate::sim::isle::Off;
    match off {
        Off::Run => (20., 60.),
        Off::Tip => (14., 66.),
        Off::Roll | Off::Thrown | Off::Bell => (0., 52.),
    }
}
/// Pitch of the head, positive down.
pub(crate) fn plan_nod(a: &Actor, f: &Fighter, tick: u32) -> f32 {
    settled(a, f, tick)[TURN].z
}

pub fn pose(actor: &Actor, body: &Fighter, tick: u32) -> [Vec3; 17] {
    let forward = actor.dir.normalize_or(Vec2::Y);
    let left = -forward.perp();
    let p = settled(actor, body, tick);
    let hips = p[HIPS];
    let up = p[UP].normalize();
    let prone = body.leap.map_or(0., |l| l.prone(actor.lift));
    let swim = ease(1.04, 1.42, body.depth);
    let roll = if body.roll == 0 {
        0.
    } else {
        (body.roll - 1) as f32 / (ROLL_TICKS - 1) as f32
    };
    let tuck = ease(0., 0.27, roll) * (1. - ease(0.73, 1., roll));
    let mut joints = [Vec3::ZERO; 17];
    if let Some(seat) = body.seat {
        joints[1] = Vec3::Y * 0.03;
        joints[2] = vec3(0., 0.26, 0.03);
        joints[3] = vec3(0., 0.55, 0.07);
        joints[4] = vec3(0., 0.61, 0.09);
        for (s, leg) in [(1., 11), (-1., 5)] {
            joints[leg..leg + 3].copy_from_slice(&limb(
                vec3(s * 0.08, 0., 0.),
                vec3(s * 0.43, -0.59, 0.12),
                vec3(s * 0.75, 0., 1.),
                0.432,
                0.376,
            ));
            joints[leg + 3..leg + 6].copy_from_slice(&limb(
                vec3(s * 0.18, 0.45, 0.06),
                vec3(s * 0.13, 0.24, 0.46),
                vec3(s * 0.4, -1., 0.),
                0.286,
                0.245,
            ));
        }
        return joints.map(|q| {
            let xz = left * q.x + forward * q.z;
            seat + vec3(xz.x, q.y, xz.y)
        });
    }
    joints[0] = hips;
    joints[2] = waist(&p);
    joints[1] = hips + (joints[2] - hips).normalize() * 0.03;
    joints[3] = joints[2] + up.lerp(Vec3::Z, tuck * 0.75).normalize() * 0.29;
    let neck = vec3(0., 0.06 - tuck * 0.09, 0.02 + tuck * 0.04);
    joints[4] = joints[3] + neck.lerp(up * 0.063, prone);
    for slot in 0..2 {
        let s = if slot == 0 { 1. } else { -1. };
        let leg = if slot == 0 { 11 } else { 5 };
        let arm = leg + 3;
        let thigh = hips + turned(vec3(s * 0.08, 0., 0.), p[TURN].y);
        let knee = turned(
            vec3(
                s * (0.15 + 0.2 * prone),
                0.2 - swim - 1.2 * prone,
                1. - 0.9 * prone,
            ),
            (p[TURN].y + body.feet[slot]) * 0.5,
        );
        let foot = p[FOOT + slot];
        joints[leg..leg + 3].copy_from_slice(&limb(thigh, foot, knee, 0.432, 0.376));
        let root = shoulder(&p, slot);
        let hand = if let Some(rope) = body.rope {
            let cast = (rope.age as f32 / crate::sim::mounts::THROW as f32).min(1.);
            let tug = (rope.age as f32 * 0.13).sin() * 0.05;
            let brace = vec3(-s * 0.10, -0.17, 0.39 + tug);
            let reach = if slot == 1 {
                let from = vec3(s * 0.12, 0.38, -0.18);
                let thrown = vec3(0., 0.09, 0.51);
                from.lerp(thrown, ease(0., 0.32, cast))
                    .lerp(brace, ease(0.32, 1., cast))
            } else {
                brace
            };
            root + reach
        } else {
            root + p[WRIST + slot]
        };
        joints[arm..arm + 3].copy_from_slice(&limb(root, hand, p[POLE + slot], 0.286, 0.245));
    }

    if tuck > 0. {
        let dir = body.roll_dir.normalize_or(forward);
        let axis = vec3(dir.dot(forward), 0., -dir.dot(left));
        let turn = Quat::from_axis_angle(axis, TAU * ease(0.04, 0.96, roll));
        let pivot = hips + vec3(0., 0.055, 0.245) * tuck;
        let mut height = f32::NEG_INFINITY;
        for (i, joint) in joints.iter_mut().enumerate() {
            *joint = turn * (*joint - pivot);
            let radius = match i {
                4 => 0.32,
                0..=3 => 0.18,
                _ => 0.1,
            };
            height = height.max(radius - joint.y);
        }
        for joint in &mut joints {
            *joint += vec3(hips.x, pivot.y + (height - pivot.y) * tuck, hips.z);
        }
    }
    if let Some(leap) = body.leap.filter(|l| l.down == 0) {
        let (from, end) = tumble(leap.off);
        let share = ease(from, end, leap.age as f32);
        // Whoever is thrown goes over backward.
        let side = if leap.way.dot(forward) < 0. { -1. } else { 1. };
        let turn = Quat::from_rotation_x(side * TAU * share);
        let pivot = hips + vec3(0., 0.10, 0.10);
        for joint in &mut joints {
            *joint = pivot + turn * (*joint - pivot);
        }
    }
    if prone > 0. && body.leap.is_some_and(|l| l.down > 0) {
        // A long body lies along the slope.
        let ground = |d: Vec2| crate::sim::WORLD.stand(actor.at + d, actor.lift);
        let slope = |d: Vec2| (0.5 * (ground(d) - ground(-d)) / d.length()).clamp(-0.5, 0.5);
        let (along, aside) = (slope(forward * 0.7), slope(left * 0.3));
        for joint in &mut joints {
            joint.y += prone * (along * joint.z + aside * joint.x);
        }
    }
    joints.map(|p| {
        let xz = actor.at + left * p.x + forward * p.z;
        vec3(xz.x, p.y - body.depth, xz.y)
    })
}

/// From a lying or frozen pose back to a living one: feet under the body first, then hands off
/// the ground and the hips up, the head last. Limbs keep their length on the way.
pub(crate) fn rise(rest: &[Vec3; 17], live: &[Vec3; 17], t: f32) -> [Vec3; 17] {
    let mid = |i: usize, from: f32, to: f32| rest[i].lerp(live[i], ease(from, to, t));
    let span = |a: usize, b: usize| live[a].distance(live[b]);
    let mut j = *live;
    // Swing up through a crouch instead of floating straight to the standing place.
    let fall = (live[0].y - rest[0].y).clamp(0., 0.7);
    j[0] = mid(0, 0.12, 0.92) - Vec3::Y * (fall * 0.16 * (PI * t).sin().powi(2));
    let toward = |root: Vec3, a: usize, b: usize, from: f32, to: f32| {
        let (x, y) = (
            (rest[b] - rest[a]).normalize_or(Vec3::Y),
            (live[b] - live[a]).normalize_or(Vec3::Y),
        );
        let q = Quat::IDENTITY.slerp(Quat::from_rotation_arc(x, y), ease(from, to, t));
        root + q * x * span(a, b)
    };
    j[2] = toward(j[0], 0, 2, 0.12, 0.9);
    j[1] = j[0].lerp(j[2], span(0, 1) / span(0, 2));
    j[3] = toward(j[2], 2, 3, 0.18, 0.96);
    j[4] = toward(j[3], 3, 4, 0.2, 1.);
    for (root, base, from) in [(5, 0, 0.12), (11, 0, 0.12), (8, 2, 0.18), (14, 2, 0.18)] {
        j[root] = toward(j[base], base, root, from, 0.94);
        let leg = base == 0;
        let (a, b) = if leg { (0., 0.55) } else { (0.3, 1.) };
        let mut end = mid(root + 2, a, b);
        if leg {
            let u = ease(a, b, t);
            end.y += 0.3 * u * (1. - u);
        }
        let pole = mid(root + 1, a, b) - j[root];
        let bend = limb(
            j[root],
            end,
            pole,
            span(root, root + 1),
            span(root + 1, root + 2),
        );
        j[root..root + 3].copy_from_slice(&bend);
    }
    j
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Body, Hand, Spell};

    fn actor() -> Actor {
        Actor {
            stride: 1.24,
            speed: 1.66,
            locomotion: Vec2::Y,
            ..Actor::new(Vec2::ZERO, Vec2::Y, Body::Person)
        }
    }

    #[test]
    fn swimming_keeps_head_above_water_and_legs_at_length() {
        let mut a = actor();
        let body = Fighter {
            depth: 2.,
            ..Default::default()
        };
        for tick in 0..120 {
            a.speed = tick as f32 / 60.;
            let joints = pose(&a, &body, tick);
            assert!(joints[4].y > 0.);
            for leg in [5, 11] {
                assert!((joints[leg].distance(joints[leg + 1]) - 0.432).abs() < 0.0001);
                assert!((joints[leg + 1].distance(joints[leg + 2]) - 0.376).abs() < 0.0001);
            }
        }
    }

    #[test]
    fn rotating_aim_and_travel_rotates_the_entire_roll() {
        let mut a = actor();
        let mut body = Fighter {
            roll_dir: Vec2::X,
            ..Default::default()
        };
        for tick in 1..=25 {
            body.roll = tick;
            let joints = pose(&a, &body, tick);
            a.dir = a.dir.perp();
            a.locomotion = a.locomotion.perp();
            body.roll_dir = body.roll_dir.perp();
            for (p, q) in joints.into_iter().zip(pose(&a, &body, tick)) {
                assert!(vec3(-p.z, p.y, p.x).distance(q) < 0.0001);
            }
        }
    }

    #[test]
    fn sprint_pairs_the_front_foot_with_the_opposite_arm() {
        let mut a = actor();
        let body = Fighter::default();
        for direction in [Vec2::Y, Vec2::NEG_Y] {
            a.locomotion = direction;
            let apart = |stride: f32| {
                let mut a = a;
                a.stride = stride;
                let joints = pose(&a, &body, 0);
                let feet = (joints[13].z - joints[7].z) * direction.y;
                (feet, (joints[10].z - joints[16].z) * direction.y)
            };
            let widest = (0..64)
                .map(|i| apart(i as f32 * TAU / 64.))
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap();
            assert!(widest.0 > 0.7 && widest.1 > 0.4, "{widest:?}");
        }
    }

    #[test]
    fn planted_guard_keeps_both_hands_fixed_when_aim_moves() {
        let mut a = actor();
        a.speed = 0.;
        a.locomotion = Vec2::ZERO;
        let mut body = Fighter {
            aim: Vec2::NEG_X,
            ..Default::default()
        };
        body.gesture = Hand {
            action: Some(Action::Cast(Spell::Shield)),
            age: 30,
            ..Default::default()
        };
        let guard = pose(&a, &body, 30);
        body.aim = Vec2::X;
        assert_eq!(pose(&a, &body, 30), guard);
        assert!(guard[10].z - guard[8].z > 0.28);
        assert!(guard[16].z - guard[14].z > 0.28);
    }

    #[test]
    fn fast_casts_pause_at_extension_and_channels_set_before_power() {
        for spell in [Spell::Spark, Spell::Orb, Spell::Push, Spell::Ice] {
            let at = |age, release| {
                let gesture = Hand {
                    action: Some(Action::Cast(spell)),
                    age,
                    release,
                    power: 1,
                    ..Default::default()
                };
                let act = act(
                    &Fighter {
                        gesture,
                        ..Default::default()
                    },
                    0.,
                );
                (act.hand[gesture.lead()], act.weight[gesture.lead()])
            };
            let extension = if spell == Spell::Ice { 5 } else { 4 };
            assert!(at(2, 0).0.z < 0.25, "{spell:?} {:?}", at(2, 0));
            assert!(at(extension, 0).0.z > 0.5);
            assert!(at(extension, 0).0.distance(at(extension + 2, 0).0) < 0.02);
            if spell == Spell::Ice {
                assert!(at(2, 3).0.z < 0.25);
                assert_eq!(at(30, 0).1, 1.);
                assert_eq!(at(30, 9).1, 0.);
            } else {
                assert_eq!(at(19, 0).1, 0.);
            }
        }
    }

    #[test]
    fn bolt_extends_one_arm_then_recovers() {
        let a = actor();
        let mut body = Fighter::default();
        let idle = pose(&a, &body, 30);
        body.gesture = Hand {
            action: Some(Action::Cast(Spell::Spark)),
            age: 4,
            ..Default::default()
        };
        let shot = pose(&a, &body, 30);
        assert!(shot[10].z - shot[8].z > 0.5);
        assert!(shot[16].z - shot[14].z < 0.3);
        body.gesture.age = 24;
        assert_eq!(pose(&a, &body, 30), idle);
    }
}
