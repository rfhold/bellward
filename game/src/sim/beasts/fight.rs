//! How a mob fights. It takes any move from the table of its kind that would meet the foe from where
//! it stands, and presses the key. Those that hunt together go in by turns, and the others walk
//! around the foe meanwhile.
use super::{
    Beast, Fierce, Temper, Wing,
    mind::{AHEAD, Me, Mind, PAUSE, Thought, Wish, loud},
    moves::{Button, Cry, Way, What},
    pose::{Doing, Place},
};
use crate::sim::{
    Actor, Body, DT,
    ails::Ail,
    arrow::{DRAW, NOCK},
    level,
    play::{Action, CHEST},
    webs,
};
use glam::Vec2;

/// Ticks without a sight of the foe, and ticks of going in without one attack, until it lets go.
const LOST: u32 = 240;
const VAIN: u32 = 720;
/// Metres to one of its kind that fights from which it comes along without a call.
const BESIDE: f32 = 15.;
/// Ticks for which a key goes down, if nothing goes on for longer.
const TAP: u32 = 3;
/// Metres to the foe between which it shoots.
const SHOT: [f32; 2] = [5., 13.];
/// Metres past the chest at which fire from the mouth still burns.
const FLAMES: f32 = 6.5;
/// Metres from its middle within which it casts what goes all around it.
const AROUND: f32 = 5.;
/// Seconds between two blows of those who only defend themselves.
const TEMPER: [f32; 2] = [0.2, 0.6];
/// Ticks into a stroke of the foe at which a shield goes up, and for how long.
const REACTS: u32 = 7;
const GUARDS: [f32; 2] = [0.35, 0.8];
/// Metres around the foe in which one of its own kind is in the way of a leap.
const THRONG: f32 = 2.;
/// Share of the ticks in which a strong one does what it did last once more.
const AGAIN: f32 = 0.01;

/// What a mob remembers of its fight.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fight {
    /// Ticks left of its turn to go in. Without one it waits around the foe.
    pub turn: u32,
    /// Ticks until the next attack.
    wait: u32,
    /// Attacks that it still makes, in this turn or at all.
    pub(super) blows: u32,
    /// The move that it made last.
    last: Option<usize>,
    /// Ticks since it saw the foe, and of all its turns since its last attack.
    unseen: u32,
    vain: u32,
    /// The key that is down, and for how many ticks.
    key: Option<(Button, u32)>,
    /// Which way round the foe it goes, 1 or -1.
    side: f32,
}
impl Default for Fight {
    fn default() -> Self {
        Self {
            turn: 0,
            wait: 0,
            blows: 0,
            last: None,
            unseen: 0,
            vain: 0,
            key: None,
            side: 1.,
        }
    }
}
impl Fight {
    /// It has made all the attacks that it wanted to.
    pub fn over(&self) -> bool {
        self.blows == 0 && self.key.is_none()
    }
}
/// What it does while it does not strike.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stance {
    /// Goes up to the foe.
    In,
    /// Gets away from the foe before it comes again.
    Out,
    /// Walks around the foe.
    Ring,
    /// Stays and faces the foe.
    Hold,
}

impl Me<'_> {
    fn fierce(&self) -> Option<&'static Fierce> {
        match &self.row.temper {
            Temper::Fierce(how) => Some(how),
            _ => None,
        }
    }
    /// Whether nothing keeps it from the next move.
    fn free(&self) -> bool {
        let b = self.b;
        if b.kind.upright() {
            return self.f.recovery == 0 && self.f.gesture.action.is_none();
        }
        b.free() && b.rest == 0 && b.next.is_none()
    }
    /// Whether the key of this move would do it now, wherever the foe stands.
    fn ready(&self, i: usize, aim: Vec2) -> bool {
        let (b, m) = (self.b, &self.row.moves[i]);
        let n = &self.scene.play.balance;
        let might = n.animal(b.kind).moves[i];
        let behind = (aim - self.p.at).dot(self.p.dir) < 0.;
        let there = match m.what {
            What::Arm(action) => self.f.depth <= CHEST && self.f.hand_for(action, false).is_some(),
            What::Go(to) => b.kind.on(m.button, behind, b.place) == Some(i) && self.leads(to),
            _ => b.kind.on(m.button, behind, b.place) == Some(i),
        };
        there && b.rests[i] == 0 && self.f.able(might.stamina, n)
    }
    /// A strong one does not show at once all that it can do. What flies comes down in any case.
    fn keeps_back(&self, i: usize) -> bool {
        let Some(how) = self.fierce().filter(|_| self.b.place == Place::Ground) else {
            return false;
        };
        let whole = self.scene.play.balance.animal(self.b.kind).health;
        let share = self.p.hp / whole;
        let name = &self.row.moves[i].name;
        let [second, third] = how.later;
        share > 2. / 3. && second.contains(name) || share > 1. / 3. && third.contains(name)
    }
    /// One of its own kind stands closer in this direction.
    fn between(&self, to: Vec2, cos: f32) -> bool {
        let (far, way) = (to.length(), to.normalize_or(self.p.dir));
        self.scene.hunters.iter().any(|m| {
            let off = m.at - self.p.at;
            m.id != self.id && off.length() < far && off.dot(way) > off.length() * cos
        })
    }
    /// One of its own kind is on the straight way there, or would be where it lands.
    fn crowded(&self, goal: Vec2) -> bool {
        let (p, wide) = (self.p.at, self.p.radius() + 0.5);
        let way = goal - p;
        self.scene
            .hunters
            .iter()
            .filter(|m| m.id != self.id)
            .any(|m| {
                let along = (m.at - p).dot(way) / way.length_squared().max(0.01);
                let passes = (p + way * along.clamp(0., 1.)).distance(m.at) < wide;
                let (mine, other) = (p - goal, m.at - goal);
                let far = other.length();
                let side = mine.dot(other) / (mine.length() * far).max(0.01);
                let there = far < THRONG && side > -0.3 || far < AHEAD && m.leaps;
                passes || there || m.turn && side > 0.6 && far < mine.length()
            })
    }
    /// Ticks that a move takes.
    fn lasts(&self, i: usize) -> u32 {
        let (model, clip) = (self.b.model(), self.row.moves[i].clip);
        let seconds = if model.has(clip) {
            model.length(clip)
        } else {
            0.6
        };
        (seconds / DT) as u32
    }
    /// How near to the skin of somebody it goes to strike. From the edge of its reach the next push
    /// or step back would take them out of it.
    fn near(&self, reach: f32, q: &Actor) -> f32 {
        let touch = self.p.radius() + q.radius() * 0.4;
        (reach - 0.3).max(touch + 0.05)
    }
    /// Whether there is still somebody to fight.
    fn stands(&self, foe: usize) -> bool {
        let q = &self.scene.s.actors[foe];
        q.hp > 0. && q.kind != Body::Gone
    }
    /// All whom it would go for, with the metres to them.
    fn notices(&self, how: &Fierce) -> impl Iterator<Item = (f32, usize)> {
        let (p, lurks) = (self.p, self.b.place == Place::Thread);
        let people = self.scene.people.iter();
        let strange = people.filter(|q| !q.wild && q.kind != Some(self.b.kind));
        strange.filter_map(move |q| {
            let to = q.at - p.at;
            let d = to.length();
            let behind = to.dot(p.dir) < -0.3 * d;
            let quiet = how.near * if behind { 0.6 } else { 1. };
            let near = if lurks {
                self.drop_range()
            } else {
                quiet + (self.row.hearing - quiet).max(0.) * loud(q.speed)
            };
            let there = d < self.scene.play.fighters[q.id].noticed(near)
                && level(
                    crate::terrain::TERRAIN.over(q.at, q.lift),
                    crate::terrain::TERRAIN.over(self.p.at, self.floor()),
                )
                && q.at.distance(self.herd.at) < how.far * 0.9
                && self.sees(&self.scene.s.actors[q.id]);
            there.then_some((d, q.id))
        })
    }
    /// Whether it is caught in teeth or threads.
    fn caught(&self, foe: usize) -> bool {
        self.scene.play.fighters[foe].ails.has(Ail::Hold)
    }
    /// Whether this move would meet somebody who stands there.
    fn fits(&self, i: usize, q: &Actor, held: bool) -> bool {
        let (p, m) = (self.p, &self.row.moves[i]);
        let model = self.b.model();
        let [rear, front] = model.reach;
        let to = q.closest(p.at) - p.at;
        // From the middle of its body to the skin of the foe.
        let gap = to.length() - q.radius() * 0.6;
        let ahead = to.normalize_or(p.dir).dot(p.dir);
        match m.what {
            What::Hoof(hoof) => hoof.fits(self, q, gap, ahead),
            What::Wing(Wing::Roar) => to.length() < super::wings::ROAR && self.sees(q),
            What::Blow(blow) if self.b.kind == Beast::Owl => {
                ahead > 0.75 && gap < blow.far && self.sees(q)
            }
            What::Boss(skill) => skill.fits(gap, ahead, held),
            What::Go(Place::Thread) => self.b.kind == Beast::SpiderQueen && gap < 6.,
            What::Blow(blow) => {
                let past = |usual: f32| model.tip(m.clip).unwrap_or(usual) + blow.reach;
                match blow.way {
                    Way::Front if blow.far > 0. => {
                        // To where they will be as it lands.
                        let hit = model.hits(m.clip).first().copied().unwrap_or(0.);
                        let there = q.at + q.locomotion * hit;
                        let jump = there.distance(p.at) - past(front) + blow.reach * 0.5;
                        let far = blow.far * 0.25..blow.far + blow.reach * 0.5;
                        let way = (there - p.at).normalize_or(p.dir);
                        way.dot(p.dir) > 0.85
                            && far.contains(&jump)
                            && self.room(way) >= jump.min(AHEAD)
                            && !self.crowded(there)
                    }
                    Way::Front => {
                        let near = self.near(past(front), q);
                        ahead > 0.75 && gap < near && !self.between(to, blow.cos)
                    }
                    Way::Rear => {
                        // A tail hits all but the front. Hooves turn there first.
                        let side = if blow.sweep { -blow.cos - 0.15 } else { -0.2 };
                        ahead < side && gap < past(-rear) - 0.05
                    }
                    Way::Round if blow.far > 0. => gap < blow.far + blow.reach * 0.5,
                    Way::Round => gap < blow.reach * 0.8,
                }
            }
            What::Web | What::Spit => {
                // Whoever walks away has to be in reach when it gets there.
                let hit = model.hits(m.clip).first().copied().unwrap_or(0.);
                let there = q.at + q.locomotion * (hit + gap / webs::PACE);
                let far = 2.2..webs::RANGE - 0.8;
                let near = far.contains(&gap) && there.distance(p.at) < far.end;
                near && ahead > 0.7
                    && (!held || matches!(m.what, What::Spit))
                    && !self.between(to, 0.95)
            }
            What::Breath(_) => (front..front + FLAMES).contains(&gap) && ahead > 0.85,
            What::Cast(_) => gap < AROUND && ahead > 0.5,
            What::Upright(u) => {
                u.fits(gap, ahead)
                    && (u.strike().is_none() || self.sees(q) && !self.between(to, 0.97))
            }
            What::Cry(Cry::Call, _) if self.b.kind == Beast::Werewolf => gap > 4.,
            What::Go(Place::Air) if self.b.kind == Beast::Vampire => gap > 8.,
            What::Go(Place::Air) => self.fierce().is_some(),
            What::Arm(Action::Bow) => {
                let far = SHOT[0] * 0.5..SHOT[1] + 2.;
                far.contains(&gap) && ahead > 0.8 && !self.between(to, 0.97)
            }
            What::Arm(Action::Sword) => {
                gap < Action::Sword.reach() * 0.95 && ahead > 0.75 && !self.between(to, 0.7)
            }
            _ => false,
        }
    }
    /// Whether the foe begins to strike in this very tick, so that it is asked once for each blow.
    fn threatened(&self, foe: usize) -> bool {
        let (q, f) = (&self.scene.s.actors[foe], &self.scene.play.fighters[foe]);
        let to = self.p.at - q.at;
        let faces = to.dot(q.dir) > to.length() * 0.6;
        let close = to.length() < 3.6 + q.radius() + self.p.radius();
        let begins = match f.beast.as_ref().filter(|b| !b.kind.upright()) {
            Some(b) => b
                .striking()
                .is_some_and(|t| (t / DT).round() as u32 == REACTS),
            None => {
                let g = &f.gesture;
                let arms = !matches!(g.action, None | Some(Action::Block | Action::Cast(_)));
                arms && g.release == 0 && g.age == REACTS
            }
        };
        faces && close && begins
    }
    /// Whether it stands with a bow in its hands.
    fn shoots(&self) -> bool {
        self.b.kind.upright() && self.f.hand_for(Action::Bow, false).is_some()
    }
}
impl Mind {
    /// Strikes back for a while.
    pub(super) fn defend(&mut self, me: &Me, foe: usize) {
        let calm = matches!(me.row.temper, Temper::Calm);
        let new = !matches!(self.wish, Wish::Fight(_));
        self.wish = Wish::Fight(foe);
        if new {
            self.fight = Fight::default();
        }
        // Whoever is stubborn does not run after two blows.
        let (blows, left) = if calm { (6, [8., 13.]) } else { (1, [4., 7.]) };
        self.fight.blows = blows + (self.roll() * 2.) as u32;
        self.left = self.ticks(left[0], left[1]);
        let bray = me
            .row
            .moves
            .iter()
            .position(|m| matches!(m.what, What::Cry(..)));
        if new
            && calm
            && let Some(i) = bray
            && self.roll() < 0.4
        {
            self.call(me, i);
        }
    }
    /// What those want who go for others.
    pub(super) fn hunt(&mut self, me: &Me, how: &Fierce, hurt: Option<usize>) {
        if let Some(by) = hurt {
            self.struck(me, how, by);
        }
        // A cry of fright drives them off for a moment, but nothing with hands and nothing big.
        let timid = !me.b.kind.upright() && me.b.model().mass < 120.;
        if timid
            && !matches!(self.wish, Wish::Flee(..))
            && let Some(at) = self.called_off(me)
        {
            self.run(at, 2);
            self.left = self.ticks(1.5, 2.5);
        }
        match self.wish {
            Wish::Flee(from, _) if self.left > 0 => return self.flee(me, from),
            Wish::Flee(..) => (self.wish, self.left) = (Wish::Rest, 0),
            Wish::Fight(foe) => {
                let other = self.nearer(me, how, foe);
                let foe = other.or_else(|| self.turns_on(me, how)).unwrap_or(foe);
                self.wish = Wish::Fight(foe);
                if self.keeps(me, how, foe) {
                    self.queue(me, how, foe);
                    return self.steer(me, how, foe);
                }
                if me.stands(foe) {
                    self.truce = self.ticks(5., 8.);
                    return self.walk_on(me);
                }
                // It has won, and looks for the next one.
                (self.wish, self.left) = (Wish::Rest, self.ticks(1., 3.));
            }
            _ => {}
        }
        if self.truce == 0
            && let Some(foe) = self.notice(me, how).or_else(|| self.joins(me, how))
        {
            self.begin(me, foe);
            self.queue(me, how, foe);
            return self.steer(me, how, foe);
        }
        if !self.goes_on(me) {
            self.prowl(me, how);
        }
    }
    /// Somebody hurt it.
    fn struck(&mut self, me: &Me, how: &Fierce, by: usize) {
        let (p, q) = (me.p, &me.scene.s.actors[by]);
        let far = q.at.distance(p.at);
        let home = q.at.distance(me.herd.at);
        let reaches = me.sees(q) && home < how.far + 4. && far < me.row.sight;
        if let Wish::Fight(foe) = self.wish {
            let now = me.scene.s.actors[foe].at.distance(p.at);
            if foe != by && reaches && far < now * 0.8 {
                self.wish = Wish::Fight(by);
            }
            if foe != by || reaches {
                return;
            }
        }
        if self.dives(me, far) {
            return;
        }
        if reaches && (self.truce == 0 || far < how.near * 0.6) {
            self.truce = 0;
            self.begin(me, by);
        } else {
            // It cannot get at them, so it gets out of their sight.
            self.run(q.at, 2);
        }
    }
    /// Somebody whom it goes for.
    fn notice(&self, me: &Me, how: &Fierce) -> Option<usize> {
        let near = me.notices(how).min_by(|a, b| a.0.total_cmp(&b.0));
        near.map(|q| q.1)
    }
    /// A strong one is there for all who came. It turns on somebody else now and then.
    fn turns_on(&mut self, me: &Me, how: &Fierce) -> Option<usize> {
        let begins = self.fight.turn == 0 && self.fight.wait == 0 && self.fight.key.is_none();
        if how.later[0].is_empty() || !begins || !me.free() || self.roll() > 0.5 {
            return None;
        }
        let all: Vec<_> = me.notices(how).collect();
        let i = (self.roll() * all.len() as f32) as usize;
        all.get(i).map(|q| q.1)
    }
    /// The foe of one of its kind who fights close by or calls.
    fn joins(&self, me: &Me, how: &Fierce) -> Option<usize> {
        if !matches!(me.b.kind, Beast::Wolf | Beast::Werewolf) {
            return None;
        }
        let calls = me.scene.play.cries.iter().filter(|c| {
            c.by != me.id
                && c.kind == me.b.kind
                && c.what == Cry::Call
                && c.at.distance(me.p.at) < c.reach
        });
        let beside =
            me.scene.hunters.iter().filter(|m| {
                m.id != me.id && m.kind == me.b.kind && m.at.distance(me.p.at) < BESIDE
            });
        calls
            .filter_map(|c| c.foe)
            .chain(beside.filter_map(|m| m.foe))
            .find(|&foe| {
                me.stands(foe) && me.scene.s.actors[foe].at.distance(me.herd.at) < how.far * 0.9
            })
    }
    /// Somebody else who stands much closer than its foe.
    fn nearer(&self, me: &Me, how: &Fierce, foe: usize) -> Option<usize> {
        if self.fight.key.is_some() || !me.b.free() {
            return None;
        }
        let far = me.scene.s.actors[foe].at.distance(me.p.at);
        let other = self.notice(me, how).filter(|&other| other != foe)?;
        let near = me.scene.s.actors[other].at.distance(me.p.at);
        (near < far * 0.55).then_some(other)
    }
    fn begin(&mut self, me: &Me, foe: usize) {
        if matches!(self.wish, Wish::Fight(now) if now == foe) {
            return;
        }
        let side = if self.roll() < 0.5 { 1. } else { -1. };
        self.wish = Wish::Fight(foe);
        self.fight = Fight {
            side,
            ..Fight::default()
        };
        // The first of a pack calls those who are too far off to see it.
        let kind = me.b.kind;
        let howl = |m: &super::Move| matches!(m.what, What::Cry(Cry::Call, _));
        let Some(i) = me.row.moves.iter().position(howl) else {
            return;
        };
        let mut pack = (me.scene.hunters.iter()).filter(|m| m.id != me.id && m.kind == kind);
        let first = pack.clone().all(|m| m.foe != Some(foe));
        let far = pack.any(|m| m.foe.is_none() && m.at.distance(me.p.at) > BESIDE);
        if first && far {
            self.call(me, i);
        }
    }
    fn call(&mut self, me: &Me, i: usize) {
        if me.free() && me.ready(i, me.p.at + me.p.dir) {
            self.fight.key = Some((me.row.moves[i].button, TAP));
        }
    }
    /// Whether it still goes for this one.
    fn keeps(&mut self, me: &Me, how: &Fierce, foe: usize) -> bool {
        let (p, q) = (me.p, &me.scene.s.actors[foe]);
        let sees = me.sees(q);
        self.fight.unseen = if sees { 0 } else { self.fight.unseen + PAUSE };
        me.stands(foe)
            && self.fight.unseen < LOST
            && self.fight.vain < VAIN
            && p.at.distance(me.herd.at) < how.far
            && q.at.distance(p.at) < me.row.sight * 1.5
    }
    /// Takes a turn to go in, if not too many of its kind do already.
    fn queue(&mut self, me: &Me, how: &Fierce, foe: usize) {
        let kind = me.b.kind;
        let all = (me.scene.hunters.iter())
            .filter(|m| kind == Beast::Wolf && m.kind == kind && m.foe == Some(foe));
        let (mut rank, mut count, mut inside) = (0, 0, 0);
        for m in all.filter(|m| m.id != me.id) {
            rank += usize::from(m.id < me.id);
            inside += usize::from(m.turn && (self.fight.turn == 0 || m.id < me.id));
            count += 1;
        }
        if inside >= how.turns {
            self.fight.turn = 0;
            return;
        }
        // In each round of thoughts one of them may, so no two take the last place at once.
        let round = (me.scene.s.tick / PAUSE) as usize;
        if self.fight.turn == 0 && self.fight.wait == 0 && round % (count + 1) == rank {
            self.fight.turn = self.ticks(5., 8.);
            self.fight.blows = 1 + (self.roll() * 2.) as u32;
        }
    }
    fn stance(&self, me: &Me, foe: usize, far: f32) -> Stance {
        let Some(how) = me.fierce() else {
            return Stance::Hold;
        };
        let goes = self.fight.turn > 0 && self.fight.blows > 0;
        if goes && me.caught(foe) {
            // Now they cannot get away.
            Stance::In
        } else if self.fight.wait > 0 && how.darts && far < how.ring * 0.9 {
            Stance::Out
        } else if !goes || self.fight.wait > 0 && how.darts {
            Stance::Ring
        } else {
            Stance::In
        }
    }
    /// Looks for the way that belongs to its stance.
    fn steer(&mut self, me: &Me, how: &Fierce, foe: usize) {
        let (p, q) = (me.p, &me.scene.s.actors[foe]);
        let to = q.at - p.at;
        let (far, ahead) = (to.length(), to.normalize_or(p.dir));
        self.way = match self.stance(me, foe, far) {
            Stance::In | Stance::Hold => self.passage(me, false, |way| way.dot(ahead)),
            Stance::Out => self.passage(me, false, |way| 0.5 * way.dot(p.dir) - way.dot(ahead)),
            Stance::Ring => {
                // Away from the next one of the pack on its way around, and from walls and water.
                let round = |side: f32| -ahead.perp() * side;
                let next = |side: f32| {
                    let mates = (me.scene.hunters.iter()).filter(|m| m.id != me.id);
                    let mut ahead = mates.filter(|m| m.foe == Some(foe)).map(|m| m.at - p.at);
                    ahead.any(|off| off.length() < 2.6 && off.dot(round(side)) > 0.4)
                };
                let side = self.fight.side;
                if next(side) || me.room(round(side)) < 1. {
                    self.fight.side = -side;
                }
                let way =
                    round(self.fight.side) - ahead * ((how.ring - far) * 0.7).clamp(-1.5, 1.5);
                let way = way.normalize_or(p.dir);
                self.passage(me, false, |w| w.dot(way))
            }
        };
    }
    /// The keys of a fight in this tick.
    pub(super) fn strike(&mut self, me: &Me, foe: usize, out: &mut Thought) {
        let (p, b, q) = (me.p, me.b, &me.scene.s.actors[foe]);
        let to = q.at - p.at;
        out.doing = Doing::Fighting;
        out.pad.aim = self.aim(me, q);
        out.glance = -p.dir.angle_to(to.normalize_or(p.dir));
        if b.kind == Beast::Vampire && b.place == Place::Air {
            out.pad.movement = to.normalize_or(p.dir) * (to.length() / 5.).clamp(0.15, 1.);
            if me.free() && to.length() < 4. && me.leads(Place::Ground) {
                out.pad.press = me.key(Place::Ground);
            }
            return;
        }
        if b.human_shape() {
            out.pad.press = Some(Button::One);
            return;
        }
        let free = me.free();
        let fierce = me.fierce().is_some();
        self.fight.turn = self.fight.turn.saturating_sub(1);
        self.fight.vain += u32::from(self.fight.turn > 0);
        if let Some((key, left)) = self.fight.key.take() {
            if left > 0 && self.holds_on(me, key, q) {
                self.fight.key = Some((key, left - 1));
                out.pad.press = Some(key);
            }
            // Otherwise the key is up for this tick, or the next press would not count.
        } else if self.fight.wait > 0 {
            self.fight.wait -= u32::from(free);
        } else if free && self.fight.blows > 0 && (self.fight.turn > 0 || !fierce) {
            if let Some(i) = self.pick(me, q, me.caught(foe)) {
                self.take(me, i, out);
            }
        }
        if self.fight.key.is_none() && me.threatened(foe) {
            if self.roll() < 0.55 {
                self.guard(me, out);
            } else if b.kind == Beast::Crab
                && free
                && let Some(i) = me
                    .row
                    .moves
                    .iter()
                    .position(|m| matches!(m.what, What::Wing(Wing::Step)))
                && me.ready(i, out.pad.aim)
            {
                self.take(me, i, out);
            }
        }
        if b.free() && !b.silent() {
            self.step(me, foe, out);
        }
    }
    /// One of the moves that fit. Those that need a long rest are taken when they can be, but a
    /// strong one always has some of them ready, and shows all that it can do.
    fn pick(&mut self, me: &Me, q: &Actor, held: bool) -> Option<usize> {
        let might = &me.scene.play.balance.animal(me.b.kind).moves;
        // A tail reaches nearly everybody. A strong one turns to its foe first, and can do more then.
        let strong = me.fierce().is_some_and(|how| !how.later[0].is_empty());
        let (mut best, mut sum) = (None, 0.);
        let mut choices = vec![];
        for (i, m) in might.iter().enumerate() {
            if me.keeps_back(i) || !me.ready(i, q.at) || !me.fits(i, q, held) {
                continue;
            }
            if me.b.kind == Beast::Imp && me.row.moves[i].clip == super::Clip::Burst {
                return Some(i);
            }
            let again = strong && m.rest > 0 && self.fight.last == Some(i);
            if again && self.roll() > AGAIN {
                continue;
            }
            let weight = if strong { 1. } else { 1. + m.rest as f32 * DT };
            if strong {
                choices.push(i);
            }
            sum += weight;
            if self.roll() * sum < weight {
                best = Some(i);
            }
        }
        if !choices.is_empty()
            && let Some(controllers) = me.scene.controllers
        {
            controllers.pick(me, &choices).or(best)
        } else {
            best
        }
    }
    fn take(&mut self, me: &Me, i: usize, out: &mut Thought) {
        let m = &me.row.moves[i];
        let down = match m.what {
            What::Breath(_) => self.ticks(1.5, 2.8),
            What::Blow(blow) if blow.grips => self.ticks(1.6, 4.),
            What::Arm(Action::Bow) => NOCK + DRAW + 2 + self.ticks(0., 0.3),
            // Held for longer, a sword strikes once more.
            What::Arm(_) => self.ticks(0.05, 0.75),
            _ => TAP,
        };
        self.fight.key = Some((m.button, down));
        self.fight.last = Some(i);
        out.pad.press = Some(m.button);
        let [low, high] = me.fierce().map_or(TEMPER, |how| how.pause);
        self.fight.wait = self.ticks(low, high);
        if matches!(m.what, What::Web) {
            // Whoever is caught has to be met before the threads tear.
            self.fight.wait = 0;
        } else {
            self.fight.blows = self.fight.blows.saturating_sub(1);
        }
        self.fight.vain = 0;
        if self.fight.blows == 0 {
            // Nobody takes its place before this move is over.
            self.fight.turn = self.fight.turn.min(me.lasts(i));
        }
    }
    /// Raises a shield, or stands firm.
    fn guard(&mut self, me: &Me, out: &mut Thought) {
        let shield = |m: &super::Move| {
            matches!(
                m.what,
                What::Arm(Action::Block) | What::Brace | What::Wing(Wing::Guard)
            )
        };
        let Some(i) = me.row.moves.iter().position(shield) else {
            return;
        };
        if me.free() && me.ready(i, out.pad.aim) && !me.f.broken {
            let button = me.row.moves[i].button;
            self.fight.key = Some((button, self.ticks(GUARDS[0], GUARDS[1])));
            out.pad.press = Some(button);
        }
    }
    /// Whether there is still a reason to keep this key down.
    fn holds_on(&self, me: &Me, key: Button, q: &Actor) -> bool {
        let (p, b) = (me.p, me.b);
        let Some((act, now)) = b.act.zip(b.current()) else {
            return true;
        };
        if now.button != key {
            return true;
        }
        match now.what {
            What::Blow(blow) if blow.grips => {
                let hit = b.model().hits(now.clip).first().copied().unwrap_or(0.);
                act.time < hit + 0.1 || b.grip.is_some()
            }
            What::Breath(_) => {
                let to = q.at - p.at;
                let far = to.length() - b.model().reach[1];
                q.hp > 0. && far < FLAMES + 2. && to.dot(p.dir) > to.length() * 0.4
            }
            _ => true,
        }
    }
    /// Where it aims: at where the foe will be once teeth, threads or an arrow get there. Whoever
    /// changes their way in the meantime gets away.
    fn aim(&self, me: &Me, q: &Actor) -> Vec2 {
        let far = q.at.distance(me.p.at);
        if !me.shoots() {
            let Some((act, now)) = me.b.act.zip(me.b.current()) else {
                return q.at;
            };
            let hit = me.b.model().hits(now.clip).first().copied();
            let time = match now.what {
                What::Web | What::Spit => far / webs::PACE,
                What::Upright(super::Upright::Blink) => {
                    return me.p.at + (me.p.at - q.at).normalize_or(me.p.dir) * 4.;
                }
                What::Upright(_) => far / super::upright::SPEED,
                What::Blow(_) => (hit.unwrap_or(0.) - act.time).max(0.),
                _ => 0.,
            };
            return q.at + q.locomotion * time;
        }
        // Nobody hits with every arrow.
        let sway = (me.scene.s.tick as f32 * 0.021 + me.id as f32).sin() * 0.025;
        let to = q.at + q.locomotion * (far / 30.) - me.p.at;
        me.p.at + Vec2::from_angle(sway).rotate(to)
    }
    /// Where it goes between two attacks.
    fn step(&mut self, me: &Me, foe: usize, out: &mut Thought) {
        let (p, q) = (me.p, &me.scene.s.actors[foe]);
        let to = q.at - p.at;
        let (far, ahead) = (to.length(), to.normalize_or(p.dir));
        let ease = me.row.paces[0] / me.row.paces[1];
        let skin = q.closest(p.at).distance(p.at) - q.radius() * 0.6;
        // So little that it turns on the spot.
        let turn = |way: Vec2| way * 0.05;
        if me.b.place == Place::Ground && !me.ground.free(p.at) {
            // Out of the water or the house first, whatever the foe does.
            out.pad.movement = self.way;
            return;
        }
        if me.shoots() {
            let clear = me.sees(q);
            out.pad.movement = if far > SHOT[1] || !clear {
                self.way
            } else if far < SHOT[0] {
                -ahead
            } else {
                Vec2::ZERO
            };
            return;
        }
        let rear =
            |m: &super::Move| matches!(m.what, What::Blow(b) if b.way == Way::Rear && !b.sweep);
        if me.fierce().is_none() && me.row.moves.iter().any(rear) {
            // Hooves point at whoever is close. It does not go after anybody.
            let spits = me.row.moves.iter().any(|m| matches!(m.what, What::Spit));
            let faces = me.f.stamina < 20. || spits && skin > me.b.kind.arm() - 0.05;
            out.pad.movement = turn(if faces || far > 5. { ahead } else { -ahead });
            return;
        }
        let stands = me.b.kind.upright();
        let near = if stands {
            me.b.kind.arm() * 0.85
        } else {
            // Close enough for the shorter blows too, e.g. the sting behind the pincers.
            let reach = me
                .row
                .moves
                .iter()
                .filter_map(|m| match m.what {
                    What::Blow(b) if b.way == Way::Front && b.far == 0. => {
                        Some(me.b.model().tip(m.clip)? + b.reach)
                    }
                    _ => None,
                })
                .fold(me.b.kind.arm(), f32::min);
            me.near(reach, q)
        };
        let darts = me.fierce().is_some_and(|how| how.darts);
        match self.stance(me, foe, far) {
            Stance::Out => (out.pad.movement, out.pad.sprint) = (self.way, true),
            Stance::Ring => {
                let ring = me.fierce().map_or(0., |how| how.ring);
                let late = far > ring + 2.5;
                out.pad.movement = self.way * if late { 1. } else { ease.max(0.45) };
                out.pad.sprint = far > ring + 6.;
            }
            Stance::In | Stance::Hold if skin > near => {
                let straight = far < 3.5 && me.b.place == Place::Ground;
                out.pad.movement = if straight { ahead } else { self.way };
                out.pad.sprint = far > 4. || darts && skin > near + 0.4;
            }
            _ if me.b.kind == Beast::Crab && p.dir.dot(ahead) < 0.995 => {
                out.pad.movement = turn(-ahead.perp());
            }
            _ if !stands && p.dir.dot(ahead) < 0.995 => out.pad.movement = turn(ahead),
            _ => {}
        }
    }
}

#[test]
fn a_dragon_seldom_repeats_its_breath_when_the_rest_ends() {
    use super::{Beast, ground::Ground, mind::Scene};
    use crate::sim::Server;

    let mut s = Server::sandbox(35);
    s.loose(Beast::Dragon, &[1]);
    let (actors, _) = s.stage();
    actors[1].at = Vec2::ZERO;
    actors[1].dir = Vec2::X;
    actors[0].at = Vec2::X * (Beast::Dragon.model().reach[1] + 5.5);
    let scene = Scene::of(s.snapshot());
    let f = &scene.play.fighters[1];
    let b = f.beast.as_ref().unwrap();
    let mut mind = b.mind.clone().unwrap();
    let me = Me {
        id: 1,
        p: &scene.s.actors[1],
        f,
        b,
        row: b.kind.row(),
        herd: &scene.play.herds[mind.home],
        ground: Ground::of(b.kind, &scene.play.land),
        scene: &scene,
    };
    let foe = &scene.s.actors[0];
    let breath = me
        .row
        .moves
        .iter()
        .position(|m| m.name == "breath")
        .unwrap();
    assert!(me.ready(breath, foe.at) && me.fits(breath, foe, false));
    assert_eq!(mind.pick(&me, foe, false), Some(breath));
    mind.fight.last = Some(breath);
    let repeated = (0..2000)
        .filter(|_| mind.pick(&me, foe, false) == Some(breath))
        .count();
    assert!((1..80).contains(&repeated), "{repeated} repeats");
}
