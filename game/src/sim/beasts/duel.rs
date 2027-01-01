//! How some of the strong fight: like somebody who plays that body well. They keep the distance that
//! they want, walk round their foe with their face to them, step in for a few blows and out again,
//! and now and then get out of the way. `Style` says how each of them does that. Which blow comes is
//! up to the script in `assets/bosses`.
//!
//! They know only what they could see a moment ago, see `Duel::seen`. So nobody is read before
//! there is something to see, and whoever does something quick gets away with it.
use super::{
    Beast, Boss, Clip, Way,
    boss::Broken,
    mind::{Me, Mind, Thought},
    moves::{Move, What},
    pose::{Animal, Doing, Place},
};
use crate::sim::{
    Actor, DT, Kind, Spell,
    play::{Action, Fighter},
};
use glam::{Vec2, Vec3Swizzles};

/// Everything about the way one of them fights. Two numbers are the least and the most.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Style {
    /// Metres between the skins that it keeps between two strings.
    keeps: [f32; 2],
    /// Seconds there before it comes again.
    waits: [f32; 2],
    /// Share of its walk at which it goes round, and seconds until it changes side or pace.
    pace: f32,
    sides: [f32; 2],
    /// How often it only turns on the spot for a moment instead.
    stays: f32,
    /// Seconds until it understands what it sees.
    sees: [f32; 2],
    /// Shares of the cases in which it gets out of the way, and in which it goes for a mistake.
    dodges: f32,
    punishes: f32,
    /// How many must stand close before it gives way at all.
    yields: usize,
    /// How often a string has one, two and three blows, and how often the last one comes late.
    strings: [f32; 3],
    late: f32,
    /// How often it only comes up to its foe and goes back.
    feints: f32,
    /// Seconds after a blow or a spell before it can walk again. Anybody can hit it then.
    recovers: f32,
    /// Seconds for which it still stands after a string of one, two and three blows, and how often
    /// it steps back then.
    rests: [[f32; 2]; 3],
    leaves: f32,
}
/// Patient and heavy. He holds his ground with his front to his foe and lets them come.
const TROLL: Style = Style {
    keeps: [1.8, 3.2],
    waits: [1.8, 3.6],
    pace: 0.4,
    sides: [0.9, 1.9],
    stays: 0.55,
    sees: [0.28, 0.45],
    dodges: 0.12,
    punishes: 0.45,
    yields: 2,
    strings: [0.45, 0.42, 0.13],
    late: 0.3,
    feints: 0.1,
    recovers: 1.,
    rests: [[0.1, 0.4]; 3],
    leaves: 0.25,
};
/// A duelist. Each of his strings ends with a chance for whoever lived through it.
const DRACULA: Style = Style {
    keeps: [2.6, 4.4],
    waits: [0.8, 2.],
    pace: 0.7,
    sides: [0.8, 2.],
    stays: 0.,
    sees: [0.2, 0.34],
    dodges: 0.5,
    punishes: 0.75,
    yields: 0,
    strings: [0.3, 0.4, 0.3],
    late: 0.3,
    feints: 0.28,
    recovers: 0.65,
    rests: [[0.55, 0.65], [0.75, 0.85], [0.95, 1.1]],
    leaves: 0.7,
};
/// Never still, in from the side for a stab and out again. Most of what she begins is a feint.
const QUEEN: Style = Style {
    keeps: [2.9, 4.8],
    waits: [0.6, 1.8],
    pace: 0.95,
    sides: [0.7, 1.7],
    stays: 0.,
    sees: [0.2, 0.34],
    dodges: 0.32,
    punishes: 0.65,
    yields: 0,
    strings: [0.55, 0.35, 0.1],
    late: 0.2,
    feints: 0.35,
    recovers: 0.75,
    rests: [[0.15, 0.4]; 3],
    leaves: 0.85,
};
/// She never gives way and never pretends. She comes on slowly with her teeth towards her foe, and
/// her strings are long. Whoever shoots at her from afar brings her on sooner.
const DRAGON: Style = Style {
    keeps: [3.6, 5.6],
    waits: [1.4, 3.4],
    pace: 0.6,
    sides: [1.5, 3.],
    stays: 0.,
    sees: [0.3, 0.45],
    dodges: 0.,
    punishes: 0.6,
    yields: 0,
    strings: [0.45, 0.4, 0.15],
    late: 0.35,
    feints: 0.,
    recovers: 0.9,
    rests: [[0.5, 1.]; 3],
    leaves: 0.,
};

/// What can be seen of a foe. Each is one bit.
pub(super) const CASTS: u16 = 1;
pub(super) const HEALS: u16 = 1 << 1;
pub(super) const BLOCKS: u16 = 1 << 2;
pub(super) const ROLLS: u16 = 1 << 3;
/// A weapon comes at it, and a weapon that has come down.
pub(super) const SWINGS: u16 = 1 << 4;
pub(super) const SWUNG: u16 = 1 << 5;
pub(super) const TIRED: u16 = 1 << 6;
pub(super) const STANDS: u16 = 1 << 7;
pub(super) const BEHIND: u16 = 1 << 8;
/// Something flies at it, whoever sent it.
pub(super) const SHOT: u16 = 1 << 9;
/// Walks right up to it.
pub(super) const COMES: u16 = 1 << 10;
/// What a clever one makes use of, and what it gets out of the way of.
const MISTAKES: u16 = CASTS | HEALS | ROLLS | SWUNG | TIRED;
const THREATS: u16 = SWINGS | SHOT | COMES;
/// Ticks that it remembers. No `Style::sees` is longer.
const MEMORY: usize = 32;

/// Metres between the skins at which somebody is close, and from which it runs up to them.
pub(super) const CLOSE: f32 = 2.6;
const RUNS: f32 = 1.2;
/// Metres beyond its distance from which it first comes closer.
const AFAR: f32 = 4.;
/// Seconds that it comes in before it thinks again.
const COMING: f32 = 3.2;
/// Seconds of a quick step, and ticks between two of them.
const DODGE: [f32; 2] = [0.3, 0.45];
const AGAIN: u32 = 75;
/// Ticks between two questions to its script.
const ASKS: u32 = 6;
/// Seconds after a hit from which the next blow of a string may begin, and until when.
const LINKS: [f32; 2] = [0.2, 0.75];
/// How much longer it needs to recover from a blow with its whole body.
const HEAVY: f32 = 1.7;
/// Seconds in the air before it comes down on somebody, and after which it lands in any case. The
/// same least time counts for a thread.
const ALOFT: [f32; 2] = [1.1, 7.];
/// Metres from its foe at which it flies round.
const ROUND: f32 = 9.;
/// Ticks after a hit for which no blow of a foe counts as a miss.
const SORE: u32 = 40;
/// Ticks for which it keeps to a way after it turned back.
const BACK: u32 = 22;
/// Ticks after a quick step until the next one, unless it strikes in between.
const STEADY: u32 = 75;
/// Seconds that the queen waits before she comes to somebody in her web, and that she leaves them
/// alone after her stab.
const ENJOYS: [f32; 2] = [1., 1.4];
const LEAVES: [f32; 2] = [1.6, 2.6];
/// Ticks for which none of her webs catches somebody again who got free.
pub(super) const FREED: u32 = 360;
/// Blows after the first one in a string at most.
const STRUNG: u32 = 2;
/// Ticks without a clear line to its foe after which it goes round what is in between.
const HIDDEN: u32 = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Plan {
    /// At its distance, round the foe.
    Keep,
    /// Up to the foe. A feint ends just out of reach.
    In { feint: bool },
    /// Out of breath after a string.
    Rest,
    /// One quick step this way.
    Step(Vec2),
}
/// What it remembers of this duel.
#[derive(Clone, Copy, Debug)]
pub(super) struct Duel {
    pub(super) plan: Plan,
    /// Ticks left of the plan.
    left: u32,
    /// What there was to see in the last ticks, the newest first, and after how many it counts.
    past: [u16; MEMORY],
    delay: usize,
    /// What it knew in the tick before.
    knew: u16,
    /// Which way round and how fast, and the ticks until that changes.
    side: f32,
    turns: u32,
    gap: f32,
    /// Blows still to come in this string, and how many there were.
    pub(super) blows: u32,
    pub(super) done: u32,
    /// How many the last string had.
    strung: u32,
    /// Ticks by which it holds back the last one.
    late: u32,
    /// Ticks until it may step aside, ask its script and look for another foe again.
    again: u32,
    asks: u32,
    looks: u32,
    /// What the foe did last, and how often in a row.
    habit: (u16, u32),
    /// Who hurts it the most, and how sure it is of that.
    grudge: (usize, u32),
    /// Ticks for which it still feels the last hit.
    sore: u32,
    /// Strings that it spent on this foe.
    spent: u32,
    /// The mist takes it away from them, not behind them.
    flees: bool,
    /// Ticks since it left the ground.
    high: u32,
    /// The way it went, and the ticks until it may turn back again.
    went: (Vec2, u32),
    /// It comes in again after its step out of the way of a shot.
    presses: bool,
    /// Ticks until the next quick step.
    pub(super) steady: u32,
    /// Ticks since something came between it and its foe.
    hidden: u32,
    /// Its foe hangs in its web, and it has struck them there.
    netted: bool,
    stabbed: bool,
    /// Who stands behind it besides its foe, and for how many ticks.
    back: (usize, u32),
}
impl Default for Duel {
    fn default() -> Self {
        Self {
            plan: Plan::Keep,
            left: 20,
            past: [0; MEMORY],
            delay: 16,
            knew: 0,
            side: 1.,
            turns: 0,
            gap: 3.,
            blows: 0,
            done: 0,
            strung: 0,
            late: 0,
            again: 0,
            asks: 0,
            looks: 0,
            habit: (0, 0),
            grudge: (0, 0),
            sore: 0,
            spent: 0,
            flees: false,
            high: 0,
            went: (Vec2::ZERO, 0),
            presses: false,
            steady: 0,
            hidden: 0,
            netted: false,
            stabbed: false,
            back: (0, 0),
        }
    }
}
impl Duel {
    /// What it knows now: what there was to see when it was this long ago.
    pub(super) fn seen(&self) -> u16 {
        self.past[self.delay.min(MEMORY - 1)]
    }
    /// What there is to see in this tick, which it does not know yet.
    #[cfg(test)]
    pub(super) fn now(&self) -> u16 {
        self.past[0]
    }
    /// Something has stood between it and its foe for a moment.
    pub(super) fn hides(&self) -> bool {
        self.hidden > HIDDEN
    }
    pub(super) fn hurt_by(&mut self, id: usize) {
        self.sore = SORE;
        self.grudge = match self.grudge {
            (who, n) if who == id => (id, (n + 1).min(8)),
            (_, 0) => (id, 1),
            (who, n) => (who, n - 1),
        };
    }
}

impl Beast {
    pub(crate) fn style(self) -> Option<&'static Style> {
        match self {
            Self::Troll => Some(&TROLL),
            Self::Dracula => Some(&DRACULA),
            Self::SpiderQueen => Some(&QUEEN),
            Self::Dragon => Some(&DRAGON),
            _ => None,
        }
    }
    /// The blow that this one becomes if it follows another.
    pub(super) fn strings(self, i: usize) -> usize {
        let all = self.row().moves;
        let other = all.iter().position(|m| m.clip == Clip::Claw);
        other.filter(|_| all[i].clip == Clip::Striking).unwrap_or(i)
    }
}
impl Animal {
    /// Whether it faces whom it fights and not the way it walks.
    pub(super) fn squares(&self, wild: bool) -> bool {
        wild && self.place == Place::Ground
            && self.doing == Doing::Fighting
            && self.kind.style().is_some()
    }
    /// Whether the next blow of a string can begin now.
    pub(super) fn links(&self) -> bool {
        let strikes = self.current().is_some_and(|m| quick(&m.what));
        self.kind.style().is_some()
            && strikes
            && self.strung < STRUNG
            && self.act.is_some_and(|a| {
                let hit = self.model().hits(a.clip).last().copied().unwrap_or(0.);
                (hit + LINKS[0]..hit + LINKS[1]).contains(&a.time)
            })
    }
    /// Whether it has got its feet back after what it did, though its arms still come down.
    pub(super) fn recovered(&self) -> bool {
        let (Some(a), Some(how)) = (self.act, self.kind.style()) else {
            return false;
        };
        let m = self.model();
        let done = m.hits(a.clip).last().copied();
        let done = done.or_else(|| m.hold(a.clip).map(|h| h[1]));
        let heavy = self.current().is_none_or(|m| !quick(&m.what));
        let time = how.recovers * if heavy { HEAVY } else { 1. };
        a.number.is_some() && done.is_some_and(|t| a.time > t + time)
    }
}
/// A blow after which another one can follow. One with the whole body ends a string.
fn quick(what: &What) -> bool {
    matches!(what, What::Blow(b) if b.way == Way::Front && b.far == 0.)
}

fn heals(a: Option<Action>) -> bool {
    matches!(
        a,
        Some(Action::Cast(Spell::Mend | Spell::Link | Spell::Revive))
    )
}
impl Me<'_> {
    pub(super) fn style(&self) -> Option<&'static Style> {
        self.b.kind.style()
    }
    /// Metres between its skin and theirs.
    fn apart(&self, q: &Actor) -> f32 {
        q.at.distance(self.p.at) - self.p.radius() - q.radius()
    }
    /// Where he aims to get round to somebody behind his left side. The club is in his right hand,
    /// so he always whirls round to that side.
    pub(super) fn whirls(&self, q: &Actor) -> Option<Vec2> {
        let (p, to) = (self.p, q.at - self.p.at);
        let left = p.dir.perp_dot(to) < 0. && p.dir.dot(to) < 0.;
        left.then(|| p.at + p.dir.perp() * 5.)
    }
    /// How many stand close around it.
    pub(super) fn crowd(&self) -> usize {
        self.around(CLOSE)
    }
    /// How many are no further from its skin than this.
    pub(super) fn around(&self, far: f32) -> usize {
        let all = self.scene.people.iter().filter(|q| !q.wild);
        all.filter(|q| self.apart(&self.scene.s.actors[q.id]) < far)
            .count()
    }
    /// What there is to see in this tick.
    fn sight(&self, foe: usize) -> u16 {
        let (p, q) = (self.p, &self.scene.s.actors[foe]);
        let f: &Fighter = &self.scene.play.fighters[foe];
        let g = &f.gesture;
        let (to, live) = (q.at - p.at, g.release == 0);
        let gap = self.apart(q);
        let bit = |on: bool, bit: u16| if on { bit } else { 0 };
        let mut all = bit(self.flies_at(), SHOT) | bit(to.dot(p.dir) < 0., BEHIND);
        if !self.sees(q) {
            return all;
        }
        let arms = match g.action {
            None | Some(Action::Block | Action::Bow | Action::Cast(_)) => false,
            Some(_) => true,
        };
        let strikes = f.beast.as_ref().is_some_and(|b| b.striking().is_some());
        let faces = to.dot(q.dir) < -0.5 * to.length();
        let front = to.dot(p.dir) > 0.;
        let speed = -q.locomotion.dot(to.normalize_or(p.dir));
        all |= bit(
            live && matches!(g.action, Some(Action::Cast(_) | Action::Bow)) && !heals(g.action),
            CASTS,
        );
        all |= bit(live && heals(g.action), HEALS);
        all |= bit(live && g.action == Some(Action::Block), BLOCKS);
        all |= bit(f.roll > 0, ROLLS);
        all |= bit(
            (live && arms || strikes) && faces && front && gap < 2.4,
            SWINGS,
        );
        // A blow that hurt it was no mistake.
        let missed = self.b.mind.as_ref().is_none_or(|m| m.fight.duel.sore == 0);
        all |= bit(!live && arms && p.flinch <= 0. && missed, SWUNG);
        all |= bit(f.tired || f.broken, TIRED);
        all |= bit(q.locomotion.length() < 1., STANDS);
        all | bit(faces && front && speed > 2. && gap < 2., COMES)
    }
    /// Whether a shot or an arrow that it can see is about to hit it.
    fn flies_at(&self) -> bool {
        let p = self.p;
        let hits = |at: Vec2, way: Vec2| {
            let (to, way) = (p.at - at, way.normalize_or_zero());
            let along = to.dot(way);
            (0.5..14.).contains(&along)
                && (to - way * along).length() < p.radius() + 0.5
                && to.dot(p.dir) < 0.2 * to.length()
        };
        let s = self.scene.s;
        let shots = s.effects.iter().filter(|e| {
            let shot = matches!(e.kind, Kind::Shot(s) if !heals(Some(Action::Cast(s))));
            shot && e.owner != self.id
        });
        let arrows = self.scene.play.arrows.iter();
        let arrows = arrows.filter(|a| a.rest.is_none() && a.owner != self.id);
        shots.map(|e| (e.a, e.b)).any(|(at, way)| hits(at, way))
            || arrows
                .map(|a| (a.at.xz(), a.velocity.xz()))
                .any(|(at, way)| hits(at, way))
    }
    /// From 1 for a whole one to 3 for one that is nearly done.
    pub(super) fn phase(&self) -> u32 {
        let share = self.p.hp / self.scene.play.most_health(self.id);
        1 + u32::from(share <= 2. / 3.) + u32::from(share <= 1. / 3.)
    }
    /// How far its first blow reaches, from skin to skin.
    fn reaches(&self) -> f32 {
        self.b.kind.arm() - self.p.radius() - 0.2
    }
}

impl Mind {
    fn among(&mut self, [low, high]: [f32; 2]) -> f32 {
        low + (high - low) * self.roll()
    }
    /// Whom it goes for. It looks again when it is about to come in, and keeps its foe unless there
    /// is a reason: somebody closer, somebody who hurts it, heals, or is nearly done.
    pub(super) fn chooses(&mut self, me: &Me, how: &super::Fierce, foe: usize) -> Option<usize> {
        let busy = !matches!(self.fight.duel.plan, Plan::Keep) || !me.free();
        if self.fight.duel.looks > 0 || busy {
            return None;
        }
        self.fight.duel.looks = self.ticks(1.5, 3.5);
        let play = &me.scene.play;
        let whim: [f32; 4] = std::array::from_fn(|_| self.roll() * 3.);
        // The troll soon turns his back on whoever he cannot hurt, and strikes behind him then.
        let bored = if me.b.kind == Beast::Troll { 3. } else { 1.5 };
        let worth = |id: usize| {
            let (q, f) = (&me.scene.s.actors[id], &play.fighters[id]);
            let live = f.gesture.release == 0;
            let on = |is: bool, by: f32| if is { by } else { 0. };
            me.apart(q) - on(id == foe, 2.) - on(self.fight.duel.grudge.0 == id, 3.) - whim[id % 4]
                + on(id == foe, bored * self.fight.duel.spent as f32)
                - on(q.hp < play.most_health(id) * 0.4, 2.)
                - on(live && heals(f.gesture.action), 3.)
        };
        // From above it goes for somebody else than the one who stands before it.
        let above = |id: usize| {
            let (q, f) = (&me.scene.s.actors[id], &play.fighters[id]);
            let casts = f.gesture.release == 0 && f.gesture.action.is_some();
            let far = if me.b.place == Place::Air { 1. } else { 0.3 };
            whim[id % 4] - far * me.apart(q).min(16.) - if casts { 3. } else { 0. }
                + if id == foe { 2. } else { 0. }
        };
        let high = me.b.place != Place::Ground;
        let worth = |id: usize| if high { above(id) } else { worth(id) };
        let all: Vec<_> = me.notices(how).map(|q| (worth(q.1), q.1)).collect();
        let best = all.into_iter().min_by(|a, b| a.0.total_cmp(&b.0))?.1;
        (best != foe).then(|| {
            self.fight.duel.spent = 0;
            best
        })
    }
    /// The moves that it could begin now. In a string only another blow follows.
    fn choices(&self, me: &Me, q: &Actor, links: bool) -> Vec<usize> {
        let held = me.caught(self.prey().unwrap_or(me.id));
        // To somebody up on the edge of her pit she flies in every phase.
        let up = me.below(q);
        let fits = |i: usize| {
            let m: &Move = &me.row.moves[i];
            let second = m.clip == Clip::Claw;
            let first = if second { 0 } else { i };
            // One blow for whoever hangs in her web, and nothing else.
            let spared = self.fight.duel.netted
                && (self.fight.duel.stabbed || !matches!(m.what, What::Blow(_)));
            (links || me.free())
                && !spared
                && (!me.keeps_back(i) || up && matches!(m.what, What::Go(_)))
                && second == (links && me.b.kind.strings(0) != 0)
                && (!links || matches!(m.what, What::Blow(b) if b.far == 0. && b.way != Way::Round))
                && me.ready(first, q.at)
                && self.likes(me, m)
                && me.clears()
                && (me.b.place != Place::Ground || !lined(m.what) || me.meets(q) && !me.below(q))
                && me.fits(i, q, held, &self.fight)
        };
        (0..me.row.moves.len()).filter(|&i| fits(i)).collect()
    }
    /// It knows only after a moment that somebody is behind it.
    fn likes(&self, me: &Me, m: &Move) -> bool {
        let seen = self.fight.duel.seen();
        match m.what {
            _ if m.clip == Clip::Backhand => seen & BEHIND != 0,
            // Nobody throws something at somebody right before them.
            What::Boss(Boss::Ice) => {
                let foe = self.prey().map(|foe| &me.scene.s.actors[foe]);
                foe.is_none_or(|q| me.apart(q) > CLOSE)
            }
            // No second drink without a pause, and not from somebody who runs.
            What::Boss(Boss::Drink) => seen & (STANDS | HEALS | CASTS | TIRED) != 0,
            // Her web does not catch them yet.
            What::Boss(Boss::Field) => {
                let foe = self.prey();
                foe.is_none_or(|foe| me.b.freed.iter().all(|f| f.0 != foe))
            }
            What::Boss(Boss::Roar | Boss::Slam) => self.fight.last.is_none_or(|i| {
                let last = me.row.moves[i].what;
                !matches!(last, What::Boss(Boss::Roar | Boss::Slam))
            }),
            _ => true,
        }
    }
    /// What its script wants of them. Without one that works it takes any.
    fn asks(&mut self, me: &Me, choices: &[usize]) -> Option<usize> {
        if choices.is_empty() {
            return None;
        }
        let script = me.scene.controllers.map(|c| c.asks(me, choices));
        match script {
            Some(Ok(pick)) => pick,
            None | Some(Err(Broken)) => {
                let i = self.roll() * choices.len() as f32;
                choices.get(i as usize).copied()
            }
        }
    }
    /// Presses the key of this move.
    fn goes(&mut self, me: &Me, i: usize, links: bool, out: &mut Thought) {
        let how = me.style().unwrap();
        let m = &me.row.moves[i];
        self.fight.taps(m.button, i);
        if matches!(m.what, What::Breath(_)) {
            let time = self.ticks(1.5, 2.8);
            self.fight.holds(m.button, time);
        }
        self.vain = 0;
        out.pad.press = Some(m.button);
        if m.clip == Clip::Backhand
            && let Some(foe) = self.prey()
        {
            out.pad.aim = me.whirls(&me.scene.s.actors[foe]).unwrap_or(out.pad.aim);
        }
        let blow = matches!(m.what, What::Blow(_));
        let open = me.crowd() > 1 && self.roll() < 0.7;
        self.fight.duel.flees = matches!(m.what, What::Boss(Boss::Mist)) && open;
        if links {
            let d = &mut self.fight.duel;
            (d.blows, d.done) = (d.blows - 1, d.done + 1);
        } else {
            let [_, mut two, mut three] = how.strings;
            if me.phase() == 3 {
                (two, three) = (two * 1.2, three + 0.15);
            }
            let roll = self.roll();
            let more = u32::from(roll < two + three) + u32::from(roll < three);
            self.fight.duel.stabbed = self.fight.duel.netted;
            let strings = blow && !self.fight.duel.netted;
            self.fight.duel.blows = if strings { more } else { 0 };
            self.fight.duel.steady = 0;
            self.fight.duel.done = 1;
            self.fight.duel.spent += 1;
        }
        let waits = self.fight.duel.blows == 1 && self.roll() < how.late;
        self.fight.duel.late = if waits { self.ticks(0.12, 0.35) } else { 0 };
    }
    /// A new plan for so many seconds.
    fn plans(&mut self, plan: Plan, time: [f32; 2]) {
        self.fight.duel.plan = plan;
        self.fight.duel.left = self.ticks(time[0], time[1]).max(1);
    }
    /// One quick step, if there was something else since the last one.
    fn darts(&mut self, way: Vec2) -> bool {
        let can = self.fight.duel.steady == 0;
        if can {
            self.fight.duel.steady = STEADY;
            self.plans(Plan::Step(way), DODGE);
        }
        can
    }
    /// Back to its distance, which is another one each time.
    fn keeps_off(&mut self, me: &Me, how: &Style) {
        let phase = me.phase();
        let calm = match (me.b.kind, phase) {
            // The troll and the dragon get angry, and Dracula careful.
            (Beast::Troll, 3) => 0.55,
            (Beast::Dragon, 3) => 0.35,
            (_, 2) => 0.8,
            _ => 1.,
        };
        // She does not let anybody shoot at her from afar for long.
        let far = self.prey().map(|foe| me.apart(&me.scene.s.actors[foe]));
        let shot = me.b.kind == Beast::Dragon && far.is_some_and(|far| far > AFAR);
        // And the more there are around her, the angrier she is.
        let pressed = me.b.kind == Beast::Dragon && me.around(ROUND) > 2;
        let calm = calm
            * if shot {
                0.35
            } else if pressed {
                0.5
            } else {
                1.
            };
        self.plans(Plan::Keep, how.waits.map(|t| t * calm));
        let more = if me.b.kind == Beast::Dracula && phase == 3 {
            0.6
        } else {
            0.
        };
        self.fight.duel.gap = self.among(how.keeps) + more;
        self.fight.duel.done = 0;
        self.swings_round(how);
    }
    /// Another side or pace on its way round. It rather goes on the way it goes.
    fn swings_round(&mut self, how: &Style) {
        let turn = if self.roll() < 0.4 { -1. } else { 1. };
        let was = self.fight.duel.side.signum();
        let pace = self.among([0.45, 1.]);
        let stays = self.roll() < how.stays;
        self.fight.duel.side = was * turn * if stays { 0.001 } else { pace };
        self.fight.duel.turns = self.ticks(how.sides[0], how.sides[1]);
    }
    /// The way for a quick step out of this threat.
    fn way_out(&mut self, me: &Me, q: &Actor, threat: u16) -> Option<Vec2> {
        let ahead = (q.at - me.p.at).normalize_or(me.p.dir);
        let side = ahead.perp() * if self.roll() < 0.5 { 1. } else { -1. };
        // Past a shot it comes closer.
        let back = if threat & SHOT != 0 { -0.6 } else { 1.1 };
        let back = if me.b.kind == Beast::Troll && back > 1. {
            6.
        } else {
            back
        };
        let ways = [side, -side].map(|s| (s - ahead * back).normalize());
        ways.into_iter().find(|w| me.room(*w) > 2.)
    }

    /// The keys of a duel in this tick.
    pub(super) fn duel(&mut self, me: &Me, how: &Style, foe: usize, out: &mut Thought) {
        let (p, b, q) = (me.p, me.b, &me.scene.s.actors[foe]);
        let now = me.sight(foe);
        let d = &mut self.fight.duel;
        d.past.copy_within(0..MEMORY - 1, 1);
        d.past[0] = now;
        let seen = d.seen();
        let fresh = seen & !d.knew;
        d.knew = seen;
        for t in [
            &mut d.left,
            &mut d.again,
            &mut d.asks,
            &mut d.looks,
            &mut d.turns,
            &mut d.sore,
            &mut d.steady,
        ] {
            *t = t.saturating_sub(1);
        }
        if fresh != 0 {
            let what = fresh & (CASTS | SWUNG | HEALS);
            if what != 0 {
                let again = d.habit.0 == what;
                d.habit = (what, if again { d.habit.1 + 1 } else { 0 });
            }
        }
        // There are others who do not hide behind a shield.
        d.spent += u32::from(fresh & BLOCKS != 0);
        if fresh & (MISTAKES | THREATS) != 0 {
            // It is not always as quick.
            let time = self.among(how.sees);
            self.fight.duel.delay = (time / DT) as usize;
        }
        self.fight.turn = u32::from(matches!(self.fight.duel.plan, Plan::In { .. }));
        let netted = b.kind == Beast::SpiderQueen && me.caught(foe);
        if netted && !self.fight.duel.netted {
            // She looks at them first.
            self.plans(Plan::Rest, ENJOYS);
            self.fight.duel.stabbed = false;
        }
        self.fight.duel.netted = netted;
        if self.turns_back(me) {
            return;
        }
        let breathes = matches!(b.current().map(|m| m.what), Some(What::Breath(_)));
        let worth = self
            .fight
            .held()
            .is_none_or(|key| self.holds_on(me, key, q));
        if breathes && !worth {
            self.fight.lets_go();
            // Nobody is in its fire any longer.
            return;
        }
        if self.fight.holds_key(me, q, out) {
            return;
        }
        if b.playing(Clip::Mist).is_some() {
            let ahead = (q.at - p.at).normalize_or(p.dir);
            let side = ahead.perp() * self.fight.duel.side.signum();
            out.pad.aim = if self.fight.duel.flees {
                p.at + self.passage(me, false, |w| w.dot(side * 0.4 - ahead)) * 8.
            } else {
                q.at + side * 1.6
            };
        }
        let gap = me.apart(q);
        let goes_on = self.fight.duel.blows > 0 && b.links();
        if !b.free() && (goes_on || !b.recovered()) {
            self.strings(me, q, out);
            return;
        }
        self.fight.duel.blows = 0;
        if self.fight.duel.done > 0 {
            // The string is over, and it has to get its breath back.
            let last = self.fight.last.map(|i| me.row.moves[i].what);
            self.fight.duel.strung = std::mem::take(&mut self.fight.duel.done);
            if matches!(last, Some(What::Boss(Boss::Mist))) && !self.fight.duel.flees {
                self.plans(Plan::In { feint: false }, [1., 1.5]);
            } else if self.fight.duel.stabbed {
                self.plans(Plan::Rest, LEAVES);
                self.fight.duel.stabbed = self.fight.duel.netted;
            } else if !self.fight.duel.netted {
                let long = self.fight.duel.strung.clamp(1, 3) as usize;
                self.plans(Plan::Rest, how.rests[long - 1]);
            }
        }
        if b.place != Place::Ground {
            return self.hunts_above(me, q, gap, out);
        }
        self.fight.duel.high = 0;
        self.reacts(me, how, q, fresh, gap);
        if b.kind != Beast::SpiderQueen && me.caught(foe) && self.fight.duel.plan == Plan::Keep {
            self.fight.duel.left = 0;
        }
        self.decides(me, how, q, gap, out);
        if out.pad.press.is_none() {
            self.walks(me, how, q, gap, out);
        }
    }
    /// The troll goes for whoever stands behind him, once he has noticed them. That can also be
    /// right after a blow to the front.
    fn turns_back(&mut self, me: &Me) -> bool {
        let Some(blow) = me.row.moves.iter().position(|m| m.clip == Clip::Backhand) else {
            return false;
        };
        let close = me.scene.people.iter().filter(|q| !q.wild);
        let behind = close.map(|q| q.id).find(|&id| {
            let q = &me.scene.s.actors[id];
            q.hp > 0. && me.fits(blow, q, false, &self.fight)
        });
        let Some(id) = behind else {
            self.fight.duel.back.1 = 0;
            return false;
        };
        let d = &mut self.fight.duel;
        d.back = (id, if d.back.0 == id { d.back.1 + 1 } else { 0 });
        let links = me.b.links();
        if (d.back.1 as usize) < d.delay || !(me.free() || links) {
            return false;
        }
        d.back.1 = 0;
        if links {
            d.blows = d.blows.max(1);
        }
        // He has known for a moment that they are there.
        d.past = [BEHIND; MEMORY];
        (d.plan, d.left, d.asks, d.late, d.spent) = (Plan::Keep, 0, 0, 0, 0);
        self.wish = super::mind::Wish::Fight(id);
        true
    }
    /// On a thread it hangs still and picks somebody. In the air it flies round them, turns to one
    /// of them where there is room for it, and dives.
    fn hunts_above(&mut self, me: &Me, q: &Actor, gap: f32, out: &mut Thought) {
        self.fight.duel.high += 1;
        (self.fight.duel.plan, self.fight.duel.left) = (Plan::Keep, 0);
        let high = self.fight.duel.high as f32 * DT;
        let flies = me.b.place == Place::Air;
        if high > ALOFT[0] && self.fight.duel.asks == 0 {
            self.fight.duel.asks = ASKS;
            let choices = self.choices(me, q, false);
            if let Some(i) = self.asks(me, &choices) {
                return self.goes(me, i, false, out);
            }
            if flies && high > ALOFT[1] && me.b.next.is_none() {
                self.fight.duel.done = 1;
                out.pad.press = me.down();
                return;
            }
        }
        if !flies {
            return;
        }
        let ahead = (q.at - me.p.at).normalize_or(me.p.dir);
        if high > ALOFT[0] {
            out.pad.movement = ahead * if gap > ROUND { 1. } else { 0.35 };
            return;
        }
        let round = ahead.perp() * self.fight.duel.side.signum();
        let way = (round + ahead * ((gap - ROUND) * 0.3).clamp(-1., 1.)).normalize();
        (out.pad.movement, out.pad.aim) = (way, me.p.at + way * 10.);
    }
    /// The next blow of a string, if there is still somebody to hit.
    fn strings(&mut self, me: &Me, q: &Actor, out: &mut Thought) {
        if !me.b.links() || self.fight.duel.blows == 0 {
            return;
        }
        if self.fight.duel.late > 0 {
            self.fight.duel.late -= 1;
            return;
        }
        let choices = self.choices(me, q, true);
        // His third one is for a mistake.
        let third = me.b.kind == Beast::Dracula && self.fight.duel.done == 2;
        if third && self.fight.duel.seen() & MISTAKES == 0 {
            self.fight.duel.blows = 0;
            return;
        }
        match self.asks(me, &choices) {
            Some(i) => self.goes(me, i, true, out),
            // Nobody there any longer, so it stops early.
            None => self.fight.duel.blows = 0,
        }
    }
    /// Something new that it has understood.
    fn reacts(&mut self, me: &Me, how: &Style, q: &Actor, fresh: u16, gap: f32) {
        let rests = self.fight.duel.plan == Plan::Rest;
        let steps = matches!(self.fight.duel.plan, Plan::Step(_));
        if rests || steps || fresh == 0 {
            return;
        }
        let threat = fresh & THREATS;
        if threat != 0 && self.fight.duel.again == 0 && me.crowd() >= how.yields {
            // Whoever does the same thing all the time is easy to read.
            let used = self.fight.duel.habit.1.min(4) as f32 * 0.07;
            let worn = if me.b.kind == Beast::Dracula && me.phase() == 3 {
                0.12
            } else {
                0.
            };
            let comes = if threat == COMES { 0.5 } else { 1. };
            self.fight.duel.again = AGAIN / 2;
            if self.roll() < (how.dodges + used + worn) * comes
                && let Some(way) = self.way_out(me, q, threat)
            {
                let comes = self.fight.duel.plan == Plan::In { feint: false };
                if self.darts(way) {
                    self.fight.duel.again = AGAIN;
                    self.fight.duel.presses = comes && threat == SHOT;
                    return;
                }
            }
        }
        let keeps = self.fight.duel.plan == Plan::Keep;
        if fresh & MISTAKES != 0 && keeps && gap < 9. && self.roll() < how.punishes {
            self.fight.duel.left = 0;
            self.fight.duel.asks = 0;
        }
    }
    fn decides(&mut self, me: &Me, how: &Style, q: &Actor, gap: f32, out: &mut Thought) {
        match self.fight.duel.plan {
            Plan::Keep => {
                if gap > self.fight.duel.gap + AFAR {
                    // Somebody far off gets something thrown at them, or it comes.
                    if self.fight.duel.left > 0 {
                        self.fight.duel.left -= 1;
                    }
                }
                let crowd = me.b.kind == Beast::Troll && me.around(CLOSE * 1.5) > 1;
                if gap < me.reaches() || crowd {
                    // Nobody stands before it for long.
                    self.fight.duel.left = self.fight.duel.left.saturating_sub(1);
                }
                if self.fight.duel.turns == 0 {
                    self.swings_round(how);
                }
                if self.fight.duel.left > 0 {
                    return;
                }
                let choices = self.choices(me, q, false);
                if let Some(i) = self.asks(me, &choices) {
                    return self.goes(me, i, false, out);
                }
                let feint = gap > me.reaches() && self.roll() < how.feints;
                self.plans(Plan::In { feint }, [COMING * 0.8, COMING]);
                self.fight.duel.asks = 0;
            }
            Plan::In { feint } => {
                if self.fight.duel.turns == 0 {
                    self.swings_round(how);
                    self.fight.duel.turns = self.ticks(0.5, 0.9);
                }
                let there = gap < me.reaches() + 0.5;
                if gap > me.reaches() + RUNS && !me.f.tired {
                    // Whoever walks away from it does not get rid of it.
                    self.fight.duel.left = self.fight.duel.left.max((COMING * 0.5 / DT) as u32);
                }
                if feint && there {
                    let back = -(q.at - me.p.at).normalize_or(me.p.dir);
                    if !self.darts(back) {
                        self.keeps_off(me, how);
                    }
                } else if self.fight.duel.left == 0 {
                    self.keeps_off(me, how);
                } else if !feint && self.fight.duel.asks == 0 {
                    self.fight.duel.asks = ASKS;
                    let choices = self.choices(me, q, false);
                    if let Some(i) = self.asks(me, &choices) {
                        self.goes(me, i, false, out);
                    }
                }
            }
            Plan::Rest if self.fight.duel.left == 0 && self.fight.duel.netted => {
                // For one stab, while they still hang there.
                let time = if self.fight.duel.stabbed {
                    LEAVES
                } else {
                    [COMING; 2]
                };
                let plan = if self.fight.duel.stabbed {
                    Plan::Keep
                } else {
                    Plan::In { feint: false }
                };
                self.plans(plan, time);
            }
            Plan::Rest if self.fight.duel.left == 0 => {
                self.keeps_off(me, how);
                let ahead = (q.at - me.p.at).normalize_or(me.p.dir);
                let back = (ahead.perp() * self.fight.duel.side - ahead).normalize();
                let close = gap < self.fight.duel.gap && me.crowd() >= how.yields;
                if close && self.roll() < how.leaves && me.room(back) > 2. {
                    self.darts(back);
                }
            }
            Plan::Step(_) if self.fight.duel.left == 0 => {
                if std::mem::take(&mut self.fight.duel.presses) {
                    self.plans(Plan::In { feint: false }, [COMING * 0.8, COMING]);
                } else {
                    self.keeps_off(me, how);
                }
            }
            _ => {}
        }
    }
    /// Where its feet go. Its face stays on its foe.
    fn walks(&mut self, me: &Me, how: &Style, q: &Actor, gap: f32, out: &mut Thought) {
        let to = q.at - me.p.at;
        let ahead = to.normalize_or(me.p.dir);
        let (side, keeps) = (self.fight.duel.side, self.fight.duel.gap);
        let round = ahead.perp() * side;
        if self.down.is_some() && self.fight.duel.plan != Plan::Rest {
            // Down from the stairs first.
            let way = self.passage(me, false, |w| w.dot(ahead));
            (out.pad.movement, out.pad.sprint) = (way, true);
            return;
        }
        let blocked = gap > 1.5 && me.room(ahead) < gap.min(super::mind::AHEAD) - 0.6;
        // Something stands between them. After a moment it goes round that. From farther off it takes
        // the way that leads there.
        let hidden = blocked || !me.meets(q);
        self.fight.duel.hidden = if hidden {
            self.fight.duel.hidden + 1
        } else {
            0
        };
        let hidden = self.fight.duel.hides();
        let (way, sprint) = match self.fight.duel.plan {
            Plan::Rest => return,
            Plan::Step(way) => (way, true),
            _ if hidden && gap < 9. => {
                self.fight.duel.turns = self.fight.duel.turns.max(60);
                let way = self.passage(me, false, |w| w.dot(ahead + round * 1.2));
                (way, gap > 4.)
            }
            _ if blocked || hidden || !me.ground.free(me.p.at) => (self.way, gap > 4.),
            Plan::In { .. } => {
                // On a bend, and to and fro before somebody who shoots.
                let bend = (gap * 0.12).min(0.4);
                let way = (ahead + round * bend).normalize();
                (way, gap > me.reaches() + RUNS)
            }
            Plan::Keep => {
                let off = gap - keeps;
                // He holds his ground.
                let holds = me.b.kind == Beast::Troll && off < 1.2;
                let near = if off.abs() < 0.4 || holds {
                    0.
                } else {
                    (off * 0.7).clamp(-0.8, 1.6)
                };
                // Whoever presses it does not drive it straight back.
                let pace = how.pace.max(-near * 1.2);
                let way = (round * pace + ahead * near + self.shuns(me, q)).clamp_length_max(1.);
                (way, off > AFAR * 0.5)
            }
        };
        if gap > 9. && blocked {
            // A long way round something is walked like by anybody else.
            out.pad.aim = me.p.at + way * 10.;
        }
        let way = self.free_way(me, way, ahead);
        let quick = matches!(self.fight.duel.plan, Plan::Step(_));
        (out.pad.movement, out.pad.sprint) = (self.minds_way(me, way, quick), sprint);
    }
    /// Nobody turns back twice within a moment. Between two ways round a pillar it takes one.
    fn minds_way(&mut self, me: &Me, way: Vec2, quick: bool) -> Vec2 {
        let (went, left) = self.fight.duel.went;
        let back = way.dot(went) < 0.;
        if back && left > 0 && !quick && me.room(went) >= 0.6 {
            self.fight.duel.went.1 -= 1;
            return went * way.length();
        }
        let left = if back { BACK } else { left.saturating_sub(1) };
        if way.length() > 0.05 {
            self.fight.duel.went = (way.normalize(), left);
        }
        way
    }
    /// Away from the others who stand close.
    fn shuns(&self, me: &Me, q: &Actor) -> Vec2 {
        let others = me.scene.people.iter().filter(|o| !o.wild && o.at != q.at);
        let off = others.map(|o| me.p.at - o.at).filter(|o| o.length() < 4.);
        let off: Vec2 = off.map(|o| o / o.length_squared().max(1.)).sum();
        off.clamp_length_max(0.6)
    }
    /// This way, or the next best one if there is no room. Then it goes round the other way too.
    fn free_way(&mut self, me: &Me, way: Vec2, ahead: Vec2) -> Vec2 {
        let long = way.length();
        if long < 0.05 || me.room(way / long) >= 1. {
            return way;
        }
        // In a corner there is no room on the other side either.
        let other = ahead * way.dot(ahead) * 2. - way;
        if self.fight.duel.plan == Plan::Keep && me.room(other / long) >= 1.5 {
            self.fight.duel.side = -self.fight.duel.side;
            self.fight.duel.turns = self.fight.duel.turns.max(60);
        }
        self.passage(me, false, |w| w.dot(way / long)) * long
    }
}

/// What lands only where nothing stands in between.
fn lined(what: What) -> bool {
    let front = matches!(what, What::Blow(b) if b.way == Way::Front);
    front || matches!(what, What::Breath(_) | What::Boss(Boss::Ice))
}
