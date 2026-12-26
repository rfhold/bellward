//! What the body of an animal does: which clips move it, and how they pass into each other.
use super::{
    Beast,
    mind::Mind,
    model::{Clip, Limb, Model, Pose, middle},
    moves::{Button, MOST_MOVES},
};
use crate::{
    draw::pos,
    sim::{Actor, DT},
};
use glam::{Quat, Vec2, Vec3};

/// What an animal is busy with, for the brain, for scripts and for the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Doing {
    #[default]
    Standing,
    Eating,
    Walking,
    /// It has noticed somebody.
    Watching,
    Fleeing,
    Fighting,
    Down,
}
impl Doing {
    pub fn name(self) -> &'static str {
        match self {
            Self::Standing => "standing",
            Self::Eating => "eating",
            Self::Walking => "walking",
            Self::Watching => "watching",
            Self::Fleeing => "fleeing",
            Self::Fighting => "fighting",
            Self::Down => "down",
        }
    }
}
/// A clip that plays over everything else: once, or round for as long as the key is down.
#[derive(Clone, Copy, Debug)]
pub struct Act {
    pub clip: Clip,
    /// Seconds into the clip.
    pub time: f32,
    /// The move in the table of its kind, and whether its key is still down.
    pub number: Option<usize>,
    pub held: bool,
}
/// Seconds in which one way of moving passes into another.
const BLEND: f32 = 0.16;
const BOW: f32 = 0.45;
/// How much faster than the clip an animal gets up.
const RISE: f32 = 1.5;
/// Share of getting up after which it can run again.
const UP: f32 = 0.62;
/// Seconds between a leap or a blow and the next one.
const REST: f32 = 0.35;
/// How far the neck turns to the side.
const LOOK: f32 = 1.25;
/// Share of the shoulder height that sinks into deep water.
const FLOAT: f32 = 0.6;

#[derive(Clone, Debug)]
pub struct Animal {
    pub kind: Beast,
    pub doing: Doing,
    /// Wants to eat, and how far the head is down.
    pub eating: bool,
    bowed: f32,
    /// Seconds for the clips of standing and eating. No two animals begin alike.
    idle: f32,
    /// Share of a round of steps, share of moving and share of running.
    cycle: f32,
    going: f32,
    running: f32,
    pub act: Option<Act>,
    /// Ticks until the next leap or blow, and until each move of the table can be done again.
    pub rest: u32,
    pub(super) rests: [u32; MOST_MOVES],
    /// The key that was down in the last tick.
    pub(super) down: Option<Button>,
    /// Seconds since it was hurt.
    hurt: Option<f32>,
    /// Where it looks, against the way of the body, and where it wants to.
    look: f32,
    pub glance: f32,
    /// It lies on the other side than in the clips.
    mirror: bool,
    /// The pose it was in before, how long that takes to fade, and how long it has.
    from: Option<(Vec<Limb>, f32, f32)>,
    /// The pose in the ice, against the place of the body.
    ice: Option<Vec<Limb>>,
    /// 1 as long as the body is there, down to 0 as it goes.
    pub left: f32,
    /// Limbs between two ticks. Only in pictures.
    pub(crate) shown: Option<Vec<Limb>>,
    /// Seconds since it died.
    pub(crate) dead: f32,
    /// Where it first stood.
    pub(crate) born: Vec2,
    /// The brain of a wild one. Without it somebody presses the keys.
    pub(crate) mind: Option<Mind>,
    /// See `Beast::asleep`.
    pub(crate) asleep: bool,
}
fn towards(now: f32, goal: f32, step: f32) -> f32 {
    now + (goal - now).clamp(-step, step)
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub(crate) fn yaw(dir: Vec2) -> Quat {
    Quat::from_rotation_y(dir.x.atan2(dir.y))
}
impl Animal {
    /// `salt` tells animals of a herd apart.
    pub fn new(kind: Beast, salt: usize) -> Self {
        let own = |k: usize| crate::draw::rand(salt * 7 + k);
        Self {
            kind,
            doing: Doing::Standing,
            eating: false,
            bowed: 0.,
            idle: own(1) * 9.,
            cycle: own(2),
            going: 0.,
            running: 0.,
            act: None,
            rest: 0,
            rests: [0; MOST_MOVES],
            down: None,
            hurt: None,
            look: 0.,
            glance: 0.,
            mirror: false,
            from: None,
            ice: None,
            left: 1.,
            shown: None,
            dead: 0.,
            born: Vec2::ZERO,
            mind: None,
            asleep: false,
        }
    }
    pub fn model(&self) -> &'static Model {
        self.kind.model()
    }
    fn playing(&self, clip: Clip) -> Option<f32> {
        self.act.filter(|a| a.clip == clip).map(|a| a.time)
    }
    /// Neither getting up nor in the middle of a leap or a blow.
    pub fn free(&self) -> bool {
        self.act.is_none()
            || self
                .playing(Clip::Rising)
                .is_some_and(|t| t > UP * self.model().length(Clip::Rising))
    }
    pub fn leaping(&self) -> bool {
        self.playing(Clip::Leaping).is_some()
    }
    /// No foot on the ground.
    pub fn aloft(&self) -> bool {
        self.act.is_some_and(|a| {
            let [up, down] = self.model().air(a.clip);
            up < down && (up..=down).contains(&a.time)
        })
    }
    pub fn begin(&mut self, clip: Clip) {
        self.act = Some(Act {
            clip,
            time: 0.,
            number: None,
            held: false,
        });
        self.eating = false;
    }
    /// Begin the move with this number in the table.
    pub(super) fn start(&mut self, number: usize) {
        self.begin(self.kind.row().moves[number].clip);
        let act = self.act.as_mut().unwrap();
        (act.number, act.held) = (Some(number), true);
    }
    pub fn hurts(&mut self) {
        if self.hurt.is_none_or(|t| t > 0.2) {
            self.hurt = Some(0.);
        }
    }
    /// A tick of the body, after it has moved. `turned` is how far it has turned in it.
    pub(crate) fn settle(&mut self, p: &Actor, turned: f32) {
        let m = self.model();
        self.rest = self.rest.saturating_sub(1);
        self.idle += DT;
        self.bowed = towards(self.bowed, f32::from(u8::from(self.eating)), DT / BOW);
        // Turning on the spot takes steps too.
        let feet = m.reach[1].abs().max(m.radius);
        let speed = (p.speed * crate::sim::motion::WALK).max(turned.abs() / DT * feet * 0.6);
        let calm = m.walk.speed;
        let going = smooth((speed - 0.06 * calm) / (0.5 * calm));
        self.going = towards(self.going, going, DT / BLEND);
        let limit = calm * if self.running > 0.5 { 1.5 } else { 1.8 };
        let running = f32::from(u8::from(speed > limit));
        self.running = towards(self.running, running, DT / BLEND);
        let stride = m.walk.stride + (m.run.stride - m.walk.stride) * self.running;
        self.cycle = (self.cycle + speed * DT / stride).fract();
        if let Some(act) = &mut self.act {
            act.time += DT * if act.clip == Clip::Rising { RISE } else { 1. };
            if let Some([from, to]) = m.hold(act.clip).filter(|_| act.held)
                && act.time >= to
            {
                act.time -= to - from;
            }
            if act.time >= m.length(act.clip) {
                self.act = None;
                self.rest = (REST / DT) as u32;
            }
        }
        if let Some(t) = &mut self.hurt {
            *t += DT;
            self.hurt = Some(*t).filter(|t| *t < m.length(Clip::Hurt));
        }
        let goal = if self.act.is_some() || self.eating {
            0.
        } else {
            self.glance.clamp(-LOOK, LOOK)
        };
        self.look += (goal - self.look) * 0.11;
        if let Some((_, len, age)) = &mut self.from {
            *age += DT;
            if age >= len {
                self.from = None;
            }
        }
    }
    fn pose(&self) -> Pose {
        let m = self.model();
        let mut pose = m.round(Clip::Standing, self.idle);
        if self.bowed > 0. {
            pose = pose.mix(&m.round(Clip::Eating, self.idle), smooth(self.bowed));
        }
        if self.going > 0. {
            let step = |clip| m.sample(clip, self.cycle * m.length(clip));
            let steps = if self.running <= 0. {
                step(Clip::Walking)
            } else {
                step(Clip::Walking).mix(&step(Clip::Running), smooth(self.running))
            };
            pose = pose.mix(&steps, smooth(self.going));
        }
        if self.look.abs() > 0.01 {
            let part = Quat::from_rotation_y(self.look / m.neck.len() as f32);
            for &i in &m.neck {
                pose.turns[i] = (part * pose.turns[i]).normalize();
            }
        }
        if let Some(t) = self.hurt {
            let len = m.length(Clip::Hurt);
            let fade = smooth((len - t) / 0.15);
            let rest = m.sample(Clip::Hurt, 0.);
            pose = pose.plus(&rest, &m.sample(Clip::Hurt, t), fade);
        }
        if let Some(act) = self.act {
            let mut now = m.sample(act.clip, act.time);
            if self.mirror {
                now = m.mirror(&now);
            }
            let start = if act.clip == Clip::Rising {
                1.
            } else {
                act.time / 0.09
            };
            let end = (m.length(act.clip) - act.time) / 0.2;
            pose = pose.mix(&now, smooth(start.min(end)));
        }
        pose
    }
    /// Every joint of a body on its feet, or on the way there.
    pub(crate) fn limbs(&self, p: &Actor, depth: f32) -> Vec<Limb> {
        if let Some(ice) = &self.ice {
            let at = pos(p.at, 0.);
            return ice
                .iter()
                .map(|l| Limb {
                    at: l.at + at,
                    ..*l
                })
                .collect();
        }
        let m = self.model();
        let sunk = depth.min(m.shoulder * FLOAT);
        let live = m.limbs(&self.pose(), pos(p.at, -sunk), yaw(p.dir));
        match &self.from {
            Some((old, len, age)) => middle(old, &live, smooth(age / len)),
            None => live,
        }
    }
    /// Stop in this pose.
    pub(crate) fn freeze(&mut self, p: &Actor, depth: f32) {
        let at = pos(p.at, 0.);
        let limbs = self.limbs(p, depth).into_iter();
        self.ice = Some(limbs.map(|l| Limb { at: l.at - at, ..l }).collect());
        self.act = None;
    }
    pub(crate) fn thaw(&mut self, p: &Actor) {
        if let Some(ice) = self.ice.take() {
            let at = pos(p.at, 0.);
            let old = ice.into_iter().map(|l| Limb { at: l.at + at, ..l });
            self.from = Some((old.collect(), 0.3, 0.));
        }
    }
    /// The ragdoll has the body now.
    pub(crate) fn topple(&mut self) {
        (self.ice, self.from, self.act, self.hurt) = (None, None, None, None);
        (self.eating, self.look, self.going) = (false, 0., 0.);
        self.doing = Doing::Down;
    }
    /// Get up from where the ragdoll left the body. Gives the way it faces then.
    pub(crate) fn rise(&mut self, old: Vec<Limb>, was: Vec2) -> Vec2 {
        let m = self.model();
        let usual = m.usual(&old);
        let along = usual[2] - usual[0];
        let dir = Vec2::new(along.x, along.z).normalize_or(was);
        // Which side is up now, and which one in the clip.
        let lies = |limbs: &[Limb]| (limbs[0].turn * Vec3::X).y;
        let clip = m.limbs(&m.sample(Clip::Rising, 0.), Vec3::ZERO, Quat::IDENTITY);
        self.mirror = lies(&old) * lies(&clip) < 0.;
        self.begin(Clip::Rising);
        self.from = Some((old, 0.35, 0.));
        self.doing = Doing::Standing;
        dir
    }
}
