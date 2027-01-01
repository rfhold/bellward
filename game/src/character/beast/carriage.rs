//! How a body on its feet carries itself, for the eye alone: it follows the slope, sets its feet on
//! the ground, leans, looks up and down and gives way under a blow. The rules never see any of it.
use super::{pile::Pile, tread::Tread};
use crate::sim::{
    Actor, Body, DT, Fighter, Snapshot,
    beasts::{Beast, Build, Clip, Limb, Model, Place},
    solid::Solid,
};
use glam::{Quat, Vec2, Vec3, Vec3Swizzles};
use std::{collections::BTreeMap, f32::consts::PI, sync::LazyLock};

/// Metres from the middle of the view within which bodies are worked out.
const SEEN: f32 = 26.;
/// A longer gap between two pictures starts afresh.
const GAP: f32 = 0.25;
/// Metres in one picture that are no way to walk.
const LEAP: f32 = 1.6;
const GRAVITY: f32 = 9.8;
/// The steepest ground that counts. More than that is an edge.
const STEEP: f32 = 1.1;
/// Metres that somebody may be away to be looked in the eye.
const EYES: f32 = 11.;

/// The legs of each kind from the hip or shoulder down to the foot.
static LEGS: LazyLock<Vec<Vec<Vec<usize>>>> =
    LazyLock::new(|| (Beast::ALL.iter()).map(|kind| legs(kind.model())).collect());
fn legs(m: &Model) -> Vec<Vec<usize>> {
    if matches!(m.build, Build::ManyLegs | Build::Dragon) {
        return vec![];
    }
    let root = |i: usize| {
        ["Thigh", "Upper."]
            .iter()
            .any(|n| m.joints[i].name.starts_with(n))
    };
    // Front left goes with hind right.
    ["ForeFoot.L", "Foot.R", "ForeFoot.R", "Foot.L"]
        .iter()
        .filter_map(|name| m.joints.iter().position(|j| j.name == *name))
        .filter_map(|foot| {
            let mut leg = vec![foot];
            while !root(leg[0]) {
                leg.insert(0, m.joints[leg[0]].parent?);
            }
            Some(leg)
        })
        .collect()
}

/// What a body knows of the others in this picture.
#[derive(Clone, Copy, Default)]
struct Note {
    /// The eyes of whoever it faces.
    foe: Option<Vec3>,
    /// The way that a blow of this moment pushes.
    push: Vec2,
    most: f32,
    solid: Option<&'static Solid>,
}
#[derive(Clone, Copy, Default)]
pub(super) struct Spring {
    pub at: f32,
    pub speed: f32,
}
impl Spring {
    pub fn step(&mut self, goal: f32, quick: f32, damp: f32, dt: f32) {
        let parts = (dt * 240.).ceil().max(1.);
        let h = dt / parts;
        for _ in 0..parts as u32 {
            self.speed += ((goal - self.at) * quick * quick - 2. * damp * quick * self.speed) * h;
            self.at += self.speed * h;
        }
    }
}
#[derive(Clone, Copy, Default)]
struct Sole {
    /// Where it stands in the world.
    held: Option<Vec2>,
    /// How far it is from where the clip has it.
    off: Vec2,
    /// Share of a step on the spot, and the way that this step makes up for.
    step: Option<(f32, Vec2)>,
}
struct Bearing {
    life: u32,
    kind: Beast,
    time: f32,
    at: Vec2,
    speed: Vec2,
    dir: Vec2,
    /// Rise of the ground to the front and to the left.
    slope: Vec2,
    lean: [Spring; 2],
    jolt: [Spring; 2],
    twist: f32,
    gaze: f32,
    hp: f32,
    sore: f32,
    pressed: Vec2,
    /// Where the last blow pushed it, to the front and to the left.
    struck: Vec2,
    since: f32,
    low: f32,
    grounded: f32,
    soles: [Sole; 4],
    /// Only for bosses.
    tread: Tread,
}
#[derive(Default)]
pub struct Bearings {
    notes: BTreeMap<usize, Note>,
    all: BTreeMap<usize, Bearing>,
    /// Joints of those that stand like people, worked out once in a picture.
    bones: BTreeMap<usize, [Vec3; 17]>,
    piles: BTreeMap<usize, Pile>,
}

/// How much more a blow from behind and from the side throws the body.
const BEHIND: f32 = 2.;
const ASIDE: f32 = 1.8;

pub(super) fn away(rate: f32, dt: f32) -> f32 {
    1. - (-dt / rate).exp()
}
pub(super) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub(super) fn flat(v: Vec2) -> Vec3 {
    Vec3::new(v.x, 0., v.y)
}
/// Height of the ground there, from the floor the body stands on.
fn ground(solid: Option<&Solid>, a: &Actor, at: Vec2) -> f32 {
    let Some(solid) = solid else { return 0. };
    let most = 0.12 + STEEP * at.distance(a.at);
    let h = solid.floor(at, a.lift + most) - a.lift;
    if h.abs() > most { 0. } else { h }
}
/// Turns a joint and all that hangs on it.
pub(super) fn twist(m: &Model, limbs: &mut [Limb], joint: usize, by: Quat) {
    let root = limbs[joint].at;
    let mut mine = [false; 64];
    for i in joint..limbs.len() {
        mine[i] = i == joint || m.joints[i].parent.is_some_and(|p| mine[p]);
        if mine[i] {
            limbs[i].at = root + by * (limbs[i].at - root);
            limbs[i].turn = (by * limbs[i].turn).normalize();
        }
    }
}
/// Bends a leg so that its foot comes to `end`. The bones keep their lengths.
pub(super) fn bend(m: &Model, limbs: &mut [Limb], leg: &[usize], end: Vec3) {
    let n = leg.len();
    let mut p: Vec<Vec3> = leg.iter().map(|&j| limbs[j].at).collect();
    let len: Vec<f32> = p.windows(2).map(|w| w[0].distance(w[1])).collect();
    let root = p[0];
    let reach = len.iter().sum::<f32>() * 0.999;
    let end = root + (end - root).clamp_length_max(reach);
    for _ in 0..12 {
        p[n - 1] = end;
        for i in (0..n - 1).rev() {
            p[i] = p[i + 1] + (p[i] - p[i + 1]).normalize_or(Vec3::Y) * len[i];
        }
        p[0] = root;
        for i in 1..n {
            p[i] = p[i - 1] + (p[i] - p[i - 1]).normalize_or(Vec3::NEG_Y) * len[i - 1];
        }
        if p[n - 1].distance_squared(end) < 1e-6 {
            break;
        }
    }
    for k in 0..n - 1 {
        let old = (limbs[leg[k + 1]].at - limbs[leg[k]].at).normalize_or(Vec3::NEG_Y);
        let new = (p[k + 1] - limbs[leg[k]].at).normalize_or(Vec3::NEG_Y);
        twist(m, limbs, leg[k], Quat::from_rotation_arc(old, new));
    }
}

impl Bearings {
    /// Looks at everybody in view once for each picture.
    pub(crate) fn heed(&mut self, s: &Snapshot, middle: Vec2) {
        self.notes.clear();
        self.bones.clear();
        let Some(play) = &s.play else {
            self.all.clear();
            return;
        };
        let near = |a: &Actor| a.at.distance_squared(middle) < SEEN * SEEN;
        let people: Vec<&Actor> = (s.actors.iter().take(play.fighters.len()))
            .filter(|a| a.kind == Body::Person && a.hp > 0. && near(a))
            .collect();
        for (i, (a, f)) in s.actors.iter().zip(&play.fighters).enumerate() {
            let bony = f.beast.as_ref().is_some_and(|b| b.kind.upright());
            if f.clips().is_none() && !bony || !near(a) {
                continue;
            }
            let level = |q: &&&Actor| (q.lift - a.lift).abs() < 4.;
            let foe = (people.iter().filter(level))
                .filter(|q| (q.at - a.at).normalize_or(a.dir).dot(a.dir) > 0.1)
                .map(|q| (q.at.distance(a.at), q))
                .filter(|(d, _)| *d < EYES)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            // Nothing in a picture tells who hurt it. Whoever faces it best is the most likely one.
            let by = (people.iter().filter(level))
                .map(|q| (q.dir.dot((a.at - q.at).normalize_or(-q.dir)), q))
                .max_by(|a, b| a.0.total_cmp(&b.0));
            let push = match by {
                _ if a.velocity.length() > 0.8 => a.velocity.normalize(),
                Some((facing, q)) if facing > 0.6 => (a.at - q.at).normalize_or(-a.dir),
                _ => -a.dir,
            };
            let note = Note {
                foe: foe.map(|(_, q)| flat(q.at) + Vec3::Y * (q.lift + 1.5)),
                push,
                most: play.most_health(i),
                solid: s.solid(),
            };
            self.notes.insert(i, note);
        }
        let notes = &self.notes;
        self.all.retain(|i, _| notes.contains_key(i));
        self.piles.retain(|i, _| notes.contains_key(i));
    }
    /// The limbs of a clip as this body carries them on the ground where it is.
    pub(crate) fn carry(
        &mut self,
        i: usize,
        f: &Fighter,
        a: &Actor,
        time: f32,
        limbs: &mut [Limb],
    ) {
        if let Some((me, note, dt, known)) = self.of(i, f, a, time) {
            me.carry(&note, f, a, dt, known, limbs);
        }
    }
    /// The bones of a dead body fall apart, and find each other when it stands again.
    pub(crate) fn scatter(
        &mut self,
        i: usize,
        f: &Fighter,
        a: &Actor,
        time: f32,
        limbs: &mut [Limb],
    ) {
        let Some(note) = self.notes.get(&i).copied() else {
            return;
        };
        let b = f.beast.as_ref().unwrap();
        // It has its health again a moment before it begins to get up.
        if a.hp <= 0. || f.doll.is_some() {
            let old = self.piles.remove(&i).filter(|p| p.is_of(f.life, time));
            let mut pile =
                old.unwrap_or_else(|| Pile::new(b.model(), f, i, time, note.push, limbs));
            pile.run(time, |at| ground(note.solid, a, at));
            pile.lay(limbs);
            self.piles.insert(i, pile);
        } else if let Some(pile) = self.piles.get(&i) {
            match b.playing(Clip::Rising) {
                Some(t) => pile.gather(t / b.model().length(Clip::Rising), limbs),
                None => drop(self.piles.remove(&i)),
            }
        }
    }
    /// How a spider rolls over, a bear drops on its side and a goblin sprawls. The body that the
    /// physics knows may stay on its feet, so the clip has the eye once there is no life left.
    pub(crate) fn drop_dead(&self, i: usize, f: &Fighter, a: &Actor, limbs: &mut [Limb]) {
        if a.hp > 0. || f.doll.is_none() {
            return;
        }
        let m = f.beast.as_ref().unwrap().model();
        let time = f.down_ticks as f32 * DT;
        let pose = m.sample(Clip::Falling, time.min(m.length(Clip::Falling)));
        let solid = self.notes.get(&i).and_then(|n| n.solid);
        let middle = limbs[0].at.xz();
        let side = Vec2::new(a.dir.y, -a.dir.x);
        // A boss is so long that the ground under its hips says little about the rest.
        let strong = f.beast.as_ref().unwrap().kind.strong();
        let half = if strong {
            m.joints[m.top.0].rest.z.abs().max(0.4)
        } else {
            0.4
        };
        let rise = |way: Vec2| {
            let over = |half: f32| {
                (ground(solid, a, middle + way * half) - ground(solid, a, middle - way * half))
                    / (2. * half)
            };
            // A rock beside the body is no slope, so the gentler of two looks counts.
            let (near, far) = (over(0.4), over(half));
            if near.abs() < far.abs() { near } else { far }
        };
        let up = Vec3::Y - flat(a.dir * rise(a.dir)) - flat(side * rise(side));
        let turn = Quat::from_rotation_arc(Vec3::Y, up.normalize())
            * Quat::from_rotation_y(a.dir.x.atan2(a.dir.y));
        let thrown = (limbs[0].at.y - m.joints[0].rest.y).max(0.);
        let hips = turn * pose.hips;
        let floor = ground(solid, a, middle) + thrown;
        let at = Vec3::new(middle.x - hips.x, floor, middle.y - hips.z);
        for (limb, mut to) in limbs.iter_mut().zip(m.limbs(&pose, at, turn)) {
            if strong {
                let deep = ground(solid, a, to.at.xz()) - to.at.y;
                // Anything higher is an obstacle, which would tear this joint out of the body.
                if deep < (half * 0.25).max(0.2) {
                    to.at.y += deep.max(0.);
                }
            }
            *limb = limb.mix(to, smooth(time / 0.12));
        }
    }
    /// The same for a body with the joints of a person.
    pub(crate) fn bones(
        &mut self,
        i: usize,
        f: &Fighter,
        a: &Actor,
        time: f32,
        joints: &[Vec3; 17],
    ) -> [Vec3; 17] {
        if let Some(done) = self.bones.get(&i) {
            return *done;
        }
        let mut out = *joints;
        let whole = f.recovery == 0 && f.start_pose.is_none();
        if let Some((me, note, dt, known)) = self.of(i, f, a, time).filter(|_| whole) {
            me.bones(&note, f, a, dt, known, &mut out);
        }
        self.bones.insert(i, out);
        out
    }
    /// What it knows of this body, with the seconds since the last picture.
    fn of(
        &mut self,
        i: usize,
        f: &Fighter,
        a: &Actor,
        time: f32,
    ) -> Option<(&mut Bearing, Note, f32, bool)> {
        let note = self.notes.get(&i).copied()?;
        let b = f.beast.as_ref()?;
        // A rider sits where the rules put the seat.
        let own = f.mount.is_some() || f.doll.is_some() || a.hp <= 0.;
        if own || f.frozen > 0. {
            self.all.remove(&i);
            return None;
        }
        let known = self.all.get(&i).is_some_and(|b0| {
            let gap = time - b0.time;
            let same = b0.life == f.life && b0.kind == b.kind;
            same && (0. ..GAP).contains(&gap) && b0.at.distance(a.at) < LEAP
        });
        if !known {
            self.all.insert(i, Bearing::new(f, a, b.kind, time));
        }
        let me = self.all.get_mut(&i).unwrap();
        let dt = if known { time - me.time } else { GAP * 4. };
        me.time = time;
        Some((me, note, dt, known))
    }
}
impl Bearing {
    fn new(f: &Fighter, a: &Actor, kind: Beast, time: f32) -> Self {
        Self {
            life: f.life,
            kind,
            time,
            at: a.at,
            speed: a.locomotion,
            dir: a.dir,
            slope: Vec2::ZERO,
            lean: Default::default(),
            jolt: Default::default(),
            twist: 0.,
            gaze: 0.,
            hp: a.hp,
            sore: 0.,
            struck: Vec2::NEG_X,
            pressed: Vec2::ZERO,
            since: 1.,
            low: 0.,
            grounded: 1.,
            soles: Default::default(),
            tread: Default::default(),
        }
    }
    fn carry(
        &mut self,
        note: &Note,
        f: &Fighter,
        a: &Actor,
        dt: f32,
        known: bool,
        limbs: &mut [Limb],
    ) {
        let b = f.beast.as_ref().unwrap();
        if b.kind.strong() {
            self.at = a.at;
            self.tread.carry(f, a, dt, known, limbs);
            return;
        }
        let m = b.model();
        let left = -a.dir.perp();
        let local = |v: Vec2| Vec2::new(v.dot(a.dir), v.dot(left));
        let heft = (60. / m.mass).clamp(0.3, 1.).sqrt();
        let act = b.act.map(|act| act.clip);
        let stands = b.place == Place::Ground
            && f.depth < 0.05
            && !b.lifted()
            && !matches!(
                act,
                Some(Clip::Rising | Clip::Falling | Clip::Dig | Clip::Emerge)
            );
        self.grounded += (f32::from(u8::from(stands)) - self.grounded) * away(0.1, dt);

        let long = [m.reach[0].abs(), m.reach[1].abs()].map(|r| r.max(m.radius * 0.7));
        let at = |d: Vec2| ground(note.solid, a, a.at + d);
        let rise = Vec2::new(
            (at(a.dir * long[1]) - at(a.dir * -long[0])) / (long[0] + long[1]),
            (at(left * m.radius) - at(left * -m.radius)) / (2. * m.radius),
        );
        self.slope += (rise * self.grounded - self.slope) * away(0.09, dt);

        // Against a slower copy of its own speed: that is how much it speeds up, slows or swerves.
        let speed = a.locomotion + a.velocity;
        let push = local(speed - self.speed) / 0.2 / GRAVITY;
        self.speed += (speed - self.speed) * away(0.2, dt);
        let (four, upright) = match m.build {
            Build::FourLegs => (1., 0.),
            Build::Upright | Build::Bird => (0., 1.),
            _ => (0.25, 0.),
        };
        let along = push.x.clamp(-0.6, 0.6) * (upright * 0.42 - four * 0.2);
        let aside = push.y.clamp(-0.7, 0.7) * (upright * 0.34 + four * 0.38);
        let quick = 13. * heft;
        self.lean[0].step(along * self.grounded, quick, 0.7, dt);
        self.lean[1].step(aside * self.grounded, quick, 0.7, dt);

        // The head goes first into a turn and the tail last.
        self.dir = (self.dir + (a.dir - self.dir) * away(0.13, dt)).normalize_or(a.dir);
        let late = self.dir.angle_to(a.dir).clamp(-0.9, 0.9);
        self.twist += (-late - self.twist) * away(0.05, dt);

        self.wince(note, a, local(note.push), heft, dt, known);
        // The clip throws the head up, as a blow from the front does.
        let less = 1. - (-self.struck.x).clamp(0., 1.);
        if less > 0. && f.doll.is_none() {
            limbs.copy_from_slice(&b.less_hurt(a, f.depth, limbs, less * 0.85));
        }
        self.look(note, f, a, m, limbs, dt);

        let yaw = Quat::from_rotation_y(a.dir.x.atan2(a.dir.y));
        // To the front and to the left, by radians.
        let tip = |front: f32, side: f32| {
            yaw * Quat::from_rotation_x(front) * Quat::from_rotation_z(-side) * yaw.conjugate()
        };
        let legs = &LEGS[self.kind as usize];
        let was: Vec<Limb> = legs.iter().map(|leg| limbs[leg[leg.len() - 1]]).collect();
        let hill = Vec2::new(self.slope.x.atan(), self.slope.y.atan());
        let (nose, side) = match m.build {
            Build::FourLegs => (0.92, 0.45),
            Build::Upright | Build::Bird => (-0.22, 0.),
            _ => (1., 1.),
        };
        let lean = [self.lean[0].at, self.lean[1].at];
        let jolt = [
            (self.jolt[0].at + self.pressed.x).clamp(-0.5, 0.75),
            (self.jolt[1].at + self.pressed.y).clamp(-0.7, 0.7),
        ];
        let share = if upright > 0. { 0.3 } else { 0.8 };
        let turn = tip(
            -hill.x * nose + lean[0] * share + jolt[0] * 0.15,
            -hill.y * side + lean[1] * share + jolt[1] * 0.2,
        );
        let base = flat(a.at) + Vec3::Y * (limbs[0].at.y * 0.35);
        for l in limbs.iter_mut() {
            l.at = base + turn * (l.at - base);
            l.turn = (turn * l.turn).normalize();
        }
        let named = |name: &str| m.joints.iter().position(|j| j.name == name);
        let trunk: Vec<usize> = ["Spine", "Chest"].into_iter().filter_map(named).collect();
        for &j in &trunk {
            let n = trunk.len() as f32;
            let part = (1. - share) / n;
            let q = tip(
                lean[0] * part + jolt[0] * 0.55 / n,
                lean[1] * part + jolt[1] * 0.55 / n,
            );
            let q = q * Quat::from_rotation_y((self.twist * 0.3 + jolt[1] * 0.35) / n);
            twist(m, limbs, j, q);
        }
        let n = m.neck.len().max(1) as f32;
        for &j in &m.neck {
            // The eyes stay level while the body tips, and a blow throws the head last and most.
            let level = hill.x * nose * 0.55 - lean[0] * 0.6;
            let q = tip(
                (self.gaze + level + jolt[0] * 0.6) / n,
                (jolt[1] * 0.5 - lean[1] * 0.5) / n,
            );
            twist(
                m,
                limbs,
                j,
                q * Quat::from_rotation_y(self.twist * 0.35 / n),
            );
        }
        for name in ["Tail", "Tail2"] {
            if let Some(j) = named(name) {
                let q = tip(0., 0.) * Quat::from_rotation_y(-self.twist * 0.35 - jolt[1] * 0.3);
                twist(m, limbs, j, q);
            }
        }
        if m.build == Build::ManyLegs || legs.is_empty() {
            return;
        }
        self.stand(note, a, m, legs, &was, limbs, dt);
    }
    /// Bones hang loose: they stoop, rattle as they go, and the skull comes after.
    fn bones(
        &mut self,
        note: &Note,
        f: &Fighter,
        a: &Actor,
        dt: f32,
        known: bool,
        j: &mut [Vec3; 17],
    ) {
        let left = -a.dir.perp();
        let local = |v: Vec2| Vec2::new(v.dot(a.dir), v.dot(left));
        let stands = f.depth < 0.05 && f.roll == 0 && f.seat.is_none();
        self.grounded += (f32::from(u8::from(stands)) - self.grounded) * away(0.1, dt);
        let speed = a.locomotion + a.velocity;
        let push = local(speed - self.speed) / 0.2 / GRAVITY;
        self.speed += (speed - self.speed) * away(0.2, dt);
        let run = (speed.length() / 6.).min(1.);
        // While it strikes or draws, the weapon needs the arms where they are.
        let busy = f.gesture.action.is_some() && f.gesture.release == 0;
        let stoop = if busy { 0.07 } else { 0.17 - 0.30 * run };
        self.lean[0].step(stoop + push.x.clamp(-0.6, 0.6) * 0.2, 11., 0.5, dt);
        self.lean[1].step(push.y.clamp(-0.7, 0.7) * 0.3, 11., 0.5, dt);
        self.dir = (self.dir + (a.dir - self.dir) * away(0.16, dt)).normalize_or(a.dir);
        self.twist = -self.dir.angle_to(a.dir).clamp(-0.9, 0.9);
        self.wince(note, a, local(note.push), 1., dt, known);

        let yaw = Quat::from_rotation_y(a.dir.x.atan2(a.dir.y));
        let tip = |front: f32, side: f32| {
            yaw * Quat::from_rotation_x(front) * Quat::from_rotation_z(-side) * yaw.conjugate()
        };
        let beat = self.time * (5. + 13. * run) + self.life as f32;
        let sway = (
            beat.sin() * (0.02 + 0.045 * run),
            (beat * 0.5).sin() * (0.05 + 0.05 * run),
        );
        let hips = j[0];
        let jolt = [0, 1].map(|k| (self.jolt[k].at + [self.pressed.x, self.pressed.y][k]) * 1.2);
        let trunk = tip(
            (self.lean[0].at + sway.0 + jolt[0].clamp(-0.6, 0.6)) * self.grounded,
            (self.lean[1].at + sway.1 + jolt[1].clamp(-0.6, 0.6)) * self.grounded,
        );
        for k in [1, 2, 3, 4, 8, 9, 10, 14, 15, 16] {
            j[k] = hips + trunk * (j[k] - hips);
        }
        // The skull looks up again, and nods after the rest.
        let nod = (beat - 1.1).sin() * (0.05 + 0.10 * run);
        let up = tip(
            nod - self.lean[0].at * 0.8 + jolt[0],
            jolt[1] - sway.1 * 1.6,
        ) * Quat::from_rotation_y(self.twist * 0.5);
        j[4] = j[3] + Quat::IDENTITY.slerp(up, self.grounded) * (j[4] - j[3]);

        let mut low: f32 = 0.;
        let ends = [5, 11].map(|leg| {
            let foot = j[leg + 2];
            let end = foot + Vec3::Y * ground(note.solid, a, foot.xz()) * self.grounded;
            let len = j[leg].distance(j[leg + 1]) + j[leg + 1].distance(foot);
            let way = j[leg] - end;
            let tall = ((len * 0.985).powi(2) - way.xz().length_squared()).max(0.);
            low = low.max(way.y - tall.sqrt());
            end
        });
        self.low += (low - self.low) * away(if low > self.low { 0.03 } else { 0.1 }, dt);
        for (k, q) in j.iter_mut().enumerate() {
            if !matches!(k, 6 | 7 | 12 | 13) {
                q.y -= self.low;
            }
        }
        for (leg, end) in [5, 11].into_iter().zip(ends) {
            let (root, knee, foot) = (j[leg], j[leg + 1], j[leg + 2]);
            let (over, under) = (root.distance(knee).max(0.01), knee.distance(foot).max(0.01));
            // Its height has changed, not the way in which the knee points.
            let mid = (root + foot) * 0.5;
            let (over, under) = if self.low > 0. {
                (0.432, 0.376)
            } else {
                (over, under)
            };
            let way = end - root;
            let far = way.length().clamp(0.1, over + under - 0.004);
            let axis = way.normalize_or(Vec3::NEG_Y);
            let pole = knee - mid;
            let pole = (pole - axis * pole.dot(axis)).normalize_or(flat(a.dir));
            let along = (far * far + over * over - under * under) / (2. * far);
            j[leg + 1] = root + axis * along + pole * (over * over - along * along).max(0.).sqrt();
            j[leg + 2] = root + axis * far;
        }
    }
    /// A sum of small hurts throws it as much as one blow, but not again and again.
    fn wince(&mut self, note: &Note, a: &Actor, push: Vec2, heft: f32, dt: f32, known: bool) {
        let hurt = (self.hp - a.hp).max(0.) / note.most.max(1.);
        self.hp = a.hp;
        self.since += dt;
        self.sore = self.sore * (1. - away(0.6, dt)) + hurt;
        if hurt > 0. {
            self.struck = push;
        }
        if known && self.sore > 0.045 && self.since > 0.34 || hurt > 0.05 && self.since > 0.12 {
            let force = (self.sore * 6.).clamp(0.35, 1.) * heft;
            // The clip does its part for a blow from the front only.
            let ahead = if push.x > 0. { BEHIND } else { 1. };
            self.jolt[0].speed += push.x * force * 5.4 * ahead;
            self.jolt[1].speed += push.y * force * 5.4 * ASIDE;
            (self.sore, self.since) = (0., 0.);
        }
        for spring in &mut self.jolt {
            spring.step(0., 13., 0.42, dt);
        }
        // Under a spell that goes on it braces against it.
        let steady = if hurt > 0. { 0.13 * heft } else { 0. };
        self.pressed += (push * steady - self.pressed) * away(0.16, dt);
        self.at = a.at;
    }
    fn look(&mut self, note: &Note, f: &Fighter, a: &Actor, m: &Model, limbs: &[Limb], dt: f32) {
        let b = f.beast.as_ref().unwrap();
        let fierce = b.kind.fierce().is_some();
        let struck = (b.act.filter(|act| m.has(act.clip)))
            .is_some_and(|act| m.hits(act.clip).last().is_some_and(|t| act.time > t - 0.12));
        let goal = note.foe.filter(|_| fierce && !b.asleep && !b.eating);
        let goal = goal.map_or(0., |foe| {
            let head = limbs[m.mouth.0].at + Vec3::Y * a.lift;
            let way = foe - head;
            let down = (-way.y).atan2(way.xz().length().max(0.6)).clamp(-0.55, 0.6);
            down * if struck {
                0.
            } else if b.act.is_some() {
                0.5
            } else {
                0.8
            }
        });
        self.gaze += (goal - self.gaze) * away(0.12, dt);
    }
    fn stand(
        &mut self,
        note: &Note,
        a: &Actor,
        m: &Model,
        legs: &[Vec<usize>],
        was: &[Limb],
        limbs: &mut [Limb],
        dt: f32,
    ) {
        let slow = (a.locomotion + a.velocity).length() < 0.35;
        let size = m.shoulder;
        let slip = size * if slow { 0.13 } else { 0.1 };
        let turning = self.twist.abs() / 0.13;
        let time = (0.15 + 0.09 * size) / (1. + turning * 0.35);
        let mut ends = vec![];
        for k in 0..legs.len() {
            let foot = *legs[k].last().unwrap();
            let clip = was[k].at.xz();
            let down = was[k].at.y < m.joints[foot].rest.y + 0.045 * size;
            // Those on the same corners go together. One of two waits for the other.
            let busy = (0..legs.len()).any(|j| {
                j != k && (legs.len() < 4 || j / 2 != k / 2) && self.soles[j].step.is_some()
            });
            let sole = &mut self.soles[k];
            let mut up = 0.;
            if let Some((t, from)) = &mut sole.step {
                *t += dt / time;
                sole.off = *from * (1. - smooth(*t));
                up = (PI * t.min(1.)).sin() * 0.1 * size;
                if *t >= 1. || !down {
                    (sole.step, sole.held) = (None, None);
                }
            } else if down && self.grounded > 0.5 {
                let held = *sole.held.get_or_insert(clip + sole.off);
                sole.off = held - clip;
                let far = sole.off.length();
                if far > slip && slow && !busy && far < slip * 4. {
                    sole.step = Some((0., sole.off));
                } else if far > slip * if slow { 2.4 } else { 1. } {
                    sole.off = sole
                        .off
                        .clamp_length_max(slip * if slow { 2.4 } else { 1. });
                    sole.held = Some(clip + sole.off);
                }
            } else {
                sole.held = None;
                sole.off *= 1. - away(0.07, dt);
            }
            let to = clip + sole.off;
            let h = ground(note.solid, a, to) * self.grounded;
            let tilt = {
                let d = 0.08 + 0.06 * size;
                let g = |v: Vec2| ground(note.solid, a, to + v);
                let normal = Vec3::new(
                    g(Vec2::X * -d) - g(Vec2::X * d),
                    2. * d,
                    g(Vec2::Y * -d) - g(Vec2::Y * d),
                );
                Quat::from_rotation_arc(Vec3::Y, normal.normalize())
            };
            let share = if down {
                self.grounded
            } else {
                self.grounded * 0.4
            };
            let turn = Quat::IDENTITY.slerp(tilt, share) * was[k].turn;
            ends.push((flat(to) + Vec3::Y * (was[k].at.y + h + up), turn));
        }
        // It comes down as far as its lowest foot needs.
        let mut low: f32 = 0.;
        for (leg, (end, _)) in legs.iter().zip(&ends) {
            let len: f32 = leg
                .windows(2)
                .map(|w| limbs[w[0]].at.distance(limbs[w[1]].at))
                .sum();
            let way = limbs[leg[0]].at - *end;
            let tall = ((len * 0.985).powi(2) - way.xz().length_squared())
                .max(0.)
                .sqrt();
            low = low.max(way.y - tall);
        }
        let low = low.min(0.35 * size);
        self.low += (low - self.low) * away(if low > self.low { 0.03 } else { 0.1 }, dt);
        for l in limbs.iter_mut() {
            l.at.y -= self.low;
        }
        for (leg, (end, turn)) in legs.iter().zip(ends) {
            bend(m, limbs, leg, end);
            let foot = *leg.last().unwrap();
            let by = turn * limbs[foot].turn.conjugate();
            twist(m, limbs, foot, by);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Pad, Part, Server, WORLD};

    /// Most metres that a foot may hang over the ground or sink into it.
    const HANGS: f32 = 0.04;

    /// Every foot of a body that stands on the hill or walks over it meets the ground.
    #[test]
    fn feet_find_the_slope() {
        let at = Vec2::new(162., -49.);
        let up = {
            let h = |d: Vec2| WORLD.stand(at + d, 40.) - WORLD.stand(at - d, 40.);
            Vec2::new(h(Vec2::X), h(Vec2::Y)).normalize()
        };
        for kind in [Beast::Wolf, Beast::Ogre, Beast::Bear, Beast::Zombie] {
            for (way, walks) in [
                (up, false),
                (up.perp(), false),
                (up, true),
                (up.perp(), true),
            ] {
                let part = Part {
                    name: "One".into(),
                    at,
                    dir: way,
                    human: 0,
                    kit: vec![],
                    runes: 0,
                    skills: Default::default(),
                };
                let mut s = Server::open_to(&[part], 1);
                s.become_beast(kind);
                let from = at - way * 2. * f32::from(u8::from(walks));
                let p = &mut s.stage().0[0];
                (p.at, p.lift, p.dir) = (from, WORLD.stand(from, 40.), way);
                let mut all = Bearings::default();
                let (mut hangs, mut sinks, mut flat_feet): (f32, f32, f32) = (0., 0., 0.);
                let mut edges = 0;
                for t in 0..100 {
                    let me = s.snapshot().actors[0].at;
                    s.play_step([Pad {
                        aim: me + way * 4.,
                        movement: if walks { way } else { Vec2::ZERO },
                        ..Pad::default()
                    }]);
                    let now = s.snapshot();
                    let (a, f) = (&now.actors[0], &now.play.as_ref().unwrap().fighters[0]);
                    let m = kind.model();
                    let clip = f.limbs(a);
                    let mut limbs = clip.clone();
                    all.heed(now, a.at);
                    all.carry(0, f, a, t as f32 / 60., &mut limbs);
                    if t < 40 {
                        continue;
                    }
                    for leg in &legs(m) {
                        let foot = *leg.last().unwrap();
                        // The side of a stone is an edge, as in `ground`, and no slope to stand on.
                        let place = limbs[foot].at.xz();
                        let rise = WORLD.floor(place, a.lift + 2.) - a.lift;
                        if rise.abs() > 0.12 + STEEP * place.distance(a.at) {
                            edges += 1;
                            continue;
                        }
                        let over = |l: &Limb| l.at.y + a.lift - WORLD.floor(l.at.xz(), a.lift + 2.);
                        // What the clip itself lifts a foot by is no gap.
                        let gap = over(&limbs[foot]) - clip[foot].at.y;
                        if clip[foot].at.y < m.joints[foot].rest.y + 0.01 {
                            hangs = hangs.max(gap);
                            flat_feet = flat_feet.max(over(&clip[foot]) - clip[foot].at.y);
                        }
                        sinks = sinks.min(gap);
                    }
                }
                let name = kind.name();
                println!(
                    "{name} walks {walks}: hangs {hangs:.3}, sinks {sinks:.3}, before {flat_feet:.3}, {edges} over edges"
                );
                assert!(edges < 12, "{name} meets {edges} edges on a plain hill");
                assert!(
                    hangs < HANGS,
                    "{name} hangs {hangs} over the hill, walks {walks}"
                );
                assert!(
                    sinks > -HANGS,
                    "{name} sinks {sinks} into the hill, walks {walks}"
                );
            }
        }
    }
    /// Whoever is dead lies on the hill, not in it, and does not get back on its feet.
    #[test]
    fn the_dead_lie_on_the_slope() {
        let at = Vec2::new(162., -49.);
        for kind in [
            Beast::Spider,
            Beast::Bear,
            Beast::Goblin,
            Beast::Scorpion,
            Beast::Zombie,
            Beast::Crocodile,
            Beast::Imp,
            Beast::Ogre,
            Beast::Wolf,
            Beast::Ghost,
            Beast::Vampire,
            Beast::Werewolf,
            Beast::Horse,
            Beast::Donkey,
            Beast::Camel,
            Beast::Ibex,
            Beast::Unicorn,
            Beast::Bull,
            Beast::Cow,
            Beast::Stag,
            Beast::Sheep,
            Beast::Goat,
            Beast::Chicken,
            Beast::Owl,
            Beast::Parrot,
            Beast::Pigeon,
            Beast::Raven,
            Beast::Crab,
            Beast::Troll,
            Beast::SpiderQueen,
            Beast::Dracula,
            Beast::Dragon,
        ] {
            let part = Part {
                name: "One".into(),
                at,
                dir: Vec2::X,
                human: 0,
                kit: vec![],
                runes: 0,
                skills: Default::default(),
            };
            let mut s = Server::open_to(&[part], 1);
            s.become_beast(kind);
            let p = &mut s.stage().0[0];
            (p.at, p.lift, p.hp) = (at, WORLD.stand(at, 40.), 0.);
            if kind == Beast::Zombie {
                // Burned bones do not rise again.
                p.heat = 1.;
            }
            let mut all = Bearings::default();
            let m = kind.model();
            let mut lies = 0;
            // Until the last picture of its fall, and somewhat longer.
            let still = (m.length(Clip::Falling) / DT) as u32 + 1;
            for t in 0..still + 60 {
                s.play_step([Pad::default()]);
                let now = s.snapshot();
                let (a, f) = (&now.actors[0], &now.play.as_ref().unwrap().fighters[0]);
                let mut limbs = f.limbs(a);
                all.heed(now, a.at);
                all.carry(0, f, a, t as f32 / 60., &mut limbs);
                all.drop_dead(0, f, a, &mut limbs);
                if a.hp > 0. || f.doll.is_none() || f.down_ticks < still {
                    continue;
                }
                lies += 1;
                let over = |l: &Limb| l.at.y + a.lift - WORLD.floor(l.at.xz(), a.lift + 2.);
                let low = limbs.iter().map(over).fold(9., f32::min);
                let (hips, head) = (over(&limbs[0]), over(&limbs[m.top.0]));
                assert!(low > -0.12, "{} lies {low} in the hill", kind.name());
                // A spider lies on its back, high on its abdomen. A scorpion has no neck: all of it sinks.
                let over = (limbs[0].turn * Vec3::Y).y < 0.;
                let share = if m.top.0 == 0 { 0.95 } else { 0.6 };
                assert!(
                    over || head.min(hips) < share * m.joints[m.top.0].rest.y,
                    "{} holds its head at {head}, its hips at {hips}",
                    kind.name()
                );
            }
            assert!(lies > 20, "{} lay for {lies} ticks", kind.name());
        }
    }
    /// The same for a mob that stands like people and has no clips.
    #[test]
    fn bones_find_the_slope() {
        let at = Vec2::new(162., -49.);
        let h = |d: Vec2| WORLD.stand(at + d, 40.) - WORLD.stand(at - d, 40.);
        let up = Vec2::new(h(Vec2::X), h(Vec2::Y)).normalize();
        for (way, walks) in [
            (up, false),
            (up.perp(), false),
            (up, true),
            (up.perp(), true),
        ] {
            let part = Part {
                name: "One".into(),
                at,
                dir: way,
                human: 0,
                kit: vec![],
                runes: 0,
                skills: Default::default(),
            };
            let mut s = Server::open_to(&[part], 1);
            s.become_beast(Beast::Skeleton);
            let from = at - way * 2. * f32::from(u8::from(walks));
            let p = &mut s.stage().0[0];
            (p.at, p.lift, p.dir) = (from, WORLD.stand(from, 40.), way);
            let mut all = Bearings::default();
            let (mut hangs, mut sinks, mut before): (f32, f32, f32) = (0., 0., 0.);
            for t in 0..100 {
                let me = s.snapshot().actors[0].at;
                s.play_step([Pad {
                    aim: me + way * 4.,
                    movement: if walks { way } else { Vec2::ZERO },
                    ..Pad::default()
                }]);
                let now = s.snapshot();
                let (a, f) = (&now.actors[0], &now.play.as_ref().unwrap().fighters[0]);
                all.heed(now, a.at);
                let was = f.joints(a, now.tick);
                let j = all.bones(0, f, a, t as f32 / 60., &was);
                if t < 40 {
                    continue;
                }
                for foot in [7, 13] {
                    let over = |q: Vec3| q.y + a.lift - WORLD.floor(q.xz(), a.lift + 2.);
                    let gap = over(j[foot]) - was[foot].y;
                    (hangs, sinks) = (hangs.max(gap), sinks.min(gap));
                    before = before.max((over(was[foot]) - was[foot].y).abs());
                }
            }
            println!("bones walk {walks}: hangs {hangs:.3}, sinks {sinks:.3}, before {before:.3}");
            assert!(
                hangs < HANGS && sinks > -HANGS,
                "{hangs} {sinks}, walks {walks}"
            );
        }
    }
}
