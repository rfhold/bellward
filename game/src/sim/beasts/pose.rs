//! What the body of a mob does: which clips move it, how they pass into each other, and what carries
//! it when it is not on its feet.
use super::{
    Beast,
    ground::{clear, open, sky},
    mind::Mind,
    model::{Clip, Limb, Model, Pose, middle},
    moves::{Button, MOST_MOVES},
};
use crate::{
    build::STOREY,
    draw::pos,
    sim::{Actor, DT, Solid, items::Thing, motion::WALK},
};
use glam::{Quat, Vec2, Vec3};

/// What an animal is busy with, for the brain, for scripts and for the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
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
/// What carries a body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Place {
    /// Its feet, or the water in which it swims.
    #[default]
    Ground,
    /// Its wings.
    Air,
    /// Its own thread.
    Thread,
    /// It is under water, where nothing from above gets to it.
    Under,
    /// Motionless under dry ground.
    Sand,
}
/// A clip that plays over everything else: once, or round for as long as the key is down.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Act {
    pub clip: Clip,
    /// Seconds into the clip.
    pub time: f32,
    /// The move in the table of its kind, its key, and whether that is still down.
    pub number: Option<usize>,
    pub key: Option<Button>,
    pub held: bool,
    /// Rounds of a clip that goes on, after the first one, and those for which stamina was paid.
    pub rounds: u32,
    pub(super) paid: u32,
    /// How much higher than in the clip it begins.
    scale: f32,
}
/// The key that is down, and what became of it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Press {
    pub key: Option<Button>,
    /// It has done something already, and something else than a blow.
    pub served: bool,
    pub spent: bool,
    /// Whoever holds it knows why nothing comes of it.
    pub told: bool,
}
/// Seconds in which one way of moving passes into another.
const BLEND: f32 = 0.16;
const BOW: f32 = 0.45;
/// Ticks for which Dracula keeps his feet once somebody has thrown him over.
const BRACED: u32 = 300;
/// How much faster than the clip an animal gets up.
const RISE: f32 = 1.5;
/// The same for a skeleton that gathers its bones.
const SPRINGS: f32 = 2.4;
/// Share of getting up after which it can run again.
const UP: f32 = 0.62;
/// Seconds between a leap or a blow and the next one.
const REST: f32 = 0.35;
/// The same after a hit has broken its blow.
const BROKEN: u32 = 36;
/// Share of the shoulder height that sinks into deep water.
const FLOAT: f32 = 0.6;
/// Metres over the floor at which it hangs on its thread, and metres a second on the way there.
const HANG: f32 = 3.;
const HOIST: f32 = 2.2;
/// Height under water, too deep for all that happens above, and metres a second on the way.
const DEEPEST: f32 = -1.55;
const SINK: f32 = 1.8;
/// Depth of the water in which it cannot stay under.
const SHALLOW: f32 = 1.1;
/// Metres a second in which another floor counts, and how fast a fall gets faster.
const FOLLOW: f32 = 7.5;
const GRAVITY: f32 = 18.;
/// Seconds that a flier looks ahead for roofs, and metres that it keeps above them.
const AHEAD: f32 = 0.9;
const OVER: f32 = 1.5;

/// What becomes of the bones of one that stands again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Bones {
    #[default]
    Whole,
    /// They have done it already.
    Gathered,
    /// The wind took them away from each other.
    Scattered,
    Burned,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Animal {
    pub kind: Beast,
    pub stranger: bool,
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
    /// Ticks for which no push throws it over.
    #[serde(skip)]
    pub(super) braced: u32,
    /// Whom a web of this queen held, and for how many ticks none catches them again.
    #[serde(skip)]
    pub(super) freed: Vec<(usize, u32)>,
    /// Share of standing ready for a fight.
    wary: f32,
    pub act: Option<Act>,
    /// Ticks until the next leap or blow, and until each move of the table can be done again.
    pub rest: u32,
    pub(super) rests: [u32; MOST_MOVES],
    #[serde(skip)]
    pub(super) down: Press,
    /// Where it aims.
    pub(super) mark: Vec2,
    pub place: Place,
    /// The floor under a body that is not on it.
    pub(super) base: f32,
    /// A move that begins once it has come down far enough.
    pub(super) next: Option<usize>,
    /// It is on the way up out of the water.
    pub(super) back: bool,
    /// How much of the pose belongs to the air, to a thread and to the water. The share of a round
    /// of any of them, and how much the wings rest.
    airy: f32,
    hung: f32,
    afloat: f32,
    beat: f32,
    glides: f32,
    /// Whom it has in its teeth.
    pub(crate) grip: Option<usize>,
    /// What it carries in its bill.
    pub holds: Option<Thing>,
    /// Seconds since it was hurt.
    hurt: Option<f32>,
    #[serde(skip)]
    sore: f32,
    /// The tick until which no hit can break its blow again.
    #[serde(skip)]
    pub(super) steady: u32,
    /// Where it looks, against the way of the body, and where it wants to.
    look: f32,
    pub glance: f32,
    /// It lies on the other side than in the clips, or strikes with the other hand.
    mirror: bool,
    /// The pose it was in before, how long that takes to fade, and how long it has.
    from: Option<(Vec<Limb>, f32, f32)>,
    /// The pose in the ice, against the place of the body.
    ice: Option<Vec<Limb>>,
    /// 1 as long as the body is there, down to 0 as it goes.
    pub left: f32,
    /// Limbs between two ticks. Only in pictures.
    #[serde(skip)]
    pub(crate) shown: Option<Vec<Limb>>,
    /// Seconds since it died.
    pub(crate) dead: f32,
    pub coming: Option<super::Coming>,
    /// Where it first stood.
    #[serde(skip)]
    pub(crate) born: Vec2,
    #[serde(skip)]
    pub(in crate::sim) born_lift: f32,
    /// A fixed roll for this life, independent of the body's index.
    #[serde(skip)]
    pub(crate) lot: usize,
    /// Place within the herd, independent of the number of people in the world.
    #[serde(skip)]
    pub(crate) member: usize,
    #[serde(skip)]
    pub(crate) renewed: bool,
    /// The brain of a wild one. Without it somebody presses the keys.
    #[serde(skip)]
    pub(crate) mind: Option<Mind>,
    /// See `Beast::asleep`.
    pub(crate) asleep: bool,
    /// It ran into something hard, and neither walks nor turns until its stagger is over.
    #[serde(skip)]
    pub(crate) dazed: bool,
    /// Blows that began in the follow-through of another one since it last stood free.
    #[serde(skip)]
    pub(super) strung: u32,
    pub(crate) bones: Bones,
}
fn towards(now: f32, goal: f32, step: f32) -> f32 {
    now + (goal - now).clamp(-step, step)
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn share(on: bool) -> f32 {
    f32::from(u8::from(on))
}
pub(crate) fn yaw(dir: Vec2) -> Quat {
    Quat::from_rotation_y(dir.x.atan2(dir.y))
}
/// Where a clip takes the body.
fn leads(m: &Model, clip: Clip) -> Option<Place> {
    match clip {
        _ if m.rise(clip) == 0. => None,
        Clip::TakeOff | Clip::ToBat => Some(Place::Air),
        Clip::Dig => Some(Place::Sand),
        Clip::Dive if m.rise(clip) < 0. => Some(Place::Under),
        _ => Some(Place::Ground),
    }
}
impl Animal {
    /// Whether its bones stand up again once it has fallen.
    pub(crate) fn rises(&self) -> bool {
        self.kind.row().gathers > 0. && self.bones == Bones::Whole
    }
    /// `salt` tells animals of a herd apart.
    pub fn new(kind: Beast, salt: usize) -> Self {
        let own = |k: usize| crate::draw::rand(salt * 7 + k);
        Self {
            kind,
            stranger: kind == Beast::Werewolf,
            doing: Doing::Standing,
            eating: false,
            bowed: 0.,
            idle: own(1) * 9.,
            cycle: own(2),
            going: 0.,
            running: 0.,
            braced: 0,
            freed: vec![],
            wary: 0.,
            act: None,
            rest: 0,
            rests: [0; MOST_MOVES],
            down: Press::default(),
            mark: Vec2::ZERO,
            place: Place::Ground,
            base: 0.,
            next: None,
            back: false,
            airy: 0.,
            hung: 0.,
            afloat: 0.,
            beat: 0.,
            glides: 0.,
            grip: None,
            holds: None,
            hurt: None,
            sore: 0.,
            steady: 0,
            look: 0.,
            glance: 0.,
            mirror: false,
            from: None,
            ice: None,
            left: 1.,
            shown: None,
            dead: 0.,
            coming: None,
            born: Vec2::ZERO,
            born_lift: 0.,
            lot: salt,
            member: 0,
            renewed: false,
            mind: None,
            asleep: false,
            dazed: false,
            strung: 0,
            bones: Bones::Whole,
        }
    }
    pub fn model(&self) -> &'static Model {
        self.kind.model()
    }
    pub(crate) fn playing(&self, clip: Clip) -> Option<f32> {
        self.act.filter(|a| a.clip == clip).map(|a| a.time)
    }
    /// Height of the floor under a body that is not on it.
    pub(super) fn base(&self) -> f32 {
        self.base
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
    /// Something else than its feet carries it, and the height is worked out in `carry`.
    pub(crate) fn lifted(&self) -> bool {
        // The sand clips move the mesh. The feet stay on the same floor for collisions.
        if self.place == Place::Sand || self.playing(Clip::Dig).is_some() {
            return false;
        }
        let climbs = |a: Act| self.model().rise(a.clip) != 0.;
        self.place != Place::Ground || self.act.is_some_and(climbs)
    }
    /// How much higher the body is than its feet would be there.
    pub(crate) fn off(&self, lift: f32) -> f32 {
        match self.place {
            Place::Thread | Place::Under => lift - self.base,
            _ if self.playing(Clip::Dive).is_some() => (lift - self.base).min(0.),
            _ => 0.,
        }
    }
    /// It flies, or is about to. No wall and no fence is in its way.
    pub(crate) fn soars(&self) -> bool {
        self.place == Place::Air
            || self.playing(Clip::TakeOff).is_some()
            || self.playing(Clip::ToBat).is_some()
    }
    /// The water carries it, and it knows how to swim.
    pub(crate) fn floats(&self, depth: f32) -> bool {
        (self.model().water).is_some_and(|line| depth > line * 1.15)
    }
    /// Metres a second that it makes at most.
    pub(crate) fn pace(&self, sprint: bool, depth: f32, wild: bool) -> f32 {
        let row = self.kind.row();
        let fast = usize::from(sprint);
        match self.place {
            Place::Air => row.flies.map_or(0., |f| f.pace),
            Place::Thread | Place::Sand => 0.,
            Place::Ground if self.playing(Clip::Dig).is_some() => 0.,
            Place::Under => row.swims[fast],
            Place::Ground if self.floats(depth) => row.swims[fast],
            Place::Ground => row.wild.filter(|_| wild).unwrap_or(row.paces)[1 + fast],
        }
    }
    /// Radians a second.
    pub(crate) fn turn(&self) -> f32 {
        let row = self.kind.row();
        let air = row.flies.filter(|_| self.place == Place::Air);
        air.map_or(row.turn, |f| f.turn)
    }
    pub fn begin(&mut self, clip: Clip) {
        self.act = Some(Act {
            clip,
            time: 0.,
            number: None,
            key: None,
            held: false,
            rounds: 0,
            paid: 0,
            scale: 1.,
        });
        self.eating = false;
    }
    /// Begin the move with this number in the table. `lift` is the height of the body.
    pub(super) fn start(&mut self, number: usize, lift: f32) {
        let now = &self.kind.row().moves[number];
        let rise = self.model().rise(now.clip);
        self.begin(now.clip);
        let act = self.act.as_mut().unwrap();
        (act.number, act.key, act.held) = (Some(number), Some(now.button), true);
        // The pincers close once. The hold on the victim has its own duration.
        act.held &= !matches!(now.what, super::What::Blow(blow) if !blow.grips);
        if matches!(now.what, super::What::Hoof(_)) {
            act.held = false;
            self.base = lift;
        }
        act.held &= !matches!(now.what, super::What::Wing(super::Wing::Roar));
        if self.place != Place::Ground && rise > 0. {
            act.scale = (lift - self.base) / rise;
        }
        if matches!(now.what, super::What::Upright(_)) {
            act.held = false;
        }
        if self.kind == Beast::Werewolf && now.clip != Clip::Change {
            self.stranger = false;
        }
        if matches!(now.clip, Clip::TakeOff | Clip::ToBat) {
            self.beat = 0.;
        }
    }
    /// Go over to another move in the middle of this one. The same key keeps it going.
    pub(super) fn pass(&mut self, p: &Actor, depth: f32, number: usize) {
        let (old, key) = (self.limbs(p, depth), self.act.and_then(|a| a.key));
        self.start(number, p.lift);
        self.act.as_mut().unwrap().key = key;
        self.from = Some((old, 0.15, 0.));
    }
    /// The same after a blow that has landed. It is a new press of a key.
    pub(super) fn strings(&mut self, p: &Actor, depth: f32, number: usize) {
        let claws = |b: &Self| b.act.is_some_and(|a| a.clip == Clip::Claw);
        let again = claws(self) && !self.mirror;
        self.pass(p, depth, number);
        if claws(self) {
            self.mirror = again;
        }
        self.act.as_mut().unwrap().key = Some(self.kind.row().moves[number].button);
        self.strung += 1;
    }
    /// It walks on before its arms are down. The next blow still waits a moment.
    pub(super) fn steps_out(&mut self, p: &Actor, depth: f32) {
        let old = self.limbs(p, depth);
        (self.act, self.strung, self.rest) = (None, 0, (REST * 0.5 / DT) as u32);
        self.from = Some((old, 0.3, 0.));
    }
    /// `share` of its whole health is gone. Many small hurts add up to one that shows.
    pub fn hurts(&mut self, share: f32) {
        self.sore += share;
        if self.sore > 0.04 && self.hurt.is_none_or(|t| t > 0.4) {
            (self.hurt, self.sore) = (Some(0.), 0.);
        }
    }
    /// A hard hit ends the blow that it winds up.
    pub(super) fn breaks(&mut self, p: &Actor, depth: f32) {
        let old = self.limbs(p, depth);
        (self.act, self.rest) = (None, BROKEN);
        self.from = Some((old, 0.12, 0.));
        self.hurt = Some(0.);
    }
    /// It breaks off a charge, and stands there dazed.
    pub(super) fn rams(&mut self, p: &Actor, depth: f32) {
        self.breaks(p, depth);
        self.dazed = true;
        if self.model().has(Clip::Dazed) {
            self.begin(Clip::Dazed);
        }
    }
    /// The end of that. The stagger says when, and not the clip.
    pub(super) fn comes_to(&mut self) {
        self.dazed = false;
        self.act = self.act.filter(|a| a.clip != Clip::Dazed);
    }
    /// Neither wings nor a thread carry it any longer. Along its thread it falls in `carry`.
    fn let_fall(&mut self) {
        let m = self.model();
        if self.place == Place::Air {
            self.place = Place::Ground;
        }
        self.next = None;
        self.act = self.act.filter(|a| m.rise(a.clip) <= 0.);
    }
    /// Where it is, or where its clip has nearly brought it.
    fn there(&self) -> Place {
        let m = self.model();
        let late = self.act.filter(|a| a.time > m.length(a.clip) * 0.5);
        late.and_then(|a| leads(m, a.clip)).unwrap_or(self.place)
    }
    /// A tick of the body, after it has moved. `turned` is how far it has turned in it. One that is
    /// `limp` can neither fly nor hold on to a thread.
    pub(crate) fn settle(&mut self, p: &Actor, turned: f32, depth: f32, limp: bool) {
        let m = self.model();
        self.rest = self.rest.saturating_sub(1);
        self.idle += DT;
        self.bowed = towards(self.bowed, share(self.eating), DT / BOW);
        if limp {
            self.let_fall();
        }
        // Turning on the spot takes steps too. Legs that find the ground one by one take their own,
        // see `Bearings`.
        let own = matches!(m.build, super::Build::FourLegs | super::Build::Upright)
            && !self.kind.strong();
        let feet = if own {
            0.
        } else {
            m.reach[1].abs().max(m.radius)
        };
        let speed = (p.speed * WALK).max(turned.abs() / DT * feet * 0.6);
        let calm = m.walk.speed;
        let going = smooth((speed - 0.06 * calm) / (0.5 * calm));
        self.going = towards(self.going, going, DT / BLEND);
        let limit = calm * if self.running > 0.5 { 1.5 } else { 1.8 };
        let ahead = !self.squares(self.mind.is_some()) || p.locomotion.dot(p.dir) > 0.5 * speed;
        self.running = towards(self.running, share(speed > limit && ahead), DT / BLEND);
        let wary = self.doing == Doing::Fighting && m.has(Clip::Ready);
        self.wary = towards(self.wary, share(wary), DT / BLEND);
        let stride = m.walk.stride + (m.stride(self.run_clip()) - m.walk.stride) * self.running;
        let step = speed * DT / stride;
        let crab = self.kind == Beast::Crab && p.locomotion.dot(p.dir.perp()) > 0.;
        self.cycle = if crab {
            (self.cycle - step).rem_euclid(1.)
        } else {
            (self.cycle + step).fract()
        };
        let mut over = None;
        let rate = self.stride_rate();
        self.braced = self.braced.saturating_sub(1);
        let springs = self.kind == Beast::Skeleton && self.bones == Bones::Gathered
            || self.kind == Beast::Dracula;
        let rise = if springs { SPRINGS } else { RISE };
        if let Some(act) = &mut self.act {
            act.time += DT * if act.clip == Clip::Rising { rise } else { rate };
            if let Some([from, to]) = m.hold(act.clip).filter(|_| act.held)
                && act.time >= to
            {
                act.time -= to - from;
                act.rounds += 1;
            }
            if self.kind == Beast::Troll
                && act.clip == Clip::ChargeStart
                && act.time >= m.length(act.clip)
            {
                act.clip = Clip::Charge;
                act.time = 0.;
            }
            over = (act.time >= m.length(act.clip)).then_some(act.clip);
        }
        if let Some(clip) = over {
            if clip == Clip::Change {
                self.stranger = !self.stranger;
            }
            if !self.next_stride() {
                (self.act, self.strung) = (None, 0);
                self.rest = (REST / DT) as u32;
            }
            if matches!(clip, Clip::Dig | Clip::Dazed) {
                self.rest = 0;
            }
            self.place = leads(m, clip).unwrap_or(self.place);
        }
        // What the clip covers as a whole changes behind it at once.
        let whole = (self.act).is_some_and(|a| a.time > 0.2 && m.length(a.clip) - a.time > 0.2);
        let step = if whole { 1. } else { DT / BLEND };
        let there = self.there();
        let swims = there == Place::Under || there == Place::Ground && self.floats(depth);
        self.airy = towards(self.airy, share(there == Place::Air), step);
        self.hung = towards(self.hung, share(there == Place::Thread), step);
        self.afloat = towards(self.afloat, share(swims), step);
        if swims {
            let round = m.stride(Clip::Swimming);
            self.beat = (self.beat + speed.max(0.35) * DT / round).fract();
        }
        self.sore = (self.sore - DT * 0.08).max(0.);
        if let Some(t) = &mut self.hurt {
            *t += DT;
            self.hurt = Some(*t).filter(|t| *t < m.length(Clip::Hurt));
        }
        let busy = self.act.is_some() || self.eating || self.place != Place::Ground;
        let goal = if busy {
            0.
        } else {
            self.glance.clamp(-m.look, m.look)
        };
        self.look += (goal - self.look) * 0.11;
        if let Some((_, len, age)) = &mut self.from {
            *age += DT;
            if age >= len {
                self.from = None;
            }
        }
    }
    /// The height of a body in the air, on a thread or under water. What stands on its feet follows
    /// the ground in `Solid::settle`.
    pub(crate) fn carry(&mut self, p: &mut Actor, solid: Option<&Solid>, depth: f32, limp: bool) {
        if !self.lifted() {
            self.base = p.lift;
            if solid.is_none() && p.lift > 0. {
                // The small field has nobody else who lets it fall.
                p.fall += GRAVITY * DT;
                p.lift = (p.lift - p.fall * DT).max(0.);
                p.fall *= share(p.lift > 0.);
            }
            return;
        }
        if self.place == Place::Thread && limp {
            // As long as it falls it belongs to the floor under it, not to what is up there.
            p.fall += GRAVITY * DT;
            p.lift -= p.fall * DT;
            if p.lift <= self.base {
                (self.place, p.lift, p.fall) = (Place::Ground, self.base, 0.);
            }
            return;
        }
        let m = self.model();
        if let Some(a) = self.act
            && matches!(self.kind, Beast::Ibex | Beast::Goat)
            && matches!(a.clip, Clip::Bound | Clip::Hop)
        {
            self.climb(p, solid, a);
            return;
        }
        p.fall = 0.;
        let floor = solid.map_or(0., |s| s.floor(p.at, self.base + 0.1));
        if self.place != Place::Thread {
            let step = FOLLOW * DT;
            self.base += (floor - self.base).clamp(-step, step);
        }
        if let Some(act) = self.act.filter(|a| m.rise(a.clip) != 0.) {
            p.lift = self.base + m.raise(act.clip, act.time) * act.scale;
            return;
        }
        match self.place {
            Place::Ground | Place::Sand => {}
            Place::Air => self.fly(p, solid, floor),
            Place::Thread => {
                let roofed = solid.is_some() && (self.base < 0. || !sky(p.at));
                let hang = if roofed { STOREY - 0.9 } else { HANG };
                let step = HOIST * DT;
                let by = (self.base + hang - p.lift).clamp(-step, step);
                p.lift += by;
                self.beat = (self.beat + by.abs() / m.stride(Clip::Climb)).fract();
            }
            Place::Under => {
                self.back |= depth < SHALLOW;
                let goal = self.base + if self.back { 0. } else { DEEPEST };
                p.lift = towards(p.lift, goal, SINK * DT);
                if self.back && p.lift >= self.base {
                    (self.place, self.back, p.lift) = (Place::Ground, false, self.base);
                }
            }
        }
    }
    /// Whether it can come down where it flies now: on no roof, and only where it can stand.
    pub(super) fn lands(p: &Actor, solid: Option<&Solid>) -> bool {
        let way = [p.at, p.at + p.locomotion * AHEAD];
        solid.is_none() || way.into_iter().all(sky) && open(p.at)
    }
    fn fly(&mut self, p: &mut Actor, solid: Option<&Solid>, floor: f32) {
        let m = self.model();
        let row = self.kind.row();
        let Some(flight) = row.flies else {
            self.place = Place::Ground;
            return;
        };
        let over = |at: Vec2| if solid.is_some() { clear(at) } else { 0. };
        let roof = over(p.at).max(over(p.at + p.locomotion * AHEAD));
        let next = self.next.filter(|_| Self::lands(p, solid));
        let goal = match next {
            Some(i) => floor + m.rise(row.moves[i].clip),
            None if roof > 0. => flight.height.max(roof + OVER),
            None => flight.height,
        };
        let step = flight.climb * DT;
        let climbs = (goal - p.lift).clamp(-step, step);
        p.lift += climbs;
        let speed = p.speed * WALK;
        let wings = if self.kind == Beast::Vampire {
            &*super::BAT
        } else {
            m
        };
        let beats = speed.max(flight.pace * 0.8) * DT / wings.stride(Clip::Flying);
        self.beat = (self.beat + beats).fract();
        // On an even way the wings rest now and then.
        let easy = climbs < step * 0.5 && speed > flight.pace * 0.6;
        let rests = easy && (self.idle * 0.13).fract() > 0.55;
        self.glides = towards(self.glides, share(rests), DT / 0.5);
        if let Some(i) = next
            && p.lift <= goal + 0.05
            && (!self.silent() || p.lift >= goal - 0.05)
        {
            (self.next, self.base) = (None, floor);
            self.start(i, p.lift);
        }
    }
    pub fn buried(&self) -> bool {
        self.place == Place::Sand && self.act.is_none()
    }
    pub fn human_shape(&self) -> bool {
        self.stranger && self.act.is_none()
    }
    pub(crate) fn bat_limbs(&self, p: &Actor) -> Vec<Limb> {
        let m = &*super::BAT;
        // In a swoop it beats its wings hard, at the height of a chest.
        let (beat, glides, height) = match self.act.filter(|_| self.swoops()) {
            Some(act) => ((act.time * 3.).fract(), 0., 1.1),
            None => (self.beat, self.glides, 0.),
        };
        let flying = m.sample(Clip::Flying, beat * m.length(Clip::Flying));
        let pose = flying.mix(&m.round(Clip::Gliding, self.idle), smooth(glides));
        m.limbs(&pose, pos(p.at, height), yaw(p.dir))
    }
    fn run_clip(&self) -> Clip {
        if self.kind == Beast::Goblin && self.holds.is_some() {
            Clip::RunLoaded
        } else {
            Clip::Running
        }
    }
    fn pose(&self) -> Pose {
        let m = self.model();
        if self.buried() {
            return m.sample(Clip::Dig, m.length(Clip::Dig));
        }
        let mut pose = m.round(Clip::Standing, self.idle);
        if self.wary > 0. {
            pose = pose.mix(&m.round(Clip::Ready, self.idle), smooth(self.wary));
        }
        if self.bowed > 0. {
            pose = pose.mix(&m.round(Clip::Eating, self.idle), smooth(self.bowed));
        }
        if self.going > 0. {
            let step = |clip| m.sample(clip, self.cycle * m.length(clip));
            let steps = if self.running <= 0. {
                step(Clip::Walking)
            } else {
                step(Clip::Walking).mix(&step(self.run_clip()), smooth(self.running))
            };
            pose = pose.mix(&steps, smooth(self.going));
        }
        let round = |clip| m.sample(clip, self.beat * m.length(clip));
        if self.afloat > 0. {
            pose = pose.mix(&round(Clip::Swimming), smooth(self.afloat));
        }
        if self.hung > 0. {
            pose = pose.mix(&round(Clip::Climb), smooth(self.hung));
        }
        if self.airy > 0. && m.has(Clip::Flying) {
            let glide = m.round(Clip::Gliding, self.idle);
            let wings = round(Clip::Flying).mix(&glide, smooth(self.glides));
            pose = pose.mix(&wings, smooth(self.airy));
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
            let reverse = act.clip == Clip::Change && !self.stranger;
            let mut now = m.sample(
                act.clip,
                if reverse {
                    m.length(act.clip) - act.time
                } else {
                    act.time
                },
            );
            // The height belongs to the place of the body, see `carry`.
            if !matches!(act.clip, Clip::Dig | Clip::Emerge) {
                now.hips.y -= m.raise(act.clip, act.time);
            }
            if self.mirror && matches!(act.clip, Clip::Rising | Clip::Claw) {
                now = m.mirror(&now);
            }
            let start = match act.clip {
                Clip::Charge if self.kind == Beast::Bull => 1.,
                _ if act.rounds > 0 => 1.,
                Clip::Rising | Clip::Emerge => 1.,
                Clip::Change if !reverse => 1.,
                Clip::Landing if self.kind == Beast::Vampire => 1.,
                _ if self.place != Place::Ground => act.time / 0.2,
                _ => act.time / 0.09,
            };
            let len = m.length(act.clip);
            let goes_on = act.held && m.hold(act.clip).is_some_and(|h| h[1] >= len);
            let end = if goes_on
                || reverse
                || self.more_strides()
                || matches!(act.clip, Clip::Dig | Clip::ToBat)
            {
                1.
            } else {
                (len - act.time) / 0.2
            };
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
        let sunk = depth.min(m.water.unwrap_or(m.shoulder * FLOAT));
        let live = m.limbs(&self.pose(), pos(p.at, -sunk), yaw(p.dir));
        match &self.from {
            Some((old, len, age)) => middle(old, &live, smooth(age / len)),
            None => live,
        }
    }
    /// The limbs of a hurt body without so much of the clip for a blow from the front.
    pub(crate) fn less_hurt(&self, p: &Actor, depth: f32, limbs: &[Limb], less: f32) -> Vec<Limb> {
        if self.hurt.is_none() || self.shown.is_some() || self.ice.is_some() || less < 0.02 {
            return limbs.to_vec();
        }
        let calm = Animal {
            hurt: None,
            ..self.clone()
        };
        middle(limbs, &calm.limbs(p, depth), less)
    }
    /// Stop in this pose.
    pub(crate) fn freeze(&mut self, p: &Actor, depth: f32) {
        if self.place == Place::Sand {
            self.place = Place::Ground;
        }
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
    /// Keep the hips on the ragdoll's path while the arms and legs fold.
    pub(crate) fn falling(&self, p: &Actor, ticks: u32, doll: &[Limb]) -> Vec<Limb> {
        let m = self.model();
        if m.build == super::Build::Upright {
            let time = ticks as f32 * DT;
            let len = m.length(Clip::Falling);
            if time < len {
                let pose = m.sample(Clip::Falling, time);
                let turn = yaw(p.dir);
                let live = m.limbs(&pose, doll[0].at - turn * pose.hips, turn);
                let blend = smooth((time / 0.1).min((len - time) / 0.2));
                return middle(doll, &live, blend);
            }
        }
        doll.to_vec()
    }
    /// The ragdoll has the body now.
    pub(crate) fn topple(&mut self) {
        (self.ice, self.from, self.act, self.hurt) = (None, None, None, None);
        (self.eating, self.look, self.going) = (false, 0., 0.);
        (self.place, self.next, self.back) = (Place::Ground, None, false);
        (self.airy, self.hung, self.afloat) = (0., 0., 0.);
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
        if self.kind == Beast::Dracula {
            self.braced = BRACED;
        }
        dir
    }
}
