//! How a mob fights. It takes any move from the table of its kind that would meet the foe from where
//! it stands, and presses the key. Those that hunt together go in by turns, and the others walk
//! around the foe meanwhile.
use super::{
    Beast, Fierce, Temper, Wing,
    mind::{AHEAD, Me, Mind, PAUSE, Thought, Wish, loud},
    moves::{Button, Cry, GONE, POISED, WALKER, Way, What},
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
/// Ticks for which a hurt drives it on past its bounds, and how many metres it goes there at most.
const VEXED: u32 = 300;
const CHASE: f32 = 18.;
/// Metres up to which a strong one goes for whoever hurt it, for as many ticks after each hurt. A
/// bow reaches as far. What it notices by itself has nothing to do with this.
const WRATH: f32 = 44.;
const WROTH: u32 = 600;
/// So many times it is hurt or hides without one attack in between, until it gives up.
const BAFFLED: u32 = 3;
/// Metres higher than the dragon at which somebody is out of reach of her teeth and her fire. From
/// the first on she still tries, but not for long if there is a rock in between.
const ABOVE: [f32; 2] = [2., 4.];
/// Ticks for which a strong one hangs on its thread and waits for somebody below, and how many if it
/// is hurt there. Going up takes 80 of them.
const ALOFT: u32 = 360;
const STUNG: u32 = 150;
/// Metres from which it is still on its way to its foe.
const FAR: f32 = 12.;
/// Ticks without a step under fire until it looks for cover.
const STUCK: u32 = 150;
/// Seconds that it looks ahead beyond the moment from which its blow keeps its direction.
const AHEAD_OF: f32 = 0.08;
/// Radians a second at which it takes a foe to walk round at most.
const BENDS: f32 = 4.;
/// Metres a second of an arrow.
const ARROW: f32 = 34.;
/// Metres before the body at which an arrow leaves the string.
const STRING: f32 = 1.2;
/// Metres by which an arrow stays short of the place ahead of a walker. It still hits whoever walks
/// on, and sooner whoever turns back.
const SHORT: f32 = 0.15;
/// A sword comes down that many ticks after it was raised.
const RAISED: u32 = 8;
/// Seconds from the raising of a sword to its blow.
const SWING: f32 = 0.22;
/// Ticks between two springs with a sword.
const LUNGE: u32 = 100;
/// Metres to one of its kind that fights from which it comes along without a call.
const BESIDE: f32 = 15.;
/// Seconds of the way of a foe that count for whether a long run is worth it.
const KEEPS_UP: f32 = 0.5;
/// Seconds from the start of a haunt to the touch.
const HAUNTS: f32 = 1.2;
/// Seconds of the way of a foe for which a ghost comes out ahead of them.
const SHOWS: f32 = 0.35;
/// Seconds from the start of a vampire's mist to the claw after it.
const FLANKS: f32 = 1.2;
/// Metres that a vampire keeps from whoever ran out of its claw.
const SWOOPS: f32 = 7.;
/// Metres before its prey at which a werewolf waits, and how fast it has to come for a leap.
const CUTS: f32 = 5.;
const COMES: f32 = 1.;
/// Angle to the way of their prey at which two of them wait.
const FLANK: f32 = 0.5;
/// Ticks that a vampire stays in the air at most.
const FLIGHT: u32 = 20;
/// Metres a second at which somebody still counts as standing, for one that wants to drink.
const STANDS: f32 = 1.;
/// Stamina that a scorpion, or a werewolf that cuts off the way, does not spend on running.
const SAVES: f32 = 40.;
/// Seconds from the start of a blink to the burst after it.
const BURSTS: f32 = 0.55;
/// Metres that a werewolf leaps past the place where its prey will be.
const PAST: f32 = 0.6;
/// Metres to the foe at which a bear roars.
const ROARS: f32 = 3.5;
/// Cosine of the angle to the foe within which it does.
const FACES: f32 = 0.8;
/// Metres at which a thief with its loot has to fight.
const CLUTCHES: f32 = 3.;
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
/// Cosine of the angle at the foe under which two that go in at once are too close together.
const PARTS: f32 = 0.35;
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
    pub last: Option<usize>,
    /// Ticks since it saw the foe, and of all its turns since its last attack.
    unseen: u32,
    vain: u32,
    /// Ticks left in which it remembers a hurt.
    vexed: u32,
    /// The same for hurts from its foe only, and who that was.
    stung: (usize, u32),
    /// Where it was when it last got on, and the ticks since.
    stuck: (Vec2, u32),
    /// It gets well until it is whole or fights again.
    pub(super) mends: bool,
    /// Ticks until it may spring again.
    lunge: u32,
    /// What it aims at once it has committed itself.
    fixed: Option<Vec2>,
    /// The last way of the foe, and the radians a second at which it bends.
    bends: (Vec2, f32),
    /// The key that is down, and for how many ticks.
    key: Option<(Button, u32)>,
    /// Which way round the foe it goes, 1 or -1.
    side: f32,
    /// An imp blinks off, and not behind its foe. A crocodile goes back to the water.
    away: bool,
    /// Ticks that a vampire has been in the air.
    flown: u32,
    /// The foe of a bear or a vampire sprinted out of its last blow.
    ran: bool,
    pub(super) duel: super::duel::Duel,
    /// They sprinted out of a vampire's claw or drink. It keeps off and waits until it can swoop.
    wary: bool,
    /// A crab has closed its pincers since its last blow.
    shut: bool,
}
impl Fight {
    /// Back on its feet it goes for its foe at once.
    pub(super) fn rises(&mut self) {
        (self.turn, self.wait, self.blows, self.key) = (420, 0, 2, None);
    }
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
            vexed: 0,
            stung: (0, 0),
            stuck: (Vec2::INFINITY, 0),
            mends: false,
            lunge: 0,
            fixed: None,
            bends: (Vec2::ZERO, 0.),
            key: None,
            side: 1.,
            away: false,
            flown: 0,
            wary: false,
            duel: Default::default(),
            shut: false,
            ran: false,
        }
    }
}
impl Fight {
    /// Its last move was the burst of an imp, after which it gets away.
    fn bursts(&self, me: &Me) -> bool {
        let last = self.last.map(|i| me.row.moves[i].clip);
        last == Some(super::Clip::Burst)
    }
    /// The key of this move goes down, once.
    pub(super) fn taps(&mut self, key: Button, i: usize) {
        (self.key, self.last, self.vain) = (Some((key, TAP)), Some(i), 0);
    }
    /// The same for a longer time.
    pub(super) fn holds(&mut self, key: Button, time: u32) {
        self.key = Some((key, time));
    }
    pub(super) fn held(&self) -> Option<Button> {
        self.key.map(|k| k.0)
    }
    pub(super) fn lets_go(&mut self) {
        self.key = None;
    }
    /// Whether a key is still down.
    pub(super) fn holds_key(&mut self, me: &Me, q: &Actor, out: &mut Thought) -> bool {
        let Some((key, left)) = self.key.take() else {
            return false;
        };
        if left > 0 && q.hp > 0. && me.p.hp > 0. {
            self.key = Some((key, left - 1));
            out.pad.press = Some(key);
        }
        // Otherwise the key is up for this tick, or the next press would not count.
        true
    }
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

impl Fight {
    /// Where the foe will be, if it walks on as it does now, on a straight way or round. Nobody
    /// reckons with a sprint.
    fn foretold(&self, p: &Actor, q: &Actor, time: f32) -> Vec2 {
        self.leads(p, q, time, WALKER)
    }
    /// Metres that it keeps from its foe while it waits.
    fn ring(&self, how: &Fierce) -> f32 {
        if self.wary { SWOOPS } else { how.ring }
    }
    /// Where the foe will be, for whoever moves at this pace at most.
    fn leads(&self, p: &Actor, q: &Actor, time: f32, most: f32) -> Vec2 {
        let (v, w) = (q.locomotion.clamp_length_max(most), self.bends.1);
        // Whoever walks right at it comes to stand before it, not behind it.
        let (to, touch) = (q.at - p.at, p.radius() + q.radius());
        let along = -to.dot(v) / v.length_squared().max(0.01);
        let beside = (to + v * along).length();
        let time = if along > 0. && beside < touch {
            let sooner = (touch * touch - beside * beside).sqrt() / v.length().max(0.1);
            time.min((along - sooner).max(0.))
        } else {
            time
        };
        if w.abs() < 0.05 {
            return q.at + v * time;
        }
        let (sin, cos) = (w * time).sin_cos();
        q.at + (v * sin + v.perp() * (1. - cos)) / w
    }
}
impl Me<'_> {
    /// Metres that a leap finds free. Out of the water it goes farther than anybody of its kind walks.
    fn runway(&self, way: Vec2) -> f32 {
        if self.b.kind != Beast::Crocodile {
            return self.room(way);
        }
        let steps = (1..=(AHEAD / super::mind::STEP) as usize)
            .map(|k| self.p.at + way * (k as f32 * super::mind::STEP));
        let free = steps.take_while(|at| self.ground.beyond(*at));
        free.count() as f32 * super::mind::STEP
    }
    pub(super) fn paces(&self) -> [f32; 3] {
        self.row.wild.unwrap_or(self.row.paces)
    }
    fn fierce(&self) -> Option<&'static Fierce> {
        self.b.kind.fierce()
    }
    /// Whether nothing keeps it from the next move.
    pub(super) fn free(&self) -> bool {
        let b = self.b;
        if b.kind.upright() {
            return self.f.recovery == 0 && self.f.gesture.action.is_none();
        }
        b.free() && b.rest == 0 && b.next.is_none()
    }
    /// Whether the key of this move would do it now, wherever the foe stands.
    pub(super) fn ready(&self, i: usize, aim: Vec2) -> bool {
        let (b, m) = (self.b, &self.row.moves[i]);
        let n = &self.scene.play.balance;
        let might = n.animal(b.kind).moves[i];
        let behind = (aim - self.p.at).dot(self.p.dir) < 0.;
        let there = match m.what {
            What::Arm(action) => self.f.depth <= CHEST && self.f.hand_for(action, false).is_some(),
            What::Go(to) => b.kind.on(m.button, behind, b.place) == Some(i) && self.leads(to),
            What::Blow(_) if b.kind == Beast::Scorpion && m.clip == super::Clip::Dash => {
                b.place == Place::Ground && self.leads(Place::Sand)
            }
            _ => b.kind.on(m.button, behind, b.place) == Some(i),
        };
        there && self.f.holds(m) && b.rests[i] == 0 && self.f.able(might.stamina, n)
    }
    /// A strong one does not show at once all that it can do. What flies comes down in any case.
    pub(super) fn keeps_back(&self, i: usize) -> bool {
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
    /// A trunk or a rock stands on the straight way there, where it would take an arrow.
    fn covered(&self, to: Vec2) -> bool {
        let (p, all) = (self.p.at, &self.scene.s.actors);
        let (far, way) = (to.length(), to.normalize_or(self.p.dir));
        crate::sim::land::around(Some(&self.scene.play.land), all.len(), p, p + to, 1.)
            .into_iter()
            .filter(|&j| !all[j].kind.living() && all[j].hp > 0.)
            .any(|j| {
                let off = all[j].at - p;
                (0. ..far).contains(&off.dot(way))
                    && off.perp_dot(way).abs() < all[j].radius() + 0.1
            })
    }
    /// Whether a blow or a throw from here gets to them, past walls, edges and rocks.
    pub(super) fn meets(&self, q: &Actor) -> bool {
        self.sees(q) && !self.covered(q.at - self.p.at)
    }
    /// They stand up on the edge of her pit, where only her wings take her.
    pub(super) fn below(&self, q: &Actor) -> bool {
        let high = q.lift - self.p.lift;
        let tried = self.b.mind.as_ref().is_some_and(|m| m.fight.duel.hides());
        let most = if tried { ABOVE[0] } else { ABOVE[1] };
        self.b.kind == Beast::Dragon && high > most
    }
    /// One of its own is in a leap that ends on its side of this foe.
    fn lands(&self, foe: Vec2) -> bool {
        let mine = (self.p.at - foe).normalize_or_zero();
        !self.b.kind.strong()
            && (self.scene.hunters.iter())
                .filter(|m| m.id != self.id && m.leaps && m.at.distance(foe) < AHEAD)
                .any(|m| (m.at - foe).normalize_or_zero().dot(mine) > -0.3)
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
                let comes = if m.turn && !self.b.kind.strong() {
                    THRONG * 1.75
                } else {
                    THRONG
                };
                let there = far < comes && side > -0.3 || far < AHEAD && m.leaps;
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
    /// A crab comes with its side ahead, so it stops early and turns. Its pinch goes the rest of the
    /// way.
    fn early(&self) -> f32 {
        if self.b.kind == Beast::Crab { 0.3 } else { 0. }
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
    pub(super) fn notices(&self, how: &Fierce) -> impl Iterator<Item = (f32, usize)> {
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
    pub(super) fn caught(&self, foe: usize) -> bool {
        self.scene.play.fighters[foe].ails.has(Ail::Hold)
    }
    /// Whether this move would meet somebody who stands there.
    pub(super) fn fits(&self, i: usize, q: &Actor, held: bool, fight: &Fight) -> bool {
        let (p, m) = (self.p, &self.row.moves[i]);
        let model = self.b.model();
        let [rear, front] = model.reach;
        let to = q.closest(p.at) - p.at;
        // From the middle of its body to the skin of the foe.
        let gap = to.length() - q.radius() * 0.6;
        let ahead = to.normalize_or(p.dir).dot(p.dir);
        match m.what {
            // It needs to see nobody for that.
            What::Upright(super::Upright::Pass) => (1. ..3.).contains(&gap),
            What::Blow(_) if self.b.kind == Beast::Ghost && m.clip == super::Clip::Dash => {
                (2.5..super::upright::THROUGH - 1.5).contains(&gap)
            }
            What::Hoof(hoof) => hoof.fits(self, q, gap, ahead),
            // Whoever falters has to be close enough for the next blow.
            // It turns to its foe first.
            What::Wing(Wing::Roar) => gap < ROARS && ahead > FACES && self.sees(q),
            What::Blow(blow) if self.b.kind == Beast::Owl => {
                ahead > 0.75 && gap < blow.far && self.sees(q)
            }
            // With several around it, it gets away from them.
            What::Boss(super::Boss::Mist) if self.crowd() > 1 => gap < 9.,
            What::Boss(skill) => skill.fits(gap, ahead, held),
            What::Blow(_) if m.clip == super::Clip::Backhand => {
                ahead < -0.2 && gap < self.b.kind.arm()
            }
            What::Go(Place::Thread) => self.b.kind == Beast::SpiderQueen && gap < 6.,
            What::Blow(blow) => {
                let past = |usual: f32| model.tip(m.clip).unwrap_or(usual) + blow.reach;
                let hit = model.hits(m.clip).first().copied().unwrap_or(0.);
                let later = fight.foretold(p, q, hit);
                match blow.way {
                    Way::Front if blow.far > 0. => {
                        // To where they will be as it lands.
                        let there = if self.b.kind.strong() {
                            q.at + q.locomotion * hit
                        } else if blow.hunts(self.b.kind) {
                            fight.foretold(p, q, KEEPS_UP)
                        } else {
                            later
                        };
                        let jump = there.distance(p.at) - past(front) + blow.reach * 0.5;
                        // It keeps some of its leap for a foe who sets off only now.
                        let most = if self.b.kind.strong() { 1. } else { 0.8 };
                        // After its flash a unicorn needs only a short run, and so does a crab.
                        let short = matches!(self.b.kind, Beast::Unicorn | Beast::Crab);
                        let least = if short { 0.15 } else { 0.25 };
                        let far = blow.far * least..blow.far * most + blow.reach * 0.5;
                        // It still turns before it goes off, but not to somebody behind it.
                        let seen = if self.b.kind.strong() {
                            there
                        } else {
                            fight.foretold(p, q, hit - model.air(m.clip)[0])
                        };
                        let way = (seen - p.at).normalize_or(p.dir);
                        // It would fly past somebody who stands right before it.
                        let room = if self.b.kind == Beast::Crab { 0.1 } else { 0.5 };
                        let apart = self.b.kind.strong() || gap > past(front) + room;
                        way.dot(p.dir) > 0.85
                            && apart
                            && far.contains(&jump)
                            && self.runway((there - p.at).normalize_or(p.dir)) >= jump.min(AHEAD)
                            && !self.crowded(there)
                    }
                    Way::Front => {
                        // Those with a style step into it, see `snaps`.
                        let step = self.style().map_or(0., |_| blow.step * 0.7);
                        let near = self.near(past(front), q) + self.early() + step;
                        // Nor may one of its own stand beside the foe, where the blow still reaches.
                        let most = if self.b.kind.strong() {
                            0.
                        } else {
                            past(front) + blow.step + self.p.radius()
                        };
                        let all = to.normalize_or(p.dir) * to.length().max(most);
                        let clear = !self.between(all, blow.cos) && !self.lands(q.at);
                        // Whoever is on the way out of its reach is not worth a blow.
                        let hit = model.hits(m.clip).first().copied().unwrap_or(0.);
                        let away = q.locomotion.dot(to.normalize_or(p.dir)).max(0.) * hit;
                        let stays = self.b.kind.strong()
                            || gap + away < past(front) + blow.stride(self.b.kind, hit, true);
                        ahead > 0.75 && gap < near && clear && stays
                    }
                    Way::Rear => {
                        // A tail hits all but the front. Hooves turn there first.
                        let side = if blow.sweep {
                            -blow.cos - 0.15
                        } else if self.b.kind.strong() {
                            -0.2
                        } else {
                            -0.75
                        };
                        let stays = !blow.sweep || self.b.kind.strong() || {
                            // It cannot turn this one after anybody.
                            let to = later - p.at;
                            to.dot(p.dir) < -blow.cos * to.length()
                                && to.length() - q.radius() * 0.6 < past(-rear)
                        };
                        ahead < side && gap < past(-rear) - 0.05 && stays
                    }
                    Way::Round if blow.far > 0. => gap < blow.far + blow.reach * 0.5,
                    Way::Round => {
                        let then = later.distance(p.at) - q.radius() * 0.6;
                        gap < blow.reach * 0.8 && (self.b.kind.strong() || then < blow.reach)
                    }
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
            What::Breath(_) => {
                // Hers reaches as far as she keeps it up, see `holds_on`.
                let far = self.style().map_or(FLAMES, |_| FLAMES + 1.9);
                (front..front + far).contains(&gap) && ahead > 0.85
            }
            What::Cast(_) => gap < AROUND && ahead > 0.5,
            What::Upright(super::Upright::Blink) if !fight.bursts(self) => {
                (2.5..super::upright::BEHIND - 1.5).contains(&gap) && self.sees(q)
            }
            // Out of the way of a spell, and to the side of whoever casts it.
            What::Upright(super::Upright::Mist) => {
                let foe = self.b.mind.as_ref().and_then(|m| m.prey());
                let casts = foe.is_some_and(|foe| {
                    let g = &self.scene.play.fighters[foe].gesture;
                    matches!(g.action, Some(Action::Cast(_)))
                });
                casts && super::Upright::Mist.fits(gap, ahead) && self.sees(q)
            }
            What::Upright(u) => {
                u.fits(gap, ahead)
                    && (u.strike().is_none()
                        || self.sees(q) && !self.between(to, 0.97) && !self.covered(to))
            }
            // The first of a pack calls the others, once.
            What::Cry(Cry::Call, _) if self.b.kind == Beast::Werewolf => {
                let foe = self.b.mind.as_ref().and_then(|m| m.prey());
                let mut mates = self.scene.hunters.iter().filter(|m| m.id != self.id);
                let hunted =
                    mates.any(|m| m.kind == self.b.kind && m.foe == foe && (m.turn || m.begun));
                gap > 4. && fight.last.is_none() && !hunted
            }
            What::Go(Place::Air) if self.b.kind == Beast::Vampire => gap > 10.,
            What::Go(Place::Air) => self.fierce().is_some(),
            What::Arm(Action::Bow) => {
                let far = SHOT[0] * 0.5..SHOT[1] + 2.;
                far.contains(&gap) && ahead > 0.8 && !self.between(to, 0.97)
            }
            What::Arm(Action::Sword) => {
                // Whoever backs away is farther off when the blade comes down.
                let away = q.locomotion.dot(to.normalize_or(p.dir)).max(0.) * SWING;
                gap + away < Action::Sword.reach() * 0.9 && ahead > 0.75 && !self.between(to, 0.7)
            }
            _ => false,
        }
    }
    /// Where a werewolf cuts off the way while one of its pack drives their prey: before it, or on the
    /// far side from the one that drives.
    fn post(&self, foe: usize) -> Option<Vec2> {
        let kind = self.b.kind;
        if kind != Beast::Werewolf {
            return None;
        }
        let q = &self.scene.s.actors[foe];
        let mates = || {
            (self.scene.hunters.iter())
                .filter(|m| m.id != self.id && m.kind == kind && m.foe == Some(foe))
        };
        let drives = mates().find(|m| m.turn)?;
        let away = (q.at - drives.at).normalize_or(q.dir);
        let ahead = if q.locomotion.length() > 1. {
            q.locomotion.normalize()
        } else {
            away
        };
        // Each on the side where it is already, so that with the one that drives they are all around.
        let side = |at: Vec2| ahead.perp().dot(at - q.at);
        let waits = || mates().filter(|m| !m.turn);
        let mine = (side(self.p.at), self.id);
        let rank = waits().filter(|m| (side(m.at), m.id) < mine).count() as f32;
        let turned = match waits().count() {
            0 => 0.,
            others => (rank / others as f32 * 2. - 1.) * FLANK,
        };
        let way = Vec2::from_angle(turned).rotate(ahead);
        let there = q.at + way * CUTS;
        self.ground.free(there).then_some(there)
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
    /// Whether its blow is too far on to follow a foe that steps aside.
    fn commits(&self) -> bool {
        if self.b.kind.upright() {
            let g = &self.f.gesture;
            return g.action == Some(Action::Sword) && g.release == 0 && g.age >= RAISED;
        }
        let time = self.b.act.map_or(0., |a| a.time);
        self.b.settles().is_some_and(|from| time > from)
    }
    /// A goblin has the heart for a fight only with others of its kind around, or once it is hurt.
    fn timid(&self) -> bool {
        let mut mates = (self.scene.hunters.iter()).filter(|m| m.id != self.id);
        self.b.kind == Beast::Goblin
            && self.p.hp >= self.scene.play.balance.animal(self.b.kind).health
            && !mates.any(|m| m.kind == self.b.kind && m.at.distance(self.p.at) < BESIDE)
    }
    /// Whether it stands with a bow in its hands.
    fn shoots(&self) -> bool {
        self.b.kind == Beast::Skeleton && self.f.hand_for(Action::Bow, false).is_some()
    }
}
/// Whether this move goes through walls and people.
fn passes(me: &Me, i: usize) -> bool {
    matches!(me.row.moves[i].what, What::Upright(super::Upright::Pass))
}
impl Mind {
    /// Whom it fights.
    pub(super) fn prey(&self) -> Option<usize> {
        match self.wish {
            Wish::Fight(foe) => Some(foe),
            _ => None,
        }
    }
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
        self.aloft.1 |= hurt.is_some() && me.b.place == Place::Thread;
        // Nobody with both hands full fights, unless they are caught.
        let close = |by: usize| me.scene.s.actors[by].at.distance(me.p.at) < CLUTCHES;
        if me.b.holds.is_some() && !matches!(self.wish, Wish::Fight(_)) && !hurt.is_some_and(close)
        {
            self.steals(me);
            return;
        }
        if self.wish == Wish::Home && self.goes_home(me, how, hurt) {
            return;
        }
        if let Some(by) = hurt {
            self.struck(me, how, by);
            if self.wish == Wish::Home {
                return;
            }
        }
        // A cry of fright drives them off for a moment, but nothing with hands and nothing big.
        let timid = me.b.kind != Beast::Skeleton && me.b.model().mass < 120.;
        if timid
            && !matches!(self.wish, Wish::Flee(..))
            && let Some(at) = self.called_off(me)
        {
            self.run(at, 2);
            self.left = self.ticks(1.5, 2.5);
        }
        match self.wish {
            Wish::Flee(from, _) if self.left > 0 => return self.flee(me, from),
            Wish::Flee(..) => {
                if self.leaves(me, how) {
                    return;
                }
                (self.wish, self.left) = (Wish::Rest, 0);
            }
            Wish::Fight(foe) => {
                let other = if me.style().is_some() {
                    self.chooses(me, how, foe)
                } else {
                    let other = self.nearer(me, how, foe);
                    other.or_else(|| self.turns_on(me, how))
                };
                let foe = other.unwrap_or(foe);
                self.wish = Wish::Fight(foe);
                if self.keeps(me, how, foe) {
                    self.queue(me, how, foe);
                    return self.steer(me, how, foe);
                }
                let hides = self.fight.stuck.1 > STUCK && self.fight.vexed > 0;
                if me.stands(foe) && hides {
                    self.fight.stuck.1 = 0;
                    if self.baffled(me, how) {
                        return;
                    }
                    return self.run(me.scene.s.actors[foe].at, 2);
                }
                if me.stands(foe) && !me.b.kind.strong() {
                    return self.gives_up(me, how);
                }
                if me.stands(foe) {
                    if self.fight.vexed > 0 && self.baffled(me, how) {
                        return;
                    }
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
            if me.timid() {
                self.run(me.scene.s.actors[foe].at, 2);
                return self.flee(me, me.scene.s.actors[foe].at);
            }
            self.begin(me, foe);
            self.queue(me, how, foe);
            return self.steer(me, how, foe);
        }
        if !self.goes_on(me) {
            self.prowl(me, how);
        }
    }
    /// A strong one does not stay up its thread for good. It drops towards its foe, however far off.
    pub(super) fn comes_down(&mut self, me: &Me, out: &mut Thought) -> bool {
        let b = me.b;
        if !b.kind.strong() || b.place != Place::Thread {
            self.aloft = (0, false);
            return false;
        }
        self.aloft.0 += 1;
        if !matches!(self.wish, Wish::Fight(_)) {
            // A key from a fight that is over is up again.
            self.fight.lets_go();
        }
        let most = if self.aloft.1 { STUNG } else { ALOFT };
        if self.aloft.0 < most || !me.free() || self.fight.key.is_some() {
            return false;
        }
        let Some(i) = me.row.moves.iter().position(|m| m.from == Place::Thread) else {
            return false;
        };
        if let Wish::Fight(foe) = self.wish {
            out.doing = Doing::Fighting;
            out.pad.aim = self.aim(me, &me.scene.s.actors[foe]);
            self.take(me, i, out);
            (self.fight.duel.blows, self.fight.duel.done) = (0, 1);
        } else if me.scene.s.tick % 16 < 8 {
            out.pad.aim = me.p.at + me.p.dir;
            out.pad.press = Some(me.row.moves[i].button);
        }
        true
    }
    fn gives_up(&mut self, me: &Me, how: &Fierce) {
        // Long enough for the slow ones, with a way round something.
        let way = me.p.at.distance(me.herd.at) / me.paces()[2].max(1.);
        let most = 16_f32.max(way * 1.5 + 4.);
        (self.wish, self.left) = (Wish::Home, self.ticks(most, most + 2.));
        self.fight.mends = true;
        self.goes_home(me, how, None);
    }
    /// The same, if it is far from home already.
    fn leaves(&mut self, me: &Me, how: &Fierce) -> bool {
        let far = me.p.at.distance(me.herd.at) > how.far * 0.5;
        let goes = far && !me.b.kind.strong();
        if goes {
            self.gives_up(me, how);
        }
        goes
    }
    /// A strong one that gets at nobody hides a few times. Then it goes home and gets well.
    fn baffled(&mut self, me: &Me, how: &Fierce) -> bool {
        if !me.b.kind.strong() {
            return false;
        }
        self.vain += 1;
        let done = self.vain >= BAFFLED;
        if done {
            self.vain = 0;
            self.gives_up(me, how);
        }
        done
    }
    /// It gives up for good, runs back and gets well on the way. False once it is there.
    fn goes_home(&mut self, me: &Me, how: &Fierce, hurt: Option<usize>) -> bool {
        let (p, home) = (me.p, me.herd.at);
        let far = p.at.distance(home);
        let near = |by: usize| {
            let q = me.scene.s.actors[by].at;
            q.distance(p.at) < how.near * 0.5 && q.distance(home) < how.far * 0.7
        };
        let again = hurt.is_some_and(near);
        if self.left == 0 || far < (me.herd.radius * 0.7).max(4.) || again {
            (self.wish, self.left) = (Wish::Rest, self.ticks(1., 2.));
            // Whoever does not hurt it has peace for a while.
            self.truce = if again { 0 } else { self.ticks(4., 6.) };
            return false;
        }
        let to = (home - p.at) / far;
        self.way = self.passage(me, false, |way| way.dot(to));
        true
    }
    /// Somebody hurt it.
    fn struck(&mut self, me: &Me, how: &Fierce, by: usize) {
        self.fight.duel.hurt_by(by);
        let (p, q) = (me.p, &me.scene.s.actors[by]);
        let far = q.at.distance(p.at);
        let home = q.at.distance(me.herd.at);
        let strong = me.b.kind.strong();
        let more = if strong { 4. } else { CHASE.min(how.far) };
        let sight = if strong {
            me.row.sight.max(WRATH)
        } else {
            me.row.sight * 1.5
        };
        // A wide one is hit past a corner that hides them from its middle. The strong come round it.
        let sees = me.sees(q) || strong && self.truce == 0;
        let bounds = sees && home < how.far + more;
        let reaches = (bounds || self.returns(me)) && far < sight;
        let vexed = if strong { WROTH } else { VEXED };
        self.fight.vexed = vexed;
        if let Wish::Fight(foe) = self.wish {
            let now = me.scene.s.actors[foe].at.distance(p.at);
            if foe != by && reaches && far < now * 0.8 {
                self.wish = Wish::Fight(by);
            }
            if self.prey() == Some(by) {
                self.fight.stung = (by, vexed);
            }
            if foe != by || reaches {
                return;
            }
        }
        if self.dives(me, far) {
            return;
        }
        // At home these stand up to whoever goes on hurting them, or they would run to and fro.
        let stands = matches!(me.b.kind, Beast::Bear | Beast::Crocodile | Beast::Vampire);
        if reaches && (self.truce == 0 || far < how.near * 0.6 || stands) {
            self.truce = 0;
            self.begin(me, by);
            (self.fight.vexed, self.fight.stung) = (vexed, (by, vexed));
        } else {
            // It cannot get at them, so it gets out of their sight.
            // A strong one counts this once a second, however fast the hits come.
            let hides = me.b.kind.strong() && matches!(self.wish, Wish::Flee(..));
            if hides && self.scare < 60 {
                return;
            }
            if !self.leaves(me, how) && !self.baffled(me, how) {
                self.run(q.at, 2);
            }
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
        if !matches!(me.b.kind, Beast::Wolf | Beast::Werewolf | Beast::Goblin) {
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
    /// A crocodile after a surge. It is on its way back already, however far it got.
    fn returns(&self, me: &Me) -> bool {
        me.b.kind == Beast::Crocodile && self.fight.away
    }
    /// Whether it still goes for this one.
    fn keeps(&mut self, me: &Me, how: &Fierce, foe: usize) -> bool {
        let (p, q) = (me.p, &me.scene.s.actors[foe]);
        // A strong one does not lose whoever goes on hurting it. Hurts from others do not count.
        let stung = self.fight.stung.0 == foe && self.fight.stung.1 > 0;
        // From the air the dragon loses sight of nobody.
        let above = me.style().is_some() && me.b.place == Place::Air;
        let sees = me.sees(q) || above || me.b.kind.strong() && stung;
        self.fight.unseen = if sees { 0 } else { self.fight.unseen + PAUSE };
        // Under fire it has to get on, unless it is there already or in the middle of a move.
        let far = q.at.distance(p.at);
        let hangs = me.b.place == Place::Thread;
        let busy = !me.free() || hangs || far < 5. || self.fight.turn == 0 || me.shoots();
        // At the bank it only waits for its next surge.
        let surge = me.number(|w| matches!(w, What::Blow(b) if b.far > 5.));
        let gathers = me.b.kind == Beast::Crocodile && surge.is_some_and(|i| me.b.rests[i] > 0);
        let busy = busy || gathers;
        if busy || p.at.distance(self.fight.stuck.0) > 1. {
            self.fight.stuck = (p.at, 0);
        }
        let vexed = self.fight.vexed > 0;
        // The strong keep to their bounds, but as far as a bow reaches.
        let (more, sight) = match me.b.kind.strong() {
            true if vexed || hangs => (0., (me.row.sight * 1.5).max(WRATH + 4.)),
            false if vexed => (CHASE.min(how.far), me.row.sight * 1.5),
            _ => (0., me.row.sight * 1.5),
        };
        me.stands(foe)
            && (self.fight.stuck.1 <= STUCK || self.fight.vexed == 0)
            && self.fight.unseen < LOST
            && self.fight.vain < VAIN
            && (self.returns(me) || p.at.distance(me.herd.at) < how.far + more)
            && far < sight
    }
    /// Takes a turn to go in, if not too many of its kind do already.
    fn queue(&mut self, me: &Me, how: &Fierce, foe: usize) {
        if me.style().is_some() {
            return;
        }
        let kind = me.b.kind;
        let waits = !kind.strong() && !me.shoots();
        let all =
            (me.scene.hunters.iter()).filter(|m| waits && m.kind == kind && m.foe == Some(foe));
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
        // Its swoop has to be ready again, and starts from some way off. It cannot while it circles,
        // so it turns in a little before the ring.
        let swoops = (me.row.moves.iter().enumerate())
            .any(|(i, m)| m.clip == super::Clip::Dash && me.ready(i, me.scene.s.actors[foe].at));
        let wary = self.fight.wary && (!swoops || far < SWOOPS - 1.);
        let ring = self.fight.ring(how);
        if goes && me.caught(foe) {
            // Now they cannot get away.
            Stance::In
        } else if (wary || self.fight.wait > 0 && how.darts) && far < ring * 0.9 {
            Stance::Out
        } else if !goes || wary || self.fight.wait > 0 && how.darts {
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
        // After a surge a crocodile does nothing on land but go back.
        let home = me.f.depth > 0.6 || p.at.distance(me.herd.at) < 2.;
        let back = home && me.free() && self.fight.key.is_none();
        self.fight.away &= me.b.kind == Beast::Imp || !back;
        if self.returns(me) {
            self.way = (me.herd.at - p.at).normalize_or(p.dir);
            return;
        }
        self.way = match self.stance(me, foe, far) {
            Stance::In if !me.b.kind.strong() => {
                // To where they will be. Those that dart come in from the side.
                let run = me.paces()[2].max(1.);
                let there = q.at + q.locomotion * (far / run).min(1.);
                let aside = if how.darts {
                    (far - 4.).clamp(0., 8.) * 0.3
                } else {
                    0.
                };
                // Two that go in at once part, so that they come from different sides.
                let mates = (me.scene.hunters.iter())
                    .filter(|m| m.id != me.id && m.turn && m.foe == Some(foe))
                    .map(|m| m.at)
                    .filter(|at| (*at - q.at).normalize_or_zero().dot(-ahead) > PARTS);
                let near = mates.min_by(|a, b| {
                    a.distance_squared(p.at)
                        .total_cmp(&b.distance_squared(p.at))
                });
                let (side, aside) = match near {
                    Some(at) if (at - p.at).dot(ahead.perp()) > 0. => (1., aside.max(far * 0.8)),
                    Some(_) => (-1., aside.max(far * 0.8)),
                    // Before others keep the foe busy, one comes from behind.
                    None if me.b.kind == Beast::Goblin && far < 8. && q.dir.dot(-ahead) > -0.3 => {
                        let side = if q.dir.dot(ahead.perp()) > 0. {
                            1.
                        } else {
                            -1.
                        };
                        let mates =
                            (me.scene.hunters.iter()).any(|m| m.id != me.id && m.foe == Some(foe));
                        (side, if mates { far * 0.9 } else { aside })
                    }
                    None => (self.fight.side, aside),
                };
                let to = there - p.at - ahead.perp() * side * aside;
                let to = to.normalize_or(ahead);
                self.passage(me, false, |way| way.dot(to))
            }
            Stance::In | Stance::Hold => self.passage(me, false, |way| way.dot(ahead)),
            Stance::Out => self.passage(me, false, |way| 0.5 * way.dot(p.dir) - way.dot(ahead)),
            Stance::Ring if me.post(foe).is_some() => {
                let off = me.post(foe).unwrap() - p.at;
                let (way, long) = (off.normalize_or(ahead), off.length());
                // Round its prey, not past its hands.
                let along = to.dot(way).clamp(0., long);
                let beside = way * along - to;
                let near = 1. - beside.length() / (CUTS * 0.8);
                let round = beside.normalize_or(ahead.perp() * self.fight.side) * near.max(0.) * 2.;
                let way = (way + round).normalize_or(way);
                self.passage(me, false, |w| w.dot(way))
            }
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
                let way = round(self.fight.side)
                    - ahead * ((self.fight.ring(how) - far) * 0.7).clamp(-1.5, 1.5);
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
        let (was, bends) = self.fight.bends;
        let walks = was.length().min(q.locomotion.length()) > 1.;
        let bend = (was.angle_to(q.locomotion) / DT).clamp(-BENDS, BENDS);
        let bends = if walks {
            bends + (bend - bends) * 0.15
        } else {
            0.
        };
        self.fight.bends = (q.locomotion, bends);
        out.pad.aim = self.aim(me, q);
        self.fight.vexed = self.fight.vexed.saturating_sub(1);
        self.fight.stung.1 = self.fight.stung.1.saturating_sub(1);
        self.fight.stuck.1 += 1;
        self.fight.fixed = if me.commits() {
            Some(self.fight.fixed.unwrap_or(out.pad.aim))
        } else {
            None
        };
        out.pad.aim = self.fight.fixed.unwrap_or(out.pad.aim);
        if b.playing(super::Clip::Backhand).is_some() {
            out.pad.aim = me.whirls(q).unwrap_or(out.pad.aim);
        }
        out.glance = -p.dir.angle_to(to.normalize_or(p.dir));
        if b.kind == Beast::Vampire && b.place == Place::Air {
            out.pad.movement = to.normalize_or(p.dir) * (to.length() / 5.).clamp(0.15, 1.);
            self.fight.flown += 1;
            let done = to.length() < 4. || self.fight.flown > FLIGHT;
            if me.free() && done && me.leads(Place::Ground) {
                out.pad.press = me.key(Place::Ground);
            }
            return;
        }
        self.fight.flown = 0;
        if b.human_shape() {
            out.pad.press = Some(Button::One);
            return;
        }
        let free = me.free();
        let fierce = me.fierce().is_some();
        let sprints = q.locomotion.length() > WALKER + 0.2 && me.scene.play.fighters[foe].roll == 0;
        let keen = matches!(b.kind, Beast::Bear | Beast::Vampire);
        self.fight.ran |= keen && (b.winds_up() || b.swoops()) && sprints;
        let near = [super::Clip::Striking, super::Clip::Drink];
        let claws = near.into_iter().any(|clip| b.playing(clip).is_some());
        self.fight.wary |= sprints && claws && b.kind == Beast::Vampire;
        self.fight.turn = match me.style() {
            // That belongs to its plan.
            Some(_) => self.fight.turn,
            None => self.fight.turn.saturating_sub(1),
        };
        // A strong one that comes from afar has a long way. No shot stops counting on the way.
        let comes = me.b.kind.strong()
            && self.fight.vexed > 0
            && self.fight.vain < VAIN * 2 / 3
            && to.length() > FAR;
        self.fight.vain += u32::from(
            self.fight.turn > 0 && !self.returns(me) && !(comes && me.scene.s.tick % 2 == 0),
        );
        if let Some(how) = me.style() {
            return self.duel(me, how, foe, out);
        }
        if let Some((key, left)) = self.fight.key.take() {
            if left > 0 && self.holds_on(me, key, q) {
                self.fight.key = Some((key, left - 1));
                out.pad.press = Some(key);
            }
            // Otherwise the key is up for this tick, or the next press would not count.
        } else if free && self.hops(me, q, out) {
            // Right after the blow. The pause goes on once it is out of reach.
        } else if self.fight.ran && free {
            // No pause for somebody who sprints. That costs them more breath than a walk or a roll.
            (self.fight.ran, self.fight.wait) = (false, 0);
            self.fight.blows = self.fight.blows.max(1);
            self.fight.turn = self.fight.turn.max(120);
        } else if free && self.shuts(me, foe, to) {
            self.guard(me, out);
            self.fight.shut = true;
        } else if self.fight.wait > 0 {
            self.fight.wait -= u32::from(free);
        } else if self.returns(me) {
            // On its way back to the water it snaps once at whoever stands in its way.
            let is = |i: usize, clip| me.row.moves[i].clip == clip;
            let surged = self.fight.last.is_some_and(|i| is(i, super::Clip::Pounce));
            let bite = (0..me.row.moves.len()).find(|i| is(*i, super::Clip::Striking));
            let bite = bite.filter(|&i| {
                free && surged && me.ready(i, q.at) && me.fits(i, q, false, &self.fight)
            });
            if let Some(i) = bite {
                self.take(me, i, out);
            }
        } else if free
            && (self.fight.blows > 0 && (self.fight.turn > 0 || !fierce)
                || self.fight.turn == 0 && b.kind == Beast::Goblin
                || self.fight.turn == 0
                    && q.locomotion.dot(-to.normalize_or(p.dir)) > COMES
                    && me.post(foe).is_some())
        {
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
            if me.keeps_back(i) || !me.ready(i, q.at) || !me.fits(i, q, held, &self.fight) {
                continue;
            }
            // It opens with something quick, or whoever backs away is gone before the blow lands.
            let opens = self.fight.last.is_none() && me.b.kind == Beast::Skeleton;
            if opens && me.row.moves[i].clip == super::Clip::Stomp {
                continue;
            }
            if me.b.kind == Beast::Imp && me.row.moves[i].clip == super::Clip::Burst {
                return Some(i);
            }
            // A ghost that has just come out touches whoever is there.
            let passed = self.fight.last.is_some_and(|i| passes(me, i));
            if passed && matches!(me.row.moves[i].what, What::Blow(_)) {
                return Some(i);
            }
            if self.fight.wary && me.row.moves[i].clip != super::Clip::Dash {
                continue;
            }
            // It drinks only from whoever stands still.
            let drinks = me.b.kind == Beast::Vampire && me.row.moves[i].clip == super::Clip::Drink;
            if drinks && !held && q.locomotion.length() > STANDS {
                continue;
            }
            // For that it comes closer than for a claw.
            let claws =
                me.b.kind == Beast::Vampire && me.row.moves[i].clip == super::Clip::Striking;
            let thirsts = q.locomotion.length() < STANDS
                && (me.row.moves.iter().enumerate())
                    .any(|(i, m)| m.clip == super::Clip::Drink && me.ready(i, q.at));
            if claws && thirsts {
                continue;
            }
            // Its sting is for whoever is in its pincers, and comes by itself then.
            if me.b.kind == Beast::Scorpion && me.row.moves[i].clip == super::Clip::Sting && !held {
                continue;
            }
            // First the web. The leap is for whoever hangs in it, or while it has none.
            let leaps = me.b.kind == Beast::Spider && me.row.moves[i].clip == super::Clip::Pounce;
            let web = (me.row.moves.iter()).position(|m| matches!(m.what, What::Web));
            let webs = |w: usize| me.ready(w, q.at) && me.fits(w, q, held, &self.fight);
            // First it blinds, and then it runs at whoever sees nothing.
            let flash = |m: &super::Move| matches!(m.what, What::Hoof(super::Hoof::Flash));
            let lance = me.b.kind == Beast::Unicorn && me.row.moves[i].clip == super::Clip::Dash;
            let mut blinds = me.row.moves.iter().enumerate().filter(|(_, m)| flash(m));
            if lance && blinds.any(|(w, _)| me.ready(w, q.at)) {
                continue;
            }
            if leaps && !held && web.is_some_and(webs) {
                continue;
            }
            // Those who wait for their turn throw at the foe meanwhile.
            let far = matches!(me.row.moves[i].what, What::Upright(super::Upright::Knife));
            if me.b.kind == Beast::Goblin && self.fight.turn == 0 && !far {
                continue;
            }
            // The howl opens the hunt.
            if me.b.kind == Beast::Werewolf && matches!(me.row.moves[i].what, What::Cry(..)) {
                return Some(i);
            }
            // Whoever is driven to one that waits runs into its leap.
            let leap = me.row.moves[i].clip == super::Clip::Pounce;
            if me.b.kind == Beast::Werewolf && self.fight.turn == 0 && !leap {
                continue;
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
    /// Out of reach again after a blow.
    fn hops(&mut self, me: &Me, q: &Actor, out: &mut Thought) -> bool {
        let hop = |m: &super::Move| matches!(m.what, What::Hop(_));
        let struck = self
            .fight
            .last
            .is_some_and(|i| matches!(me.row.moves[i].what, What::Blow(_)));
        let Some(i) = me.row.moves.iter().position(hop).filter(|_| struck) else {
            return false;
        };
        let close = q.at.distance(me.p.at) < 2.2 && me.room(-me.p.dir) > 2.;
        if !close || !me.ready(i, q.at) {
            return false;
        }
        self.fight.key = Some((me.row.moves[i].button, TAP));
        self.fight.last = Some(i);
        out.pad.press = Some(me.row.moves[i].button);
        true
    }
    fn take(&mut self, me: &Me, i: usize, out: &mut Thought) {
        let m = &me.row.moves[i];
        let down = match m.what {
            What::Breath(_) => self.ticks(1.5, 2.8),
            // Two rounds, and whoever it has is free again.
            What::Blow(blow) if blow.grips && me.b.kind.clings() => self.ticks(1.6, 1.9),
            // Until the sting is in.
            What::Blow(blow) if blow.grips && me.b.kind == Beast::Scorpion => {
                let model = me.b.model();
                let hit = |clip| model.hits(clip).first().copied().unwrap_or(0.);
                ((hit(m.clip) + POISED + hit(super::Clip::Sting) + 0.1) / DT) as u32
            }
            // A round or two, and then it needs a new hold.
            What::Blow(blow) if blow.grips => self.ticks(1.6, 2.4),
            What::Arm(Action::Bow) => NOCK + DRAW + 2 + self.ticks(0., 0.3),
            // Held for longer, a sword strikes once more.
            What::Arm(_) => self.ticks(0.05, 0.75),
            _ => TAP,
        };
        self.fight.key = Some((m.button, down));
        self.fight.wary &= m.clip != super::Clip::Dash;
        self.fight.shut &= !matches!(m.what, What::Blow(_));
        self.fight.away = match me.b.kind {
            Beast::Crocodile => self.fight.away || m.clip == super::Clip::Pounce,
            _ => self.fight.bursts(me),
        };
        self.fight.last = Some(i);
        out.pad.press = Some(m.button);
        let [low, mut high] = me.fierce().map_or(TEMPER, |how| how.pause);
        if me.shoots() {
            // Nobody has to get away from an archer after a shot.
            high = low;
        }
        self.fight.wait = self.ticks(low, high);
        let leads = match m.what {
            What::Web | What::Wing(Wing::Roar) | What::Hoof(super::Hoof::Flash) => true,
            What::Upright(super::Upright::Blink) => !self.fight.away,
            // Nor is anybody warm again before it comes.
            What::Upright(super::Upright::Pass | super::Upright::Wail | super::Upright::Mist) => {
                true
            }
            _ => false,
        };
        if leads {
            // Whoever is caught has to be met before the threads tear. So has whoever falters, or
            // does not know yet what is behind them.
            self.fight.wait = 0;
        } else if matches!(m.what, What::Upright(super::Upright::Knife)) {
            // Thrown on its way in, or while another one is there.
            self.fight.wait = match self.fight.turn {
                0 => self.ticks(2., 3.5),
                _ => 0,
            };
        } else {
            self.fight.blows = self.fight.blows.saturating_sub(1);
        }
        (self.fight.vain, self.vain) = (0, 0);
        // Nobody takes its place before this move is over.
        let lasts = me.lasts(i);
        if self.fight.turn > 0 {
            self.fight.turn = match self.fight.blows {
                0 => lasts,
                _ => self.fight.turn.max(lasts),
            };
        }
    }
    /// The way of a rush, if a crab could begin one here once it faces there.
    fn rushes(&self, me: &Me, q: &Actor) -> Option<Vec2> {
        let is = |m: &super::Move| m.clip == super::Clip::Pounce;
        let i = me.row.moves.iter().position(is)?;
        let to = self.fight.foretold(me.p, q, KEEPS_UP) - me.p.at;
        // Closer than that it walks up and pinches.
        let fits = (2.2..6.).contains(&to.length()) && q.at.distance(me.p.at) > 1.5;
        (fits && self.fight.wait == 0 && me.ready(i, q.at)).then(|| to.normalize_or(me.p.dir))
    }
    /// A crab closes its pincers before a spell, once after each pinch.
    fn shuts(&self, me: &Me, foe: usize, to: Vec2) -> bool {
        let g = &me.scene.play.fighters[foe].gesture;
        me.b.kind == Beast::Crab
            && !self.fight.shut
            && (self.fight.last).is_some_and(|i| me.row.moves[i].clip == super::Clip::Striking)
            && matches!(g.action, Some(Action::Cast(_)))
            && to.dot(me.p.dir) > to.length() * 0.7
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
    pub(super) fn holds_on(&self, me: &Me, key: Button, q: &Actor) -> bool {
        let (p, b) = (me.p, me.b);
        if b.kind.upright() && key == Button::Left && !me.shoots() {
            // No second blow at whoever is out of reach already.
            let g = &me.f.gesture;
            return g.release == 0 && g.age < RAISED
                || p.at.distance(q.at) - q.radius() < Action::Sword.reach() * 0.85;
        }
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
    /// Where it aims. It goes along with the foe, and in the end it aims at where the foe will be
    /// once teeth, threads or an arrow get there. Whoever changes their way then gets away.
    fn aim(&self, me: &Me, q: &Actor) -> Vec2 {
        let p = me.p;
        let Some((act, now)) = me.b.act.zip(me.b.current()) else {
            return q.at;
        };
        if matches!(now.what, What::Upright(super::Upright::Blink)) {
            if self.fight.away {
                return p.at + (p.at - q.at).normalize_or(p.dir) * 4.;
            }
            // Behind them, or before them if they walk: they are there when it bursts.
            let there = self.fight.foretold(p, q, (BURSTS - act.time).max(0.));
            let past = p.radius() + q.radius() + 0.4;
            return there + (there - p.at).normalize_or(p.dir) * past;
        }
        if matches!(now.what, What::Upright(super::Upright::Mist)) {
            let there = self.fight.foretold(p, q, (FLANKS - act.time).max(0.));
            let ahead = (there - p.at).normalize_or(p.dir);
            let past = p.radius() + q.radius() + 0.4;
            return there + (ahead * 0.3 - ahead.perp() * self.fight.side).normalize() * past;
        }
        let haunts = me.b.haunts() && act.time < GONE + DT;
        if haunts || matches!(now.what, What::Upright(super::Upright::Pass)) {
            // Behind their back: behind whoever stands, and on the way of whoever walks.
            let there = self.fight.foretold(p, q, (GONE + SHOWS - act.time).max(0.));
            // Whoever runs comes right into its hands.
            let there = if haunts && q.locomotion.length() > WALKER + 0.2 {
                q.at + q.locomotion * (HAUNTS - act.time)
            } else {
                there
            };
            let past = p.radius() + q.radius() + 0.3;
            let way = if q.locomotion.length() > 1. {
                there - q.at
            } else {
                there - p.at
            };
            return there + way.normalize_or(p.dir) * past;
        }
        if matches!(now.what, What::Hoof(super::Hoof::Charge)) {
            // It hardly turns once it runs.
            let m = me.b.model();
            let pace = m.stride(super::Clip::Charge) / m.length(super::Clip::Charge);
            let runs = act.clip == super::Clip::Charge;
            if runs && (q.at - p.at).dot(p.dir) < 1. {
                // It is past them, and only runs on.
                return p.at + p.dir * 3.;
            }
            let left = if runs {
                0.
            } else {
                (m.length(act.clip) - act.time).max(0.)
            };
            let there = self.fight.foretold(p, q, left + q.at.distance(p.at) / pace);
            return self
                .fight
                .foretold(p, q, left + there.distance(p.at) / pace);
        }
        let Some(([_, hit], settles)) = me.b.next_hit().zip(me.b.settles()) else {
            return q.at;
        };
        let left = (hit - act.time).min(hit - settles + AHEAD_OF);
        let mut from = 0.;
        let pace = match now.what {
            What::Web | What::Spit => webs::PACE,
            What::Upright(super::Upright::Arrow) => {
                from = STRING;
                ARROW
            }
            What::Upright(_) => super::upright::SPEED,
            // A swoop comes to where somebody who sprints will be, and so does the rush of a crab. A
            // roll still gets out of it.
            _ if matches!(
                (me.b.kind, now.clip),
                (Beast::Vampire, super::Clip::Dash) | (Beast::Crab, super::Clip::Pounce)
            ) =>
            {
                let foe = self.prey().map(|foe| &me.scene.play.fighters[foe]);
                let sprints = q.locomotion.length() > WALKER + 0.2;
                return if sprints && foe.is_some_and(|f| f.roll == 0) {
                    self.fight.leads(p, q, left, f32::MAX)
                } else {
                    self.fight.foretold(p, q, left)
                };
            }
            // Its prey steps back as it comes, so it leaps a little too far.
            _ if me.b.kind == Beast::Werewolf && now.clip == super::Clip::Pounce => {
                let there = self.fight.foretold(p, q, left);
                return there + (there - p.at).normalize_or(p.dir) * PAST;
            }
            _ => return self.fight.foretold(p, q, left),
        };
        // It flies farther to whoever walks away.
        let flight = |to: Vec2| (to.distance(p.at) - from).max(0.) / pace;
        let there = self.fight.foretold(p, q, left + flight(q.at));
        let there = self.fight.foretold(p, q, left + flight(there));
        if !me.shoots() {
            return there;
        }
        let there = there + (q.at - there).clamp_length_max(SHORT);
        // Nobody hits with every arrow.
        let sway = (me.scene.s.tick as f32 * 0.021 + me.id as f32).sin() * 0.01;
        p.at + Vec2::from_angle(sway).rotate(there - p.at)
    }
    /// One with a sword springs at whoever keeps just out of its reach. The key for running, let go
    /// at once, does that as it does for people.
    fn lunges(&mut self, me: &Me, foe: usize, skin: f32, out: &mut Thought) -> bool {
        if self.fight.lunge > 0 {
            self.fight.lunge -= 1;
            if self.fight.lunge >= LUNGE - 3 {
                (out.pad.movement, out.pad.sprint) = (me.p.dir, self.fight.lunge > LUNGE - 3);
                return true;
            }
        }
        let q = &me.scene.s.actors[foe];
        let to = q.at - me.p.at;
        let arm = Action::Sword.reach();
        let goes = self.fight.lunge == 0
            && me.b.kind == Beast::Skeleton
            && !me.shoots()
            && matches!(self.stance(me, foe, to.length()), Stance::In)
            && self.fight.key.is_none()
            && (arm..arm + 1.3).contains(&skin)
            && to.dot(me.p.dir) > to.length() * 0.95
            && me.f.stamina > 40.
            && me.room(me.p.dir) > 2.;
        if goes {
            self.fight.lunge = LUNGE;
            // Now and then it only comes closer, so that nobody can count on it.
            if self.roll() < 0.8 {
                (out.pad.movement, out.pad.sprint) = (me.p.dir, true);
                return true;
            }
        }
        false
    }
    /// Where it goes between two attacks.
    fn step(&mut self, me: &Me, foe: usize, out: &mut Thought) {
        let (p, q) = (me.p, &me.scene.s.actors[foe]);
        let to = q.at - p.at;
        let (far, ahead) = (to.length(), to.normalize_or(p.dir));
        let ease = me.paces()[0] / me.paces()[1];
        let skin = q.closest(p.at).distance(p.at) - q.radius() * 0.6;
        let stands = me.b.kind.upright();
        // So little that it turns on the spot.
        let turn = |way: Vec2| way * 0.05;
        if me.b.kind == Beast::Crocodile && me.b.place == Place::Ground {
            if self.fight.away {
                (out.pad.movement, out.pad.sprint) = (self.way, true);
                return;
            }
            if !me.ground.free(p.at) {
                out.pad.movement = turn(ahead);
                return;
            }
        }
        if me.b.place == Place::Ground && !me.ground.free(p.at) {
            // Out of the water or the house first, whatever the foe does.
            out.pad.movement = self.way;
            return;
        }
        let g = &me.f.gesture;
        if stands && g.action == Some(Action::Sword) && g.release == 0 {
            // It steps into its blow.
            out.pad.movement = if skin > me.b.kind.arm() * 0.6 {
                ahead
            } else {
                Vec2::ZERO
            };
            return;
        }
        if self.lunges(me, foe, skin, out) {
            return;
        }
        if me.shoots() {
            let clear = me.sees(q);
            out.pad.movement = if far > SHOT[1] || !clear {
                self.way
            } else if far < SHOT[0] {
                -ahead
            } else if me.covered(to) {
                if me.room(ahead.perp() * self.fight.side) < 1. {
                    self.fight.side = -self.fight.side;
                }
                ahead.perp() * self.fight.side
            } else {
                turn(ahead)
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
        let near = if stands {
            me.b.kind.arm()
                * if q.locomotion.dot(ahead) > 0.8 {
                    0.6
                } else {
                    0.85
                }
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
            // Once it has begun to turn, a step back of its foe does not stop it.
            let turns = p.dir.dot(ahead) > 0.1;
            me.near(reach, q) + if turns { me.early() } else { me.early() * 0.3 }
        };
        let darts = me.fierce().is_some_and(|how| how.darts);
        match self.stance(me, foe, far) {
            Stance::Out => (out.pad.movement, out.pad.sprint) = (self.way, true),
            Stance::Ring if me.post(foe).is_some() => {
                let long = me.post(foe).unwrap().distance(p.at);
                if long > 1. {
                    // It keeps some breath for the leap.
                    let walks = q.locomotion.length() > me.paces()[1];
                    let runs = (long > 2.5 || walks) && me.f.stamina > SAVES;
                    (out.pad.movement, out.pad.sprint) = (self.way, runs);
                } else if p.dir.dot(ahead) < 0.995 {
                    out.pad.movement = turn(ahead);
                }
            }
            Stance::Ring => {
                let ring = me.fierce().map_or(0., |how| self.fight.ring(how));
                let late = far > ring + 2.5;
                out.pad.movement = self.way * if late { 1. } else { ease.max(0.45) };
                out.pad.sprint = far > ring + 6.;
            }
            // A crab walks sideways and rushes forward.
            Stance::Hold if me.b.kind == Beast::Crab && self.rushes(me, q).is_some() => {
                let way = self.rushes(me, q).unwrap();
                out.pad.movement = turn(sideways(p.dir, way));
            }
            Stance::In | Stance::Hold if skin > near => {
                let straight = far < 3.5 && me.b.place == Place::Ground;
                out.pad.movement = if straight { ahead } else { self.way };
                // Nobody gets away from it at a walk.
                let gives_way = !me.b.kind.strong() && q.locomotion.dot(ahead) > 0.8;
                out.pad.sprint = far > 4.
                    || (darts || gives_way || me.b.kind == Beast::Crab) && skin > near + 0.4;
                // A scorpion keeps its breath for the run under the sand.
                out.pad.sprint &= me.b.kind != Beast::Scorpion || me.f.stamina > SAVES;
            }
            _ if me.b.kind == Beast::Crab && p.dir.dot(ahead) < 0.995 => {
                out.pad.movement = turn(sideways(p.dir, ahead));
            }
            _ if !stands && p.dir.dot(ahead) < 0.995 => out.pad.movement = turn(ahead),
            _ => {}
        }
    }
}

/// Which way a crab has to walk to face there. It takes the side that is closer to its face, so
/// it gets there from behind only in two steps.
fn sideways(face: Vec2, way: Vec2) -> Vec2 {
    let turn = face.angle_to(way).clamp(-1.2, 1.2);
    -Vec2::from_angle(turn).rotate(face).perp()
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
    assert!(me.ready(breath, foe.at) && me.fits(breath, foe, false, &Fight::default()));
    assert_eq!(mind.pick(&me, foe, false), Some(breath));
    mind.fight.last = Some(breath);
    let repeated = (0..2000)
        .filter(|_| mind.pick(&me, foe, false) == Some(breath))
        .count();
    assert!((1..80).contains(&repeated), "{repeated} repeats");
}
