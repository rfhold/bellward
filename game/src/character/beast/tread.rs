//! How a boss sets its feet, for the eye alone. Its clips only walk ahead. Here every swing of a foot
//! is turned into the way in which the body really passes over that foot: ahead, back, aside, round.
//! Over its feet the body has weight: it leans as it sets off and stops, and shifts to the standing leg.
use crate::sim::{
    Actor, Fighter,
    beasts::{Beast, Build, Clip, Limb, Model, Place},
};
use glam::{Quat, Vec2, Vec3, Vec3Swizzles};
use std::{f32::consts::PI, sync::LazyLock};

use super::carriage::{Spring, away, bend, flat, smooth, twist};

struct Leg {
    joints: Vec<usize>,
    /// The sole from the last joint.
    sole: Vec3,
    /// Middle of its swing, to the front and to the left.
    rest: Vec2,
    /// Where it stands at ease.
    home: Vec2,
    /// Legs of the same half step together.
    half: bool,
    /// Height of the sole when it stands.
    floor: f32,
}
/// Ends of the queen's legs 2 to 4 on the left. Her first ones feel ahead and carry nothing.
const TOES: [Vec3; 3] = [
    Vec3::new(2.328, 0., 1.2),
    Vec3::new(2.328, 0., -0.432),
    Vec3::new(1.776, 0., -2.064),
];
static LEGS: LazyLock<Vec<Vec<Leg>>> = LazyLock::new(|| {
    (Beast::ALL.iter())
        .map(|kind| {
            if kind.strong() {
                legs(kind.model())
            } else {
                vec![]
            }
        })
        .collect()
});
fn legs(m: &Model) -> Vec<Leg> {
    let foot = |j: usize| {
        let name = m.joints[j].name.as_str();
        ["Foot", "ForeFoot"].iter().any(|n| {
            (name.strip_prefix(n))
                .is_some_and(|end| matches!(end.trim_start_matches(['2', '3', '4']), ".L" | ".R"))
        })
    };
    let root = |j: usize| {
        let name = m.joints[j].name.as_str();
        ["Thigh", "Upper.", "Coxa"]
            .iter()
            .any(|n| name.starts_with(n))
    };
    let steps: Vec<Vec<Limb>> = (0..24)
        .map(|i| {
            let time = m.length(Clip::Walking) * i as f32 / 24.;
            m.limbs(&m.sample(Clip::Walking, time), Vec3::ZERO, Quat::IDENTITY)
        })
        .collect();
    let still = m.limbs(&m.sample(Clip::Standing, 0.), Vec3::ZERO, Quat::IDENTITY);
    (0..m.joints.len())
        .filter(|&j| foot(j))
        .filter_map(|j| {
            let mut joints = vec![j];
            while !root(joints[0]) {
                joints.insert(0, m.joints[joints[0]].parent?);
            }
            let name = &m.joints[j].name;
            let sole = if m.build == Build::ManyLegs {
                let pair = name.as_bytes()[4] - b'2';
                let side = if name.ends_with('L') { 1. } else { -1. };
                TOES[pair as usize] * Vec3::new(side, 1., 1.) - m.joints[j].rest
            } else {
                Vec3::ZERO
            };
            let all = steps.iter().map(|limbs| limbs[j].point(sole));
            let low = all.clone().reduce(Vec3::min)?;
            let high = all.reduce(Vec3::max)?;
            let mid = (low + high) * 0.5;
            let home = still[j].point(sole);
            let pair = match name.as_bytes()[4] {
                n @ b'2'..=b'4' => n - b'2',
                _ => u8::from(name.starts_with("Fore")),
            };
            let half = (pair % 2 == 0) == name.ends_with('L');
            Some(Leg {
                joints,
                sole,
                rest: Vec2::new(mid.z, mid.x),
                home: Vec2::new(home.z, home.x),
                half,
                floor: home.y,
            })
        })
        .collect()
}

/// How a body takes its own weight.
struct Heft {
    /// Radians that it leans at a change of pace by its whole walking speed.
    lean: f32,
    /// Seconds in which it takes up a new pace.
    lag: f32,
    /// How quick and how little damped it swings.
    swing: [f32; 2],
    /// Share of the way to the standing feet that the hips go over them in a step on the spot.
    shift: f32,
    /// Metres that the hips wander while it stands.
    idle: f32,
}
fn heft(kind: Beast, size: f32) -> Heft {
    let (lean, lag, swing, shift, idle) = match kind {
        Beast::Troll => (0.2, 0.42, [5.5, 0.42], 0.42, 0.03),
        Beast::Dracula => (0.11, 0.16, [12., 0.7], 0.25, 0.008),
        Beast::SpiderQueen => (0.07, 0.2, [13., 0.45], 0., 0.012),
        _ => (0.06, 0.5, [5., 0.5], 0.3, 0.014),
    };
    Heft {
        lean,
        lag,
        swing,
        shift,
        idle: idle * size,
    }
}

/// A foot while the body stands or turns on the spot.
#[derive(Clone, Copy, Default)]
struct Plant {
    /// Where it stands in the world.
    at: Vec2,
    /// Share of its step, and where that began.
    step: Option<(f32, Vec2)>,
}
#[derive(Default)]
pub(super) struct Tread {
    dir: Vec2,
    /// Radians a second to the left.
    turn: f32,
    /// What each swing has more than one straight ahead, to the front and to the left.
    more: [Vec2; 8],
    /// Radians that the hips point to the left of the breast.
    hips: f32,
    back: bool,
    plants: [Plant; 8],
    /// The half that stepped last. The other one goes first.
    last: bool,
    /// Share by which the feet follow `plants` and not the clip.
    planted: f32,
    /// The way it faced a moment ago.
    late: Vec2,
    low: f32,
    /// A slower copy of its own pace, to the front and to the left.
    pace: Vec2,
    lean: [Spring; 2],
    /// Metres that the hips are off their place: ahead, to the left, up.
    shift: [Spring; 3],
    /// Share by which it stands at ease, and for how long it has lived.
    ease: f32,
    age: f32,
}
impl Tread {
    pub fn carry(&mut self, f: &Fighter, a: &Actor, dt: f32, known: bool, limbs: &mut [Limb]) {
        let b = f.beast.as_ref().unwrap();
        let m = b.model();
        let legs = &LEGS[b.kind as usize];
        if !known || self.dir == Vec2::ZERO {
            *self = Self {
                dir: a.dir,
                late: a.dir,
                ..Self::default()
            };
        }
        let left = -a.dir.perp();
        let local = |v: Vec2| Vec2::new(v.dot(a.dir), v.dot(left));
        let world = |v: Vec2| a.dir * v.x + left * v.y;
        // Radians by which `a.dir` lies to the left of that way.
        let past = |dir: Vec2| -local(dir).y.atan2(local(dir).x);
        if dt > 1e-4 {
            self.turn += (past(self.dir) / dt - self.turn) * away(0.05, dt);
        }
        self.dir = a.dir;

        // The same pace by which `settle` runs the clip.
        let feet = m.reach[1].abs().max(m.radius);
        let speed = a.locomotion.length();
        let pace = speed.max(self.turn.abs() * feet * 0.6);
        let free = b.act.is_none() && b.place == Place::Ground && f.depth < 0.05;
        let calm = m.walk.speed;
        let goes = if free {
            smooth((pace - 0.06 * calm) / (0.5 * calm))
        } else {
            0.
        };
        let to = local(a.locomotion.normalize_or_zero());

        // The hips go along with the way it takes, the breast stays with whom it faces.
        let lag = match m.build {
            Build::Dragon => 0.26,
            _ => 0.07 + 0.05 * m.shoulder,
        };
        self.late = (self.late + (a.dir - self.late) * away(lag, dt)).normalize_or(a.dir);
        let behind = past(self.late).clamp(-0.8, 0.8) * if free { 1. } else { 0. };
        let way = to.y.atan2(to.x);
        if speed > 0.1 * calm {
            self.back = way.abs() > if self.back { 1.4 } else { 1.75 };
        }
        let way = if self.back {
            way - PI * way.signum()
        } else {
            way
        };
        let share = match m.build {
            Build::Upright => 0.5,
            Build::Dragon => 0.22,
            _ => 0.,
        };
        let moving = goes * (speed / pace.max(0.01));
        let goal = way * share * moving - if share > 0. { behind * 0.5 } else { 0. };
        self.hips += (goal - self.hips) * away(0.13, dt);

        // Where each foot goes, before anything else turns.
        let mut ends = vec![];
        let hips = Vec2::from_angle(self.hips);
        for (leg, more) in legs.iter().zip(&mut self.more) {
            let foot = limbs[*leg.joints.last().unwrap()];
            let sole = foot.point(leg.sole);
            let is = local(sole.xz() - a.at);
            let rest = hips.rotate(Vec2::new(leg.rest.x, is.y));
            let over = to * speed + Vec2::new(-rest.y, rest.x) * self.turn;
            let goal = (over / pace.max(0.01)).clamp_length_max(1.5) - Vec2::X;
            *more += (goal * goes - *more) * away(0.08, dt);
            let mut new = rest + (Vec2::X + *more) * (is.x - leg.rest.x);
            if m.build == Build::ManyLegs {
                // Going back, the swings of two neighbours run toward each other.
                let back = (-1. - more.x).clamp(0., 1.) * (speed / m.run.speed).min(1.);
                new.x += leg.home.x.clamp(-1., 1.) * back * 0.35 * m.shoulder;
            }
            let turn = Quat::from_rotation_y(self.hips) * foot.turn;
            let at = flat(a.at + world(new)) + Vec3::Y * sole.y - turn * leg.sole;
            ends.push(Limb { at, turn });
        }

        // On the spot the feet stay, and step after the body one half at a time.
        let slow = free && speed < 0.3 * calm;
        let size = m.shoulder;
        let turns = self.turn.abs() > 0.15;
        if self.planted < 0.01 {
            for (plant, end) in self.plants.iter_mut().zip(ends.iter().zip(legs)) {
                let sole = end.0.point(end.1.sole);
                *plant = Plant {
                    at: sole.xz(),
                    step: None,
                };
            }
        }
        let time = (0.2 + 0.07 * size) / (1. + self.turn.abs() * 0.45);
        let mut settled = true;
        let mut lands = 0.;
        for k in 0..legs.len() {
            let home = a.at + world(hips.rotate(legs[k].home));
            let mine = legs[k].half;
            let most = size * if turns { 0.1 } else { 0.03 };
            let far = |j: usize| {
                let home = a.at + world(hips.rotate(legs[j].home));
                self.plants[j].at.distance(home)
            };
            let mut others = (0..legs.len()).filter(|&j| legs[j].half != mine);
            let waits =
                others.any(|j| self.plants[j].step.is_some() || self.last == mine && far(j) > most);
            // Those of one half set off together.
            let along = (0..legs.len())
                .any(|j| legs[j].half == mine && self.plants[j].step.is_some_and(|(t, _)| t < 0.3));
            let goes = along
                || slow && !waits && (0..legs.len()).any(|j| legs[j].half == mine && far(j) > most);
            let far = far(k);
            let plant = &mut self.plants[k];
            // It lands ahead of its place, so that the body turns over it.
            let round = world(local(home - a.at).perp()) * self.turn;
            let wide = legs[k].home.length();
            let to = home + (round * time * 0.5).clamp_length_max((0.3 * size).max(0.35 * wide));
            let mut up = 0.;
            if let Some((t, from)) = &mut plant.step {
                *t += dt / time;
                plant.at = from.lerp(to, smooth(*t));
                up = (PI * t.min(1.)).sin()
                    * (0.06 * size + 0.12 * from.distance(to)).min(0.2 * size);
                if *t >= 1. {
                    plant.step = None;
                    lands += 1. / legs.len() as f32;
                }
            } else if goes {
                plant.step = Some((0., plant.at));
                self.last = mine;
            }
            settled &= plant.step.is_none() && far < most;
            // In a turn too fast for its steps it drags a foot rather than cross its legs.
            let tight = (0.5 * size).max(0.4 * wide);
            plant.at = home + (plant.at - home).clamp_length_max(tight);
            let end = &mut ends[k];
            let sole = end.point(legs[k].sole);
            let stands = flat(plant.at) + Vec3::Y * (legs[k].floor + up);
            end.at += (stands - sole) * self.planted;
        }
        let goal = f32::from(u8::from(slow && (turns || !settled)));
        self.planted += (goal - self.planted) * away(if slow { 0.03 } else { 0.06 }, dt);

        let base = flat(a.at);
        let turn = Quat::from_rotation_y(self.hips);
        for l in limbs.iter_mut() {
            l.at = base + turn * (l.at - base);
            l.turn = (turn * l.turn).normalize();
        }
        let named = |name: &str| m.joints.iter().position(|j| j.name == name);
        let trunk: Vec<usize> = ["Spine", "Chest"].into_iter().filter_map(named).collect();
        for &j in &trunk {
            twist(
                m,
                limbs,
                j,
                Quat::from_rotation_y(-self.hips / trunk.len() as f32),
            );
        }
        for &j in &m.neck {
            let q = Quat::from_rotation_y(behind * 0.35 / m.neck.len() as f32);
            twist(m, limbs, j, q);
        }
        for name in ["Tail", "Tail2", "Tail3", "Abdomen"] {
            if let Some(j) = named(name) {
                twist(m, limbs, j, Quat::from_rotation_y(-behind * 0.3));
            }
        }

        // The weight: over the legs that stand, down as a foot lands, and late at every change of pace.
        let heft = heft(b.kind, size);
        let is = local(a.locomotion);
        let push = is - self.pace;
        // As it stops, its weight goes on ahead for a moment.
        let on = if push.dot(self.pace) < 0. { -0.7 } else { 1. };
        self.pace += push * away(heft.lag, dt);
        let most = if free { heft.lean } else { 0. };
        let push = (push * on / calm).clamp_length_max(1.4) * most;
        let [quick, damp] = heft.swing;
        self.lean[0].step(push.x, quick, damp, dt);
        self.lean[1].step(push.y, quick, damp, dt);
        self.age += dt;
        let eases = f32::from(u8::from(slow && settled));
        self.ease += (eases - self.ease) * away(0.5, dt);
        let wave = |rate: f32, from: f32| (self.age * rate + from).sin();
        let idle = Vec2::new(wave(0.53, 1.), wave(0.37, 0.) + 0.5 * wave(0.83, 2.));
        let mut over = idle * heft.idle * self.ease;
        if self.plants[..legs.len()].iter().any(|p| p.step.is_some()) {
            let stands = (legs.iter().zip(&self.plants)).filter(|(_, p)| p.step.is_none());
            let (sum, n) = stands.fold((Vec2::ZERO, 0.), |(s, n), (l, _)| (s + l.home, n + 1.));
            let all = legs.iter().map(|l| l.home).sum::<Vec2>() / legs.len() as f32;
            over += (sum / f32::max(n, 1.) - all) * heft.shift * self.planted;
        }
        self.shift[2].speed -= lands * self.planted * heft.shift * 0.9 * size;
        self.shift[0].step(over.x, quick * 1.5, 0.7, dt);
        self.shift[1].step(over.y, quick * 1.5, 0.7, dt);
        self.shift[2].step(0., quick * 1.8, 0.5, dt);
        let [ahead, aside, up] = self.shift.map(|s| s.at);
        let off = world(Vec2::new(ahead, aside));
        let off = flat(off) + Vec3::Y * up.min(0.);
        for l in limbs.iter_mut() {
            l.at += off;
        }
        let tips = |x: f32, y: f32| {
            let axis = flat(left) * x - flat(a.dir) * y;
            Quat::from_scaled_axis(axis)
        };
        let [x, y] = self.lean.map(|l| l.at);
        if let (Build::Upright, Some(spine), Some(chest)) =
            (m.build, named("Spine"), named("Chest"))
        {
            twist(m, limbs, spine, tips(x * 0.6, y * 0.6));
            twist(m, limbs, chest, tips(x * 0.4, y * 0.4));
        } else if let Some(hips) = named("Hips") {
            twist(m, limbs, hips, tips(x, y));
        }
        // The eyes stay level and on whom it faces.
        for &j in &m.neck {
            let n = m.neck.len() as f32;
            twist(m, limbs, j, tips(-x * 0.7 / n, -y * 0.7 / n));
        }

        // The long legs swing from the hip as a whole, so that the last piece stays in line.
        if m.build == Build::ManyLegs {
            for (leg, end) in legs.iter().zip(&mut ends) {
                let (root, foot) = (leg.joints[0], *leg.joints.last().unwrap());
                let sole = end.point(leg.sole);
                let was = flat((limbs[foot].point(leg.sole) - limbs[root].at).xz());
                let is = flat((sole - limbs[root].at).xz());
                let swing =
                    Quat::from_rotation_arc(was.normalize_or(Vec3::X), is.normalize_or(Vec3::X));
                twist(m, limbs, root, swing);
                let turn = limbs[foot].turn;
                *end = Limb {
                    at: sole - turn * leg.sole,
                    turn,
                };
            }
        }

        // It comes down where a leg would be too short, but not for what the clip does by itself.
        let much = (self.hips.abs() * 2. + self.more[0].length() + self.planted).min(1.);
        let weight = off.length() / (0.01 * size) + (x.abs() + y.abs()) / 0.01;
        let much = (much + weight).min(1.);
        let mut low: f32 = 0.;
        for (leg, end) in legs.iter().zip(&ends) {
            let j = &leg.joints;
            let len: f32 = j
                .windows(2)
                .map(|w| limbs[w[0]].at.distance(limbs[w[1]].at))
                .sum();
            let way = limbs[j[0]].at - end.at;
            let tall = ((len * 0.99).powi(2) - way.xz().length_squared())
                .max(0.)
                .sqrt();
            low = low.max(way.y - tall);
        }
        let low = low.min(0.15 * m.shoulder) * much;
        self.low += (low - self.low) * away(0.05, dt);
        for l in limbs.iter_mut() {
            l.at.y -= self.low;
        }
        if much < 0.001 && self.low < 0.001 {
            return;
        }
        for (leg, end) in legs.iter().zip(ends) {
            bend(m, limbs, &leg.joints, end.at);
            let foot = *leg.joints.last().unwrap();
            twist(m, limbs, foot, end.turn * limbs[foot].turn.conjugate());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        character::beast::carriage::Bearings,
        sim::{DT, Part, Server},
    };

    /// Share of its way that a foot on the ground may slip more than in the plain walk ahead.
    const SLIPS: f32 = 0.12;

    /// Metres that the feet on the ground slip for each metre of the body's steps, and the most
    /// that one of them misses its height by. `aside` turns the way from where it looks, and `turn`
    /// is in radians a second.
    fn slip(kind: Beast, speed: f32, aside: f32, turn: f32) -> f32 {
        let part = Part {
            name: "One".into(),
            at: Vec2::ZERO,
            dir: Vec2::Y,
            human: 0,
            kit: vec![],
            runes: 0,
            skills: Default::default(),
        };
        let mut s = Server::open_to(&[part], 1);
        s.become_beast(kind);
        let now = s.snapshot();
        let mut a = now.actors[0].clone();
        let mut f = now.play.as_ref().unwrap().fighters[0].clone();
        let mut all = Bearings::default();
        all.heed(now, a.at);
        let m = kind.model();
        let legs = &LEGS[kind as usize];
        let feet = m.reach[1].abs().max(m.radius) * 0.6;
        let pace = speed.max(turn.abs() * feet);
        let mut soles: Vec<Vec<Vec3>> = vec![vec![]; legs.len()];
        for t in 0..300 {
            a.dir = Vec2::from_angle(-turn * DT).rotate(a.dir);
            a.locomotion = Vec2::from_angle(-aside).rotate(a.dir) * speed;
            a.speed = speed / 4.3;
            a.at += a.locomotion * DT;
            f.beast.as_mut().unwrap().settle(&a, turn * DT, 0., false);
            let mut limbs = f.limbs(&a);
            all.carry(0, &f, &a, t as f32 * DT, &mut limbs);
            if t > 100 {
                for (leg, line) in legs.iter().zip(&mut soles) {
                    line.push(limbs[*leg.joints.last().unwrap()].point(leg.sole));
                }
            }
        }
        // Beside each other on one side, and across: none comes near the place of another.
        let homes = |i: usize, j: usize| legs[i].home.distance(legs[j].home);
        for i in 0..legs.len() {
            for j in i + 1..legs.len() {
                let near = (soles[i].iter().zip(&soles[j]))
                    .map(|(p, q)| p.xz().distance(q.xz()))
                    .fold(f32::MAX, f32::min);
                assert!(
                    m.build != Build::ManyLegs || near > 0.2 * homes(i, j),
                    "{} crosses feet {i} and {j} at speed {speed:.1} aside {aside:.1} turn {turn:.1}: {near:.2}",
                    kind.name()
                );
            }
        }
        let (mut way, mut n) = (0., 0.);
        for (leg, line) in legs.iter().zip(&soles) {
            let low = leg.floor;
            let dip = low - line.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            if dip > 0.02 * m.shoulder {
                println!(
                    "DIP {} speed {speed:.1} aside {aside:.1} turn {turn:.1}: {dip:.3}",
                    kind.name()
                );
            }
            for w in line
                .windows(2)
                .filter(|w| w[0].y.max(w[1].y) < low + 0.02 * m.shoulder)
            {
                way += w[0].xz().distance(w[1].xz());
                n += pace * DT;
            }
        }
        way / f32::max(n, 1e-4)
    }
    /// Metres a second by which a foot passes over the ground when the body turns on the spot.
    fn swept(kind: Beast, turn: f32) -> f32 {
        let m = kind.model();
        let feet = m.reach[1].abs().max(m.radius) * 0.6;
        let legs = &LEGS[kind as usize];
        let far = legs.iter().map(|leg| leg.home.length()).sum::<f32>() / legs.len() as f32;
        slip(kind, 0., 0., turn) * feet / far
    }

    /// A boss may go back, aside and round whom it looks at, and its feet stay where they stand.
    #[test]
    fn feet_of_bosses_stay_where_they_stand() {
        let mut bad = vec![];
        for kind in [
            Beast::Troll,
            Beast::SpiderQueen,
            Beast::Dracula,
            Beast::Dragon,
        ] {
            let m = kind.model();
            assert!(!LEGS[kind as usize].is_empty());
            for (pace, speed) in [("walks", m.walk.speed), ("runs", m.run.speed)] {
                let plain = slip(kind, speed, 0., 0.);
                print!("SLIP {} {pace} ahead {plain:.2}", kind.name());
                for (name, aside, turn) in [
                    ("ahead left", PI * 0.25, 0.),
                    ("left", PI * 0.5, 0.),
                    ("right", -PI * 0.5, 0.),
                    ("back", PI, 0.),
                    ("back right", -PI * 0.75, 0.),
                    ("round", PI * 0.5, -speed / 4.),
                ] {
                    let more = slip(kind, speed, aside, turn);
                    print!(", {name} {more:.2}");
                    if more > plain + SLIPS {
                        bad.push(format!(
                            "{} {pace} {name}: {more:.2}, ahead {plain:.2}",
                            kind.name()
                        ));
                    }
                }
                println!();
            }
            for turn in [0.5, 1.2, -2.4] {
                let more = swept(kind, turn);
                println!("SLIP {} turns at {turn}: {more:.2}", kind.name());
                if more > SLIPS {
                    bad.push(format!("{} turns at {turn}: {more:.2}", kind.name()));
                }
            }
        }
        assert!(bad.is_empty(), "feet slip: {bad:#?}");
    }
}
