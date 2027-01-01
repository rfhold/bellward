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
    play::{Action, Cue, CueKind, Fighter, Melee, Natural, Touch},
    solid::reaches,
    webs::{self, Web},
};
use glam::{Vec2, Vec3, Vec3Swizzles};
use std::f32::consts::TAU;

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
/// So many times its own weight can one hold that only hangs on.
const CLINGS: f32 = 1.8;
/// Seconds until a ghost that haunts somebody is behind them.
pub(super) const GONE: f32 = 0.5;
/// Seconds for which a scorpion holds somebody before it stings them.
pub(super) const POISED: f32 = 0.4;
/// Seconds of a vampire's swoop in which it is a bat.
const FLITS: std::ops::Range<f32> = 0.6..1.5;
/// Metres a second of a foe that it still follows in a swoop.
const BANKS: f32 = 9.;
/// Share of its health that breaks a vampire's drinking at one hit.
const SPILLS: f32 = 0.03;
/// Radians a second at which a wild bull turns while it charges, and a crab behind its pincers.
const VEERS: f32 = 0.6;
const TURNS: f32 = 1.2;
/// Seconds after a bite in which the teeth close.
pub(super) const JAWS: f32 = 0.12;
/// Metres around the bill in which a thing is taken.
const SNATCH: f32 = 0.6;
/// Share of the time before a bite in which it only draws back.
const SNAPS: f32 = 0.55;
/// Shakes in a round of one that clings, and the metres a second squared with which they jerk.
const TEARS: f32 = 2.;
const JERK: f32 = 38.;
/// Metres a second at which a body throws itself after its blow at least. The strong do not.
const LUNGES: f32 = 3.8;
/// Metres that a wild spider darts with a bite, after whoever walks away from it.
const DARTS: f32 = 1.8;
/// Share of a wind-up at its end in which a blow keeps its direction, and the seconds that this is.
const SETTLES: f32 = 0.22;
const SETTLED: [f32; 2] = [0.07, 0.2];
/// The same for an arrow, which can be seen on its way as well.
const NOCKED: f32 = 0.03;
/// Seconds before the take-off from which a jump keeps its goal.
const SPRINGS: f32 = 0.1;
/// Seconds after a hit until it aims the next one of the same clip.
const AGAIN: f32 = 0.08;
/// Metres a second at which an aim goes along with a foe: with all who walk, with nobody who sprints.
pub(super) const WALKER: f32 = 4.8;
/// Radians a second at which the troll turns to whoever is behind him.
const WHIRLS: f32 = 6.;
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
    /// Only for a body that holds what does this in the hands of a person.
    pub needs: Option<Action>,
}
impl Move {
    pub(super) const fn new(button: Button, name: &'static str, clip: Clip, what: What) -> Self {
        Self {
            button,
            name,
            clip,
            from: Place::Ground,
            what,
            needs: None,
        }
    }
    pub(super) const fn needs(self, held: Action) -> Self {
        Self {
            needs: Some(held),
            ..self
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
    /// A jump so many metres back.
    Hop(f32),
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
    /// The most metres that the body goes forward with it, after a foe who gives way. With `far`
    /// it is a run and no jump: it can still be steered, and goes on this far past its foe.
    pub step: f32,
    /// The teeth keep hold of whom they meet. See `What::Roll`.
    pub grips: bool,
}
impl Blow {
    /// A run that keeps up with whoever walks away meanwhile. The ogre throws its weight at a place.
    pub(super) fn hunts(&self, kind: Beast) -> bool {
        self.runs() && kind != Beast::Ogre
    }
    /// Its feet stay on the ground on the way to a foe far off.
    pub(super) fn runs(&self) -> bool {
        self.far > 0. && self.step > 0.
    }
    /// The most metres that the body goes forward with it after this wind-up.
    pub(super) fn stride(&self, kind: Beast, wind: f32, wild: bool) -> f32 {
        if self.far > 0. {
            return 0.;
        }
        if kind.strong() || self.way != Way::Front {
            return self.step;
        }
        let least = if wild && kind == Beast::Spider {
            DARTS
        } else {
            self.step
        };
        least.max(wind * (1. - SNAPS) * LUNGES)
    }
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

/// A hit that takes this share of its health and this many points at once breaks a blow that is not
/// down yet. The mob stands dazed for `DAZED` ticks, and no hit does it again before `STEADIES` more.
const JOLT: (f32, f32) = (0.08, 12.);
const DAZED: u32 = 30;
const STEADIES: u32 = 270;
impl Fighter {
    pub(crate) fn jolt(&mut self, p: &Actor, amount: f32, now: u32, n: &Balance) {
        let share = amount / self.most_health(n);
        // Drinking needs more calm than a blow, and no hit before counts against that.
        let drinks = (self.beast.as_ref())
            .is_some_and(|b| b.kind == Beast::Vampire && b.playing(Clip::Drink).is_some());
        // The same goes for a wild unicorn that heals itself.
        let heals = Beast::wild(self)
            && (self.beast.as_ref())
                .is_some_and(|b| b.kind == Beast::Unicorn && b.playing(Clip::Heal).is_some());
        let drinks = drinks || heals;
        let least = if drinks { SPILLS } else { JOLT.0 };
        if share < least || amount < JOLT.1 || p.hp <= 0. {
            return;
        }
        let (depth, g) = (self.depth, &self.gesture);
        let arms = matches!(g.action, Some(Action::Sword | Action::Bow)) && g.release == 0;
        let Some(b) = &mut self.beast else { return };
        // Nor does one keep hold of somebody then.
        let clings = (b.kind.clings() || b.kind == Beast::Scorpion) && b.grip.is_some();
        let open = if b.kind.upright() {
            arms
        } else {
            b.winds_up() || clings || heals
        };
        if b.kind.strong() || b.kind == Beast::Bear || now < b.steady && !drinks || !open {
            return;
        }
        b.steady = now + STEADIES;
        if b.kind.upright() {
            self.cancel();
        } else {
            b.breaks(p, depth);
        }
        self.stagger = self.stagger.max(DAZED);
    }
}
/// How far a push throws this body, against a person.
pub(crate) fn yields(kind: Body) -> f32 {
    // The troll and the spider queen stand like towers too: no blast throws them over, see `TOWERS`
    // in `play.rs`.
    let tower = |b| matches!(b, Beast::Troll | Beast::SpiderQueen);
    let most = |b: Beast| if tower(b) { 0.19 } else { 1. };
    kind.beast()
        .map_or(1., |b| (STEADY / b.model().mass).min(most(b)))
}

impl Beast {
    /// The number of the move on this key, for a body in this place. One that strikes to the rear is
    /// for what stands there.
    pub(super) fn on(self, key: Button, behind: bool, place: Place) -> Option<usize> {
        let all = self.row().moves;
        let rear = |i: &usize| {
            all[*i].clip == Clip::Backhand
                || matches!(all[*i].what, What::Blow(b) if b.way == Way::Rear && !b.sweep)
        };
        let mine = |i: &usize| {
            let m = &all[*i];
            // Out of the water it can jump at somebody.
            let surges = place == Place::Under && matches!(m.what, What::Blow(b) if b.far > 0.);
            let swoops = self == Beast::Owl && m.clip == Clip::Dive && place == Place::Ground;
            m.button == key
                && m.clip != Clip::Claw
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
    /// Hangs on to whom it holds and does not take them off their feet.
    pub(super) fn clings(self) -> bool {
        self == Beast::Wolf
    }
    /// What it does with somebody whom it has, and the seconds until then.
    pub(super) fn follows_up(self) -> Option<(usize, f32)> {
        let all = self.row().moves;
        if self == Beast::Scorpion {
            return Some((all.iter().position(|m| m.clip == Clip::Sting)?, POISED));
        }
        let roll = all.iter().position(|m| matches!(m.what, What::Roll))?;
        Some((roll, JAWS))
    }
    /// Uses the gait, equipment and attacks of a person.
    pub(crate) fn upright(self) -> bool {
        false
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
        let mut all = self.row().moves.iter().zip(&n.animal(self).moves);
        all.find(|(m, _)| m.needs == Some(weapon))
            .map(|(_, might)| might.damage)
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
    pub(super) fn snaps(&self, wild: bool) -> Option<[f32; 2]> {
        let [last, hit] = self.next_hit()?;
        let from = last + (hit - last) * SNAPS;
        (self.stride(wild)? > 0.).then_some([from, hit])
    }
    /// The hit before this moment of the clip, or its start, and the one that comes.
    pub(super) fn next_hit(&self) -> Option<[f32; 2]> {
        let act = self.act?;
        let hits = self.model().hits(act.clip);
        let i = hits.iter().position(|h| act.time < *h)?;
        Some([if i > 0 { hits[i - 1] } else { 0. }, hits[i]])
    }
    /// The most metres that the body goes forward with the blow that comes.
    pub(super) fn stride(&self, wild: bool) -> Option<f32> {
        let What::Blow(blow) = self.current()?.what else {
            return None;
        };
        let [last, hit] = self.next_hit()?;
        Some(blow.stride(self.kind, hit - last, wild))
    }
    /// The second of the clip from which the blow or shot that comes keeps its direction. A heavy
    /// one shows it for longer.
    pub(super) fn settles(&self) -> Option<f32> {
        let m = self.model();
        let clip = self.act?.clip;
        let [last, hit] = self.next_hit()?;
        let late = ((hit - last) * SETTLES).clamp(SETTLED[0], SETTLED[1]);
        match self.current()?.what {
            What::Blow(blow) if blow.far > 0. && !blow.runs() => Some(m.air(clip)[0] - SPRINGS),
            What::Upright(super::Upright::Arrow | super::Upright::Knife) => Some(hit - NOCKED),
            What::Blow(_) | What::Upright(_) | What::Web | What::Spit => Some(hit - late),
            What::Boss(skill) if skill.strikes() => Some(hit - late),
            _ => None,
        }
    }
    /// Radians a second at which it follows a foe at this distance with a blow. Its feet go along.
    /// Leaps and shots turn as it always does: whoever runs gets away from the place they aim at.
    pub(crate) fn follows(&self, far: f32, wild: bool) -> f32 {
        if wild && self.kind == Beast::Bull && self.galloping() {
            return VEERS;
        }
        if self.playing(Clip::Backhand).is_some() {
            return WHIRLS;
        }
        // Somebody gets round a crab while its pincers are shut.
        if wild && self.kind == Beast::Crab && self.playing(Clip::Guard).is_some() {
            return TURNS;
        }
        let near = matches!(
            self.current().map(|m| m.what),
            Some(What::Blow(blow)) if blow.far == 0. || blow.runs()
        );
        if !wild || !near {
            return self.turn();
        }
        // A bat keeps up with a sprint. Only a roll gets out of its way.
        let rushes = self.kind == Beast::Crab && self.playing(Clip::Pounce).is_some();
        let pace = if rushes || self.kind == Beast::Vampire && self.playing(Clip::Dash).is_some() {
            BANKS
        } else {
            WALKER
        };
        pace / far.max(1.2)
    }
    /// On its feet, with a blow or a throw that has not come yet.
    pub(super) fn winds_up(&self) -> bool {
        let Some((act, now)) = self.act.zip(self.current()) else {
            return false;
        };
        let m = self.model();
        let hit = m.hits(act.clip).first().copied().unwrap_or(0.);
        let up = m.air(act.clip)[0];
        let end = if up > 0. { hit.min(up) } else { hit };
        matches!(now.what, What::Blow(_) | What::Upright(_)) && act.time < end
    }
    /// Something else than its feet moves it along the ground.
    pub(crate) fn thrown(&self) -> bool {
        let time = self.act.map_or(0., |a| a.time);
        self.aloft()
            || self.galloping()
            || self.sides()
            || self.boss_rush()
            || self
                .snaps(false)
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
    /// While a move can still be aimed: 1 if the front turns there, -1 if the rear does. A mob whom
    /// somebody leads is not `wild`, though it keeps its mind.
    pub(crate) fn aims(&self, wild: bool) -> Option<f32> {
        if self.act.is_none() && self.squares(wild) {
            return Some(1.);
        }
        if self.kind == Beast::Bull
            && (self.act?.clip == Clip::ChargeStart || wild && self.galloping())
        {
            return Some(1.);
        }
        let side = match self.current()?.what {
            What::Blow(Blow {
                way: Way::Rear,
                sweep,
                ..
            }) => {
                // Whoever plays an animal swings the tail as it stands.
                if sweep && !wild {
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
        // A leap goes where it went off to, even past its foe.
        let leaps =
            matches!(self.current()?.what, What::Blow(blow) if blow.far > 0. && !blow.runs());
        if leaps && wild && self.aloft() {
            return None;
        }
        if let Some([_, until]) = m.hold(act.clip) {
            return (act.time < until).then_some(side);
        }
        let [last, _] = self.next_hit()?;
        (last == 0. || act.time > last + AGAIN).then_some(side)
    }
    /// It stands so firm that no push moves it.
    pub(crate) fn firm(&self) -> bool {
        let braced = self.act.filter(|_| {
            let what = self.current().map(|m| m.what);
            matches!(what, Some(What::Brace))
        });
        self.braced > 0
            || braced.is_some_and(|act| {
                let [from, to] = self.model().hold(act.clip).unwrap_or_default();
                (from * 0.6..=to).contains(&act.time)
            })
    }
    /// Whether it is a bat on its way to a foe. Whatever hits it then counts as always.
    pub(super) fn swoops(&self) -> bool {
        self.kind == Beast::Vampire
            && (self.act).is_some_and(|a| a.clip == Clip::Dash && FLITS.contains(&a.time))
    }
    /// A ghost that goes through walls and people and then touches somebody.
    pub(super) fn haunts(&self) -> bool {
        self.kind == Beast::Ghost && self.act.is_some_and(|a| a.clip == Clip::Dash)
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
                What::Blow(blow) => {
                    let b = self.state.play.as_ref().unwrap().fighters[id]
                        .beast
                        .as_ref();
                    if b.is_some_and(|b| b.haunts() && b.act.is_some_and(|a| a.time < GONE + 0.1)) {
                        self.cross(id, super::Upright::Pass);
                    } else {
                        self.mob_blow(id, number, blow);
                    }
                }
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
        // One that somebody leads only pinches.
        let play = self.state.play.as_ref().unwrap();
        let holds = blow.grips && (kind != Beast::Scorpion || Beast::wild(&play.fighters[id]));
        if let Some(&j) = met.first().filter(|_| holds) {
            self.seize(id, j, with);
        }
    }
    /// Teeth that met somebody keep hold, unless that is too heavy or stands firm.
    fn seize(&mut self, id: usize, j: usize, with: Action) {
        let mass = |p: &Actor| p.kind.beast().map_or(PERSON, |b| b.model().mass);
        let (p, q) = (&self.state.actors[id], &self.state.actors[j]);
        let fighters = &mut self.state.play.as_mut().unwrap().fighters;
        let clings = (p.kind.beast()).is_some_and(|b| b.clings() || b == Beast::Scorpion);
        let most = mass(p) * if clings { CLINGS } else { 0.8 };
        if q.hp <= 0. || mass(q) > most || fighters[j].firm() {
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
                // One on its feet is only jerked from side to side.
                None if kind.clings() => {
                    let way = (act.time * TAU * TEARS / kind.model().length(Clip::Roll)).cos();
                    q.velocity += p.dir.perp() * way * JERK * DT;
                }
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
            if !act.held && kind.clings() {
                self.let_go(id, j);
            } else if !act.held {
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
