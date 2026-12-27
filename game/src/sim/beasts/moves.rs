//! What mobs can do. Every move has a key, a clip and an effect, and a brain, a script and a player
//! press the same keys. Damage, stamina and rest of each stand in `assets/balance.txt`.
use super::{
    Beast,
    ground::Ground,
    model::Clip,
    pose::{Animal, Place},
};
use crate::sim::{
    Actor, Balance, Body, Command, DT, Server, Spell,
    ails::{Ail, Bout},
    flame::Parcel,
    items::Loose,
    play::{Action, Cue, CueKind, Melee, Natural, Touch},
    solid::reaches,
    webs::{self, Web},
};
use glam::{Vec2, Vec3, Vec3Swizzles};

/// The keys for whoever leads a mob.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Button {
    Left,
    Right,
    Space,
    One,
    Two,
    Three,
}
/// No kind has more moves than this.
pub(super) const MOST_MOVES: usize = 8;
/// Ticks for which teeth hold on: three rounds of the clip, and the way there.
const GRIP: u32 = 190;
/// Seconds after a bite in which the teeth close.
pub(super) const JAWS: f32 = 0.12;
/// Metres around the bill in which a thing is taken.
const SNATCH: f32 = 0.6;
/// Share of the time before a bite in which it only draws back.
const SNAPS: f32 = 0.55;
/// What a person weighs, and the weight from which a push moves a body less.
const PERSON: f32 = 75.;
const STEADY: f32 = 200.;

#[derive(Clone, Copy, Debug)]
pub struct Move {
    pub button: Button,
    /// In `assets/balance.txt`, and for whoever leads it.
    pub name: &'static str,
    pub clip: Clip,
    /// Where the body has to be for it.
    pub from: Place,
    pub what: What,
}
impl Move {
    pub(super) const fn new(button: Button, name: &'static str, clip: Clip, what: What) -> Self {
        Self {
            button,
            name,
            clip,
            from: Place::Ground,
            what,
        }
    }
    /// The same from another place.
    pub(super) const fn when(self, from: Place) -> Self {
        Self { from, ..self }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum What {
    Hoof(super::Hoof),
    Wing(super::Wing),
    Boss(super::Boss),
    /// A jump the way it goes.
    Leap,
    /// Strikes in the ticks that the clip names.
    Blow(Blow),
    /// Shakes whom it has in its teeth, for as long as the key stays down after the bite.
    Roll,
    /// Stands firm for as long as the key is down. No push moves it.
    Brace,
    /// A call that is heard so many metres away.
    Cry(Cry, f32),
    /// Takes a thing from the ground, or lays down what it has.
    Take,
    /// Throws a web that holds whoever it meets.
    Web,
    /// A glob that slows the first body it hits.
    Spit,
    /// Into the air, up a thread, under water, or back to the ground.
    Go(Place),
    /// A stream of this spell for as long as the key is down.
    Breath(Spell),
    /// This spell at each beat of the clip.
    Cast(Spell),
    /// What it holds does this, as in the hands of a person. Only for those built like one.
    Arm(Action),
    Upright(super::Upright),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Cry {
    /// Animals of other kinds run from it.
    Fright,
    /// Its own kind comes.
    Call,
}
/// A cry that can still be heard.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Shout {
    pub by: usize,
    pub kind: Beast,
    pub what: Cry,
    pub at: Vec2,
    pub lift: f32,
    pub reach: f32,
    pub foe: Option<usize>,
    pub age: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub with: Natural,
    pub way: Way,
    /// Metres that it reaches past the part of the body that strikes, or past the chest if the file
    /// names none. For one that goes all round: from the middle of the body.
    pub reach: f32,
    /// Cosine of half the angle in which it hits.
    pub cos: f32,
    pub push: f32,
    /// Hits all who stand there and not only the nearest.
    pub sweep: bool,
    /// The most metres that the body jumps with it.
    pub far: f32,
    /// The most metres that the body goes forward with it, after a foe who gives way.
    pub step: f32,
    /// The teeth keep hold of whom they meet. See `What::Roll`.
    pub grips: bool,
}
/// The tables name only what differs from this one.
pub(super) const BLOW: Blow = Blow {
    with: Natural::Bite,
    way: Way::Front,
    reach: 0.3,
    cos: 0.55,
    push: 1.5,
    sweep: false,
    far: 0.,
    step: 0.,
    grips: false,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Front,
    Rear,
    Round,
}
pub(super) const fn blow(button: Button, name: &'static str, clip: Clip, blow: Blow) -> Move {
    Move::new(button, name, clip, What::Blow(blow))
}
/// A blow with the head, to the front.
pub(super) const fn head(name: &'static str, with: Natural, reach: f32, push: f32) -> Move {
    let how = Blow {
        with,
        reach,
        push,
        ..BLOW
    };
    blow(Button::Left, name, Clip::Striking, how)
}
/// The same for one that snaps at who gives way.
pub(super) const fn snap(with: Natural, push: f32, step: f32) -> Move {
    let how = Blow {
        with,
        push,
        step,
        reach: 0.35,
        ..BLOW
    };
    blow(Button::Left, "bite", Clip::Striking, how)
}
pub(super) const LEAP: Move = Move::new(Button::Space, "leap", Clip::Leaping, What::Leap);

/// How far a push throws this body, against a person.
pub(crate) fn yields(kind: Body) -> f32 {
    kind.beast()
        .map_or(1., |b| (STEADY / b.model().mass).min(1.))
}

impl Beast {
    /// The number of the move on this key, for a body in this place. One that strikes to the rear is
    /// for what stands there.
    pub(super) fn on(self, key: Button, behind: bool, place: Place) -> Option<usize> {
        let all = self.row().moves;
        let rear =
            |i: &usize| matches!(all[*i].what, What::Blow(b) if b.way == Way::Rear && !b.sweep);
        let mine = |i: &usize| {
            let m = &all[*i];
            // Out of the water it can jump at somebody.
            let surges = place == Place::Under && matches!(m.what, What::Blow(b) if b.far > 0.);
            let swoops = self == Beast::Owl && m.clip == Clip::Dive && place == Place::Ground;
            m.button == key
                && (m.from == place || surges || swoops)
                && !matches!(m.what, What::Roll)
        };
        let fits = (0..all.len()).filter(mine).find(|i| rear(i) == behind);
        fits.or_else(|| (0..all.len()).find(mine))
    }
    /// Metres from the middle of the body that its main blow reaches.
    pub(crate) fn arm(self) -> f32 {
        let m = self.model();
        if self == Beast::Imp {
            return 10.;
        }
        if self.upright() {
            return Action::Sword.reach();
        }
        let Some((clip, blow)) = self.row().moves.iter().find_map(|mv| match mv.what {
            What::Blow(b) => Some((mv.clip, b)),
            _ => None,
        }) else {
            return 0.;
        };
        let [rear, front] = m.reach;
        m.tip(clip)
            .unwrap_or(if blow.way == Way::Rear { -rear } else { front })
            + blow.reach
    }
    /// Uses the gait, equipment and attacks of a person.
    pub(crate) fn upright(self) -> bool {
        self == Beast::Skeleton
    }
    /// What a spell of its own takes by the table: at once, or in a second for a stream.
    pub(crate) fn own(self, spell: Spell, n: &Balance) -> Option<f32> {
        self.takes(
            n,
            |w| matches!(w, What::Breath(s) | What::Cast(s) if s == spell),
        )
    }
    /// What a weapon in its hands takes by the table. For a bow that is a full draw.
    pub(crate) fn wields(self, weapon: Action, n: &Balance) -> Option<f32> {
        self.takes(n, |w| matches!(w, What::Arm(a) if a == weapon))
    }
    fn takes(self, n: &Balance, mine: impl Fn(What) -> bool) -> Option<f32> {
        let mut all = self.row().moves.iter().zip(&n.animal(self).moves);
        all.find(|(m, _)| mine(m.what))
            .map(|(_, might)| might.damage)
    }
}
impl Animal {
    /// The move that goes on now.
    pub fn current(&self) -> Option<&'static Move> {
        Some(&self.kind.row().moves[self.act?.number?])
    }
    /// Seconds into a blow, while one goes on.
    pub fn striking(&self) -> Option<f32> {
        let blow = matches!(self.current()?.what, What::Blow(_));
        self.act.filter(|_| blow).map(|a| a.time)
    }
    /// The seconds of a blow in which the whole body goes forward with it.
    pub(super) fn snaps(&self) -> Option<[f32; 2]> {
        let steps = matches!(self.current()?.what, What::Blow(blow) if blow.step > 0.);
        let hit = *self.model().hits(self.act?.clip).first()?;
        steps.then_some([hit * SNAPS, hit])
    }
    /// Something else than its feet moves it along the ground.
    pub(crate) fn thrown(&self) -> bool {
        let time = self.act.map_or(0., |a| a.time);
        self.aloft()
            || self.galloping()
            || self.sides()
            || self.boss_rush()
            || self
                .snaps()
                .is_some_and(|[from, to]| (from..to).contains(&time))
    }
    /// What it strikes with, for how many seconds already, and how much of the way to the hit is over.
    pub(crate) fn stroke(&self) -> Option<(Action, f32, f32)> {
        let (act, m) = (self.act?, self.current()?);
        let with = match m.what {
            What::Hoof(super::Hoof::Charge) => Action::Natural(Natural::Butt),
            What::Hoof(super::Hoof::Flash) => Action::Cast(Spell::Spark),
            What::Blow(blow) => Action::Natural(blow.with),
            What::Web => Action::Natural(Natural::Web),
            What::Spit => Action::Natural(Natural::Spit),
            What::Upright(u) => Action::Natural(u.strike()?),
            What::Breath(spell) | What::Cast(spell) => Action::Cast(spell),
            _ => return None,
        };
        let hit = self.model().hits(m.clip).first().copied().unwrap_or(0.);
        Some((with, act.time, (act.time / hit.max(DT)).min(1.)))
    }
    /// While a move can still be aimed: 1 if the front turns there, -1 if the rear does.
    pub(crate) fn aims(&self) -> Option<f32> {
        if self.kind == Beast::Bull && self.act?.clip == Clip::ChargeStart {
            return Some(1.);
        }
        let side = match self.current()?.what {
            What::Blow(Blow {
                way: Way::Rear,
                sweep,
                ..
            }) => {
                if sweep {
                    return None;
                }
                -1.
            }
            What::Blow(_)
            | What::Wing(super::Wing::Guard)
            | What::Boss(_)
            | What::Take
            | What::Web
            | What::Spit
            | What::Upright(_)
            | What::Breath(_)
            | What::Cast(_) => 1.,
            _ => return None,
        };
        let (m, act) = (self.model(), self.act?);
        let held = m.hold(act.clip).map(|h| h[1]);
        let until = held.or(m.hits(act.clip).first().copied())?;
        (act.time < until).then_some(side)
    }
    /// It stands so firm that no push moves it.
    pub(crate) fn firm(&self) -> bool {
        let braced = self.act.filter(|_| {
            let what = self.current().map(|m| m.what);
            matches!(what, Some(What::Brace))
        });
        braced.is_some_and(|act| {
            let [from, to] = self.model().hold(act.clip).unwrap_or_default();
            (from * 0.6..=to).contains(&act.time)
        })
    }
    /// The number of a move whose clip strikes in this tick.
    fn due(&self) -> Option<usize> {
        let act = self.act?;
        // The clip goes on by a tick after this.
        let now = |hit: &f32| (act.time..act.time + DT).contains(&(hit - DT / 2.));
        let mut hits = self.model().hits(act.clip).iter();
        act.number
            .filter(|_| hits.any(now) || self.boss_signal() || self.step_due())
    }
    /// What streams out of its mouth in this tick.
    fn breathes(&self) -> Option<Spell> {
        let What::Breath(spell) = self.current()?.what else {
            return None;
        };
        let act = self.act?;
        let [from, to] = self.model().hold(act.clip)?;
        (from..to).contains(&act.time).then_some(spell)
    }
}

impl Server {
    /// What happens in the ticks that the clips of the mobs name.
    pub(in crate::sim) fn mob_moves(&mut self) {
        self.boss_tick();
        let s = &self.state;
        let all = s.play.as_ref().unwrap().fighters.iter().zip(&s.actors);
        let (mut due, mut breaths, mut lost) = (vec![], vec![], vec![]);
        for (id, (f, p)) in all.enumerate() {
            let full = f.beast.as_ref().is_some_and(|b| b.holds.is_some());
            if full && (p.hp <= 0. || f.doll.is_some()) {
                lost.push(id);
            }
            let Some(b) = f.beast.as_ref().filter(|b| b.act.is_some()) else {
                continue;
            };
            if p.hp <= 0. || f.doll.is_some() || f.frozen > 0. {
                continue;
            }
            due.extend(
                b.due()
                    .or_else(|| b.hoof_tick())
                    .map(|number| (id, b.kind, number)),
            );
            breaths.extend(b.breathes().map(|spell| (id, spell)));
        }
        for id in lost {
            // The bill opens.
            self.snatch(id);
        }
        for (id, kind, number) in due {
            if matches!(
                kind,
                Beast::SpiderQueen | Beast::Dracula | Beast::Troll | Beast::Dragon
            ) && self.state.actors[id].hp <= 0.
            {
                continue;
            }
            match kind.row().moves[number].what {
                What::Hoof(hoof) => self.hoof_move(id, kind, number, hoof),
                What::Boss(skill) => self.boss_move(id, number, skill),
                What::Blow(blow) => self.mob_blow(id, number, blow),
                What::Wing(super::Wing::Roar) => self.bear_roar(id, number),
                What::Cry(what, reach) => self.cry(id, kind, what, reach),
                What::Take => self.snatch(id),
                What::Upright(u) => self.upright_move(id, number, u),
                What::Web | What::Spit => self.throw_glob(id, number),
                What::Cast(spell) => {
                    let p = &self.state.actors[id];
                    let mut cmd = Command::idle(spell, p.at + p.dir * 8.);
                    cmd.pressed = true;
                    self.cast_part(id, cmd, 1., 0, 3, 0.);
                }
                _ => {}
            }
        }
        for (id, spell) in breaths {
            if self.state.actors[id].hp <= 0. {
                continue;
            }
            debug_assert_eq!(spell, Spell::Fire);
            let (from, way) = self.reach_out(id);
            let s = &mut self.state;
            let mut parcel = Parcel::launch(id, from, way, s.tick);
            (parcel.ray.stack, parcel.ray.lift) = (3, s.actors[id].lift);
            s.fire_history.push(parcel);
        }
    }
    /// The part of the body that does the move: where it is over the floor, and where it points.
    pub(super) fn tip(&self, id: usize) -> (Vec3, Vec2) {
        let p = &self.state.actors[id];
        let f = &self.state.play.as_ref().unwrap().fighters[id];
        let b = f.beast.as_ref().unwrap();
        let m = b.model();
        let (joint, local) = b.act.map_or(m.mouth, |a| m.by(a.clip));
        let limb = b.limbs(p, f.depth)[joint];
        let way = (limb.turn * Vec3::Z).xz().normalize_or(p.dir);
        (limb.point(local), way)
    }
    /// The same, but on this side of a wall or a ward that is in between.
    fn reach_out(&self, id: usize) -> (Vec2, Vec2) {
        let (tip, way) = self.tip(id);
        let p = &self.state.actors[id];
        let out = (tip.xz() - p.at).normalize_or(p.dir);
        (self.outlet(id, tip.xz(), out, true), way)
    }
    fn mob_blow(&mut self, id: usize, number: usize, blow: Blow) {
        let play = self.state.play.as_ref().unwrap();
        let mut p = self.state.actors[id];
        let kind = play.fighters[id].beast.as_ref().unwrap().kind;
        let might = play.balance.animal(kind).moves[number];
        let m = kind.model();
        let tip = m.tip(kind.row().moves[number].clip);
        let [rear, front] = m.reach;
        let past = match blow.way {
            Way::Front => tip.unwrap_or(front),
            Way::Rear => {
                p.dir = -p.dir;
                tip.unwrap_or(-rear)
            }
            Way::Round => 0.,
        };
        let hit = Melee {
            range: past + blow.reach,
            cos: blow.cos,
            push: blow.push,
            sweep: blow.sweep,
        };
        let damage = might.damage * play.harm(id);
        let with = Action::Natural(blow.with);
        let cue = Cue::new(CueKind::Slash(with), id, p.at, p.at + p.dir * hit.range);
        let met = self.land_blow(id, &p, with, &hit, damage, cue.on(p.lift));
        if kind == Beast::Unicorn && blow.way == Way::Rear {
            self.throw_kick(p, &met);
        }
        self.upright_blow(id, blow.with, &met);
        if let Some((ail, left, takes)) = might.leaves {
            let fighters = &mut self.state.play.as_mut().unwrap().fighters;
            for &j in &met {
                fighters[j].ails.give(ail, Bout::new(left, id, with, takes));
            }
        }
        if let Some(&j) = met.first().filter(|_| blow.grips) {
            self.seize(id, j, with);
        }
    }
    /// Teeth that met somebody keep hold, unless that is too heavy or stands firm.
    fn seize(&mut self, id: usize, j: usize, with: Action) {
        let mass = |p: &Actor| p.kind.beast().map_or(PERSON, |b| b.model().mass);
        let (p, q) = (&self.state.actors[id], &self.state.actors[j]);
        let fighters = &mut self.state.play.as_mut().unwrap().fighters;
        if q.hp <= 0. || mass(q) > mass(p) * 0.8 || fighters[j].firm() {
            return;
        }
        let bout = Bout::new(GRIP, id, with, 0.);
        fighters[j].ails.give(Ail::Hold, bout);
        fighters[id].beast.as_mut().unwrap().grip = Some(j);
    }
    /// Whoever is in the teeth of a mob is shaken for as long as it holds on.
    pub(in crate::sim) fn grips(&mut self) {
        let play = self.state.play.as_ref().unwrap();
        let all: Vec<(usize, usize)> = (play.fighters.iter().enumerate())
            .filter_map(|(id, f)| Some((id, f.beast.as_ref()?.grip?)))
            .collect();
        for (id, j) in all {
            let (mouth, _) = self.tip(id);
            let s = &mut self.state;
            let play = s.play.as_mut().unwrap();
            let p = s.actors[id];
            let f = &play.fighters[id];
            let able = p.hp > 0. && f.doll.is_none() && f.frozen == 0. && s.actors[j].hp > 0.;
            let hold = play.fighters[j].ails.get(Ail::Hold);
            let holds = able && hold.is_some_and(|h| h.by == id);
            let b = f.beast.as_ref().unwrap();
            let (kind, act) = (b.kind, b.act.filter(|_| holds));
            let Some(act) = act else {
                self.let_go(id, j);
                continue;
            };
            if act.clip != Clip::Roll {
                // Teeth that do not hold on open again.
                let bit = kind.model().hits(act.clip).first();
                if !act.held && bit.is_none_or(|hit| act.time > hit + JAWS) {
                    self.let_go(id, j);
                }
                continue;
            }
            let q = &mut s.actors[j];
            let mass = q.kind.beast().map_or(PERSON, |b| b.model().mass);
            let v = &mut play.fighters[j];
            match &v.doll {
                // The first pull takes it off its feet.
                None => v.impulse += Vec3::Y * mass * 1.2,
                Some(doll) => {
                    let to = mouth + Vec3::Y * p.lift - (doll.joints[0] + Vec3::Y * q.lift);
                    v.impulse += to * mass * 1.5;
                    // Nobody gets up in between.
                    v.down_ticks = v.down_ticks.min(20);
                }
            }
            if act.time + DT < kind.model().length(Clip::Roll) {
                continue;
            }
            let number = act.number.unwrap();
            let damage = play.balance.animal(kind).moves[number].damage * play.harm(id);
            let old = q.hp;
            play.wound(j, q, damage, Vec2::ZERO);
            play.trace
                .health(j, old, q.hp, id, crate::sim::trace::Via::Roll);
            play.touches.push(Touch {
                id: j,
                by: id,
                with: Action::Natural(Natural::Bite),
                amount: old - q.hp,
            });
            play.memory.sources.push((j, p.at));
            if !act.held {
                let side = if act.rounds % 2 == 0 { 1. } else { -1. };
                let out = (p.dir + p.dir.perp() * side).normalize() * 3.2;
                play.fighters[j].impulse += Vec3::new(out.x, 2.4, out.y) * mass;
                self.let_go(id, j);
            }
        }
    }
    fn let_go(&mut self, id: usize, j: usize) {
        let fighters = &mut self.state.play.as_mut().unwrap().fighters;
        if fighters[j].ails.get(Ail::Hold).is_some_and(|h| h.by == id) {
            fighters[j].ails.end(Ail::Hold);
        }
        let b = fighters[id].beast.as_mut().unwrap();
        b.grip = None;
        if let Some(act) = &mut b.act {
            act.held = false;
        }
    }
    fn marked_foe(&self, id: usize) -> Option<usize> {
        let s = &self.state;
        let play = s.play.as_ref().unwrap();
        let (p, f) = (&s.actors[id], &play.fighters[id]);
        let b = f.beast.as_ref()?;
        let ground =
            Ground::of(b.kind, &play.land).at_lift(if b.lifted() { b.base() } else { p.lift });
        play.fighters
            .iter()
            .zip(&s.actors)
            .enumerate()
            .filter_map(|(other, (fighter, q))| {
                if other == id
                    || Some(other) == f.ridden
                    || q.hp <= 0.
                    || !q.kind.living()
                    || fighter
                        .beast
                        .as_ref()
                        .is_some_and(|other| other.kind == b.kind)
                {
                    return None;
                }
                let gap = q.closest(b.mark).distance(b.mark);
                (gap < q.radius() + 0.9
                    && p.at.distance(q.at) < b.kind.row().sight
                    && reaches(play.land.solid, p.at, p.lift, q.at, q.lift)
                    && !ground.shelters(q.at))
                .then_some((gap, other))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, other)| other)
    }
    fn cry(&mut self, id: usize, kind: Beast, what: Cry, reach: f32) {
        let p = &self.state.actors[id];
        let shout = Shout {
            by: id,
            kind,
            what,
            at: p.at,
            lift: p.lift,
            reach,
            foe: if what == Cry::Call {
                self.marked_foe(id)
            } else {
                None
            },
            age: 0,
        };
        self.state.play.as_mut().unwrap().cries.push(shout);
    }
    /// The bill closes on the nearest thing, or opens.
    fn snatch(&mut self, id: usize) {
        let (bill, _) = self.reach_out(id);
        let s = &mut self.state;
        let p = &s.actors[id];
        let play = s.play.as_mut().unwrap();
        let held = play.fighters[id].beast.as_mut().unwrap().holds.take();
        if let Some(thing) = held {
            play.shed(thing, bill, p.lift, &s.actors);
            return;
        }
        let solid = play.land.solid;
        let far = |l: &Loose| l.at.distance(bill);
        let near = play
            .items
            .nearby(bill, SNATCH)
            .filter(|(_, l)| far(l) < SNATCH && reaches(solid, p.at, p.lift, l.at, l.lift))
            .min_by(|a, b| far(a.1).total_cmp(&far(b.1)));
        let Some((i, _)) = near else { return };
        let mut thing = play.items[i].thing.clone();
        if thing.count > 1 {
            // One piece is all that it can carry.
            thing.count = 1;
            play.items[i].thing.count -= 1;
        } else {
            let taken = play.items.remove(i);
            play.took_skull(&taken);
        }
        play.fighters[id].beast.as_mut().unwrap().holds = Some(thing);
    }
    fn throw_glob(&mut self, id: usize, number: usize) {
        let (tip, _) = self.tip(id);
        let p = &self.state.actors[id];
        let from = self.outlet(id, tip.xz(), (tip.xz() - p.at).normalize_or(p.dir), true);
        let s = &mut self.state;
        let p = &s.actors[id];
        let play = s.play.as_mut().unwrap();
        let b = play.fighters[id].beast.as_ref().unwrap();
        let Some((ail, ticks, takes)) = play.balance.animal(b.kind).moves[number].leaves else {
            return;
        };
        let spit = matches!(b.kind.row().moves[number].what, What::Spit);
        let to = b.mark - from;
        let mut way = to.normalize_or(p.dir);
        if spit && way.dot(p.dir) < 0.7 {
            way = p.dir;
        }
        let left = to.length().clamp(1., webs::RANGE);
        play.webs.push(Web {
            owner: id,
            at: from,
            lift: p.lift,
            way,
            left,
            age: 0,
            spit: spit.then_some((tip.y, left)),
            leaves: (ail, ticks, takes),
        });
    }
}
