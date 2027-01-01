//! Brains written in Rust. `named` finds them, so that scripts can spar against them.
use super::{
    Brain, Dice, Element, Event, Fault, Flying, Hands, Haunt, Once, Orders, Person, Response,
    Shape, Solid, Tactics, Target, View, Word, tactics,
    view::{pace, reach},
    way,
};
use crate::sim::{
    Action,
    Spell::{self, *},
};
use glam::Vec2;

/// Every brain a match can name.
pub const NAMES: [&str; 8] = [
    "fighter",
    "quiet_fighter",
    "swordsman",
    "healer",
    "guard",
    "grazer",
    "beam_holder",
    "careful",
];
pub fn named(name: &str) -> Option<Box<dyn Brain>> {
    Some(match name {
        "fighter" => Box::new(Fighter::default()),
        "quiet_fighter" => Box::new(Fighter {
            quiet: true,
            ..Fighter::default()
        }),
        "swordsman" => Box::new(Swordsman::default()),
        "healer" => Box::new(Healer::default()),
        "guard" => Box::new(Guard::default()),
        "grazer" => Box::new(Grazer::default()),
        "beam_holder" => Box::new(BeamHolder::default()),
        "careful" => Box::new(Careful::default()),
        _ => return None,
    })
}

/// Whom a brain was told to fight, and who stands with it. Nobody else knows.
#[derive(Default)]
struct Sides {
    mine: Vec<usize>,
    others: Vec<usize>,
}
impl Sides {
    fn new(mine: &[usize], others: &[usize]) -> Self {
        let (mine, others) = (mine.to_vec(), others.to_vec());
        Self { mine, others }
    }
    /// Those I fight who stand, people and mobs.
    fn foes<'a>(&self, view: &'a View) -> impl Iterator<Item = &'a Person> {
        let foe = |p: &&Person| self.others.contains(&p.id) && !p.down;
        view.others.iter().chain(&view.bodies).filter(foe)
    }
    /// Those with me, also who is down.
    fn allies<'a>(&self, view: &'a View) -> impl Iterator<Item = &'a Person> {
        view.others.iter().filter(|p| self.mine.contains(&p.id))
    }
    fn nearest<'a>(&self, view: &'a View) -> Option<&'a Person> {
        let far = |p: &Person| p.at.distance(view.me.at);
        self.foes(view).min_by(|a, b| far(a).total_cmp(&far(b)))
    }
}

/// What fighting brains remember between two thoughts.
#[derive(Default)]
struct Wits {
    trial: Tactics,
    foe: Option<usize>,
    /// Where a foe was seen last.
    trace: Option<Vec2>,
    trace_until: Option<f32>,
    /// In the world: where it lost the foe, and how many places it has tried since.
    lost: Option<Lost>,
    called: Option<(usize, f32)>,
    help: Option<(Vec2, f32)>,
    /// Somebody of neither side who hurt me.
    grudge: Option<usize>,
    sides: Sides,
    turn: f32,
    turn_until: f32,
    healed: f32,
    cried: f32,
    /// No new attack before this.
    breath: f32,
}
#[derive(Clone, Copy)]
struct Lost {
    at: Vec2,
    height: f32,
    tries: u32,
}
/// Farther off than this it gives a lost foe up, and does not answer a call.
const GONE: f32 = 80.;
/// Each look goes this much farther out, up to so many times. Then it starts again.
const WIDER: f32 = 3.;
const LOOKS: u32 = 6;
/// Health at which a brain backs off and looks after itself.
const LOW: f32 = 45.;
/// Seconds between two casts of Life on itself.
const REST: f32 = 1.5;
/// Sprint in m/s, for leaving the mark of a Strike.
const RUN: f32 = 7.15;

impl Wits {
    fn listen(&mut self, view: &View) {
        for e in &view.events {
            match e {
                &Event::Hurt { by, .. } if by != view.me.id => {
                    let known = self.sides.mine.contains(&by) || self.sides.others.contains(&by);
                    self.grudge = if known { self.grudge } else { Some(by) };
                }
                Event::Said { by, word } if self.sides.mine.contains(by) => match word {
                    Word::Attack(id) => self.called = Some((*id, view.time + 4.)),
                    Word::Help(at) => self.help = Some((*at, view.time + 3.)),
                    Word::Coming(_) | Word::Text(_) | Word::Party { .. } => {}
                },
                _ => {}
            }
        }
        self.called = self.called.filter(|c| c.1 > view.time);
        self.help = self.help.filter(|h| h.1 > view.time);
    }
    /// The near, the weak, the one my friends name, and rather the same one as before.
    fn choose<'a>(&mut self, view: &'a View) -> Option<&'a Person> {
        let score = |p: &Person| {
            let bonus = |yes: bool, by: f32| if yes { by } else { 0. };
            p.at.distance(view.me.at) + p.health * 0.04
                - bonus(self.called.is_some_and(|c| c.0 == p.id), 2.)
                - bonus(self.foe == Some(p.id), 1.5)
        };
        let grudge = self.grudge.and_then(|id| view.person(id));
        let foe = (self.sides.foes(view).chain(grudge.filter(|p| !p.down)))
            .min_by(|a, b| score(a).total_cmp(&score(b)));
        self.foe = foe.map(|p| p.id);
        if self.trial.attacks {
            if foe.is_some() {
                self.trace_until = Some(view.time + 0.75);
            } else if self.trace_until.is_some_and(|until| view.time > until) {
                self.trace = None;
                self.trace_until = None;
            }
        }
        self.trace = foe.map(|p| p.at).or(self.trace);
        if let Some(p) = foe {
            self.loses(p.at, p.height);
        }
        foe
    }
    /// Go round a foe, now this way and now that.
    fn weave(&mut self, view: &View, dice: &mut Dice) -> f32 {
        if view.time >= self.turn_until {
            self.turn = if dice.roll() < 0.5 { -1. } else { 1. };
            self.turn_until = view.time + 0.6 + 1.4 * dice.roll();
        }
        self.turn
    }
    /// Get out of the way of whatever hits me soonest. True if that is all to do now.
    fn dodge(&mut self, view: &View, orders: &mut Orders) -> bool {
        let me = &view.me;
        if self.trial.defense {
            if matches!(
                orders.hands,
                Hands::Block {
                    at: Target::Place(_)
                }
            ) {
                orders.let_go();
            }
            if orders.once.iter().any(|o| matches!(o, Once::Dash(_))) {
                return true;
            }
        }
        if me.rolling || orders.once.iter().any(|o| matches!(o, Once::Roll(_))) {
            return true;
        }
        let harms = |v: &&Flying| {
            !matches!(v.what, Action::Cast(Link | Mend | Revive | Gust)) && v.owner != me.id
        };
        let danger = (view.spells.iter().filter(harms))
            .filter(|v| !self.trial.defense || tactics::harms(me, v))
            .filter_map(|v| v.meets.map(|t| (v, t)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        // Letting go of an Inferno pushes me back, and nobody raises a guard while sliding.
        let mine = |d: super::Doing| d.action == Action::Cast(Inferno);
        let steady = |by: f32| me.sliding < by && !me.doing.is_some_and(mine);
        let ward = |orders: &mut Orders, who, hold| {
            if me.can(Shield, 1) && me.stamina > 30. {
                orders.stay();
                orders.hold(Shield, 1, Target::Who(who), hold);
            } else if me.weapons.off == Some(Action::Block) && !me.broken {
                orders.block(Target::Who(who));
            } else {
                return false;
            }
            true
        };
        let Some((v, meets)) = danger else {
            // An Inferno in the making leaves time to step aside or to raise a guard.
            let slow = view.others.iter().find(|p| {
                let gathers = p.doing.is_some_and(|d| {
                    d.action == Action::Cast(Inferno) && d.gathered * 0.85 + view.lag > 0.7
                });
                gathers && !self.sides.mine.contains(&p.id) && p.faces(me.at, 0.93)
            });
            return slow.is_some_and(|p| steady(0.5) && ward(orders, p.id, 0.7));
        };
        let away = (me.at - v.at).normalize_or(me.facing);
        match v.shape {
            Shape::Ball { .. } if self.trial.defense => {
                tactics::evade(view, orders, v, meets);
                true
            }
            Shape::Ball { .. } => {
                let path = v.speed.normalize_or(away);
                let side = path.perp_dot(me.at - v.at).signum();
                let out = free_way(view, path.perp() * side, -path.perp() * side);
                if v.what == Action::Cast(Inferno) {
                    let guards = steady(meets)
                        && (orders.casting() == Some(Shield) || ward(orders, v.owner, 0.5));
                    if !guards {
                        orders.let_go();
                        orders.way(out, true);
                    }
                    true
                } else if meets < 0.22 && me.can_roll && me.stamina > 45. {
                    orders.let_go();
                    orders.roll(out);
                    true
                } else {
                    orders.way(out, false);
                    false
                }
            }
            Shape::Stream { .. } => {
                if orders.casting() == Some(Shield) {
                    return true;
                }
                // My own beam stops theirs. Otherwise a guard throws it back.
                orders.casting() != Some(Beam) && ward(orders, v.owner, 0.8)
            }
            Shape::Ring if v.what == Action::Cast(Strike) => {
                let need = v.size + 0.5 - v.at.distance(me.at);
                let out = free_way(view, away, away.perp());
                if need / RUN + 0.12 < meets {
                    orders.let_go();
                    orders.way(out, true);
                    true
                } else if me.can_roll {
                    orders.let_go();
                    orders.roll(out);
                    true
                } else {
                    orders.way(out, true);
                    ward(orders, v.owner, meets + 0.1)
                }
            }
            Shape::Ring => {
                if v.size - v.at.distance(me.at) > 1. && meets > 0.08 {
                    return ward(orders, v.owner, 0.4);
                }
                orders.way(away, true);
                false
            }
            Shape::Whirl => {
                orders.let_go();
                if me.can_roll
                    && (!self.trial.defense
                        || me.stamina > 45. && tactics::roll_clear(view, Some(v), away))
                {
                    orders.roll(away);
                }
                orders.way(away, true);
                true
            }
        }
    }
    /// Life on myself below this health, with a rest between two of them.
    fn patch_up(&mut self, view: &View, orders: &mut Orders, low: f32, rest: f32) {
        let me = &view.me;
        let ready = me.own_rest <= 0. && view.time > self.healed + rest;
        if me.health < low && ready && me.runes.life >= 3 && orders.once.is_empty() {
            orders.own(Element::Life, 2);
            self.healed = view.time;
        }
    }
    /// Attack somebody with whatever fits the distance. Nothing goes out that cannot arrive.
    fn attack(&mut self, view: &View, foe: &Person, orders: &mut Orders, dice: &mut Dice) {
        let me = &view.me;
        if orders.hands != Hands::Free {
            if let Some(spell) = orders.casting()
                && !sensible(view, &self.sides, foe, spell, self.trial.attacks)
            {
                orders.let_go();
            }
            return;
        }
        if view.time < self.breath {
            return;
        }
        if self.trial.attacks && (me.doing.is_some() || me.rolling) {
            orders.response = Some(Response::Recover);
            return;
        }
        let dist = me.at.distance(view.guess(foe, 0.));
        let rooted = foe.frozen
            || foe.speed.length() < 0.8
            || foe.doing.and_then(|d| d.spell()).is_some_and(Spell::stream);
        let mut best: Option<(Spell, f32)> = None;
        let choices = [
            (Nova, dist < 3.4, 5.),
            (Strike, dist > 2.5 && foe.speed.length() < 4., 3.),
            (Lance, dist > 5., 2.5),
            (Inferno, dist > 4.5 && rooted, 3.),
            (Spark, dist > 2.5 && dist < 11., 2.5),
            (Beam, dist > 3., 2.),
            (Fire, dist < 7. && shielded(view, foe), 2.),
        ];
        for (spell, fits, weight) in choices {
            let score = weight * (0.4 + dice.roll());
            if fits
                && me.can(spell, 1)
                && sensible(view, &self.sides, foe, spell, self.trial.attacks)
                && best.is_none_or(|b| score > b.1)
            {
                best = Some((spell, score));
            }
        }
        let blade = matches!(me.weapons.main, Some(Action::Sword | Action::Knife));
        let prefer_blade = blade && dist < 1.7 && dice.roll() < 0.6;
        if let Some((spell, _)) = best.filter(|_| !prefer_blade) {
            let rich = me.runes.of(Element::ALL[spell.element()]) > 30;
            let power = if rich || foe.health < 30. { 2 } else { 1 };
            let power = if me.can(spell, power) { power } else { 1 };
            let hold = if spell.stream() {
                0.7 + 0.5 * dice.roll()
            } else {
                0.
            };
            orders.hold(spell, power, Target::Who(foe.id), hold);
        } else if self.trial.attacks {
            if !tactics::strike(view, foe, orders, &self.sides.mine) {
                return;
            }
        } else if dist < 1.7 {
            orders.strike(Target::Who(foe.id), false);
        }
        self.breath = view.time + 0.1 + 0.25 * dice.roll();
        if self.trial.attacks && matches!(orders.hands, Hands::Strike { .. }) {
            self.breath = self.breath.max(view.time + tactics::pause(me));
        }
    }
    fn loses(&mut self, at: Vec2, height: f32) {
        let tries = 0;
        self.lost = Some(Lost { at, height, tries });
    }
    /// In the world: round where it lost the foe, farther out each time and back in between.
    /// Or to a friend who fights. False if it knows of no such place.
    fn looks_round(&mut self, view: &View, orders: &mut Orders) -> bool {
        let me = &view.me;
        let Some(walls) = view.walls.0 else {
            return false;
        };
        let far = |p: &Person| p.at.distance(me.at);
        let friend = (self.sides.allies(view).filter(|p| fights(p)))
            .min_by(|a, b| far(a).total_cmp(&far(b)));
        if let Some(p) = friend {
            self.loses(p.at, p.height);
        }
        // Its own eyes count more than a call, until it has looked everywhere.
        let fresh = self.lost.is_some_and(|l| l.tries < 2 * LOOKS);
        if let Some((at, _)) = self.help.filter(|_| !fresh) {
            self.loses(at, me.height);
        }
        if self.lost.is_some_and(|l| l.at.distance(me.at) > GONE) {
            (self.lost, self.trace) = (None, None);
        }
        let Some(lost) = &mut self.lost else {
            return false;
        };
        let goal = |l: &Lost| {
            // Each time in another direction, also once it starts again.
            let look = l.tries / 2;
            let way = Vec2::from_angle(look as f32 * 2.4 + me.id as f32);
            let round = way * WIDER * (look % LOOKS + 2) as f32;
            l.at + if l.tries % 2 == 1 { round } else { Vec2::ZERO }
        };
        let stuck = (view.events.iter()).any(|e| matches!(e, Event::NoWay { .. }));
        // Somebody in the air is looked for below.
        let ground = walls.stand(lost.at, lost.height);
        let to = view.dry_on(goal(lost), ground);
        if stuck || to.distance(me.at) < 1.5 {
            lost.tries += 1;
        }
        let to = view.dry_on(goal(lost), ground);
        orders.go_up(to, walls.stand(to, ground), 1., me.stamina > 40.);
        true
    }
    /// Where to go when nobody is in sight.
    fn search(&mut self, view: &View, orders: &mut Orders) {
        orders.let_go();
        if self.looks_round(view, orders) {
            return;
        }
        let call = self.help.map(|h| h.0);
        let middle = view.middle();
        let goal = call.or(self.trace).unwrap_or(view.dry(middle));
        if goal.distance(view.me.at) < 1.5
            || view.events.iter().any(|e| matches!(e, Event::NoWay { .. }))
        {
            // Nobody here. Look round the field, one place each second or so.
            let round = Vec2::from_angle(view.time * 0.9 + view.me.id as f32) * 9.;
            self.trace = Some(view.dry(middle + round));
        }
        orders.go(view.dry(goal), 1., view.me.stamina > 40.);
    }
}
/// Whether somebody is seen to attack.
fn fights(p: &Person) -> bool {
    let helps = |a| matches!(a, Action::Cast(Shield | Wall | Dome | Mend | Link | Revive));
    !p.down && (p.doing.as_ref()).is_some_and(|d| d.action != Action::Block && !helps(d.action))
}
/// Whether a guard covers somebody toward me.
fn shielded(view: &View, p: &Person) -> bool {
    let guards = |w: &&super::Ward| w.owner == p.id && w.spell == Shield;
    (view.wards.iter().filter(guards))
        .any(|w| w.facing.dot((view.me.at - p.at).normalize_or_zero()) > 0.45)
}
/// Whether a spell would arrive, and hurt nobody of mine.
fn sensible(view: &View, sides: &Sides, foe: &Person, spell: Spell, predict: bool) -> bool {
    let me = &view.me;
    let speed = pace(Action::Cast(spell));
    let flight = if spell == Strike {
        view.warning
    } else if speed > 0. {
        foe.at.distance(me.at) / speed
    } else {
        0.1
    };
    let to = view.guess(foe, flight);
    let dist = me.at.distance(to);
    if dist > reach(spell).min(12.) * 0.93 || foe.down || !view.open(foe.at, foe.height) {
        return false;
    }
    let mut friends = sides.allies(view).filter(|p| !p.down);
    if predict && !view.open(to, foe.height) {
        return false;
    }
    let arrival = |p: &Person| if predict { view.guess(p, flight) } else { p.at };
    if spell.radial() {
        return friends.all(|p| arrival(p).distance(me.at) > reach(spell) + 0.4);
    }
    if spell == Strike {
        return friends.all(|p| arrival(p).distance(to) > 2.4);
    }
    let splash = if spell == Inferno { 2.6 } else { 1.3 };
    let friends: Vec<_> = friends
        .map(|p| Solid {
            at: if predict {
                let axis = to - me.at;
                let share =
                    (view.guess(p, 0.) - me.at).dot(axis) / axis.length_squared().max(0.001);
                view.guess(p, flight * share.clamp(0., 1.))
            } else {
                view.guess(p, 0.)
            },
            radius: 0.38,
            who: Some(p.id),
        })
        .collect();
    let behind = shielded(view, foe) && spell != Fire;
    !behind
        && way::clear(me.at, to, &friends, 0.5)
        && friends.iter().all(|p| p.at.distance(to) > splash)
        && way::clear(me.at, to, &view.solids, 0.15)
}
/// The first of two directions if a roll that way ends on free, dry ground.
fn free_way(view: &View, a: Vec2, b: Vec2) -> Vec2 {
    let open = |dir: Vec2| {
        let end = view.me.at + dir * 3.1;
        view.dry(end) == end
            && view.open(end, view.me.height)
            && way::clear(view.me.at, end, &view.solids, 0.4)
    };
    if open(a) || !open(b) { a } else { b }
}

/// Picks a foe, keeps its distance, dodges, and backs off when it is hurt.
#[derive(Default)]
pub struct Fighter {
    wits: Wits,
    /// Says nothing and does not listen.
    pub quiet: bool,
}
impl Brain for Fighter {
    fn tactics(&mut self, trial: Tactics) {
        self.wits.trial = trial;
    }
    fn sides(&mut self, mine: &[usize], others: &[usize]) {
        self.wits.sides = Sides::new(mine, others);
    }
    fn think(&mut self, view: &View, orders: &mut Orders, dice: &mut Dice) -> Result<(), Fault> {
        let (w, me) = (&mut self.wits, &view.me);
        w.listen(view);
        if self.quiet {
            (w.called, w.help) = (None, None);
        }
        if me.helpless {
            return Ok(());
        }
        let old = w.foe;
        let foe = w.choose(view);
        w.patch_up(view, orders, LOW, REST);
        if !self.quiet {
            if let Some(p) = foe.filter(|p| old != Some(p.id) && w.called.is_none()) {
                orders.say(Word::Attack(p.id));
            }
            if me.health < LOW && view.time > w.cried + 2. {
                orders.say(Word::Help(me.at));
                w.cried = view.time;
            }
        }
        let Some(foe) = foe else {
            w.search(view, orders);
            if w.trial.defense {
                w.dodge(view, orders);
            }
            return Ok(());
        };
        let turn = w.weave(view, dice);
        let (near, far) = match () {
            _ if me.health < LOW => (8., 10.),
            _ if shielded(view, foe) => (2.8, 4.),
            _ => (4.8, 7.5),
        };
        orders.circle(foe.id, near, far, turn);
        orders.face = Target::Who(foe.id);
        if !w.dodge(view, orders) {
            w.attack(view, foe, orders, dice);
        }
        Ok(())
    }
}

/// Goes up to a foe, strikes a few times and steps back. A blow that it sees coming meets its shield.
#[derive(Default)]
pub struct Swordsman {
    wits: Wits,
    /// Blows that it still strikes before it steps back, and until when it stays away.
    blows: u32,
    away: f32,
    /// The shield stays up until then.
    covers: f32,
    /// The last blow that it saw coming: whose, since when, and whether it minds it.
    seen: Option<(usize, f32, bool)>,
}
/// Metres to the skin of a foe from which it strikes.
const ARM: f32 = 1.45;
impl Brain for Swordsman {
    fn tactics(&mut self, trial: Tactics) {
        self.wits.trial = trial;
    }
    fn sides(&mut self, mine: &[usize], others: &[usize]) {
        self.wits.sides = Sides::new(mine, others);
    }
    fn think(&mut self, view: &View, orders: &mut Orders, dice: &mut Dice) -> Result<(), Fault> {
        let (w, me) = (&mut self.wits, &view.me);
        w.listen(view);
        if me.helpless {
            return Ok(());
        }
        let foe = w.choose(view);
        w.patch_up(view, orders, LOW, REST);
        let Some(foe) = foe else {
            w.search(view, orders);
            if w.trial.defense {
                w.dodge(view, orders);
            }
            return Ok(());
        };
        orders.face = Target::Who(foe.id);
        // Its body counts from the middle for whoever walks around it.
        let (gap, middle) = (foe.gap(me.at), foe.at.distance(me.at));
        let hurt = me.health < LOW;
        if hurt || view.time < self.away {
            let far = middle - gap + if hurt { 4. } else { 2.2 };
            orders.circle(foe.id, far, far + 1.5, w.weave(view, dice) * 0.7);
            orders.run = hurt && gap < 3. && me.stamina > 40.;
        } else {
            let arm = if w.trial.attacks {
                me.weapons.main.unwrap_or(Action::Punch).reach()
            } else {
                ARM
            };
            orders.keep(foe.id, 0., middle - gap + arm * 0.75);
            orders.run = gap > 4. && me.stamina > 50.;
        }
        if w.dodge(view, orders) {
            return Ok(());
        }
        let strikes = |p: &&Person| {
            let blow = p.doing.is_some_and(|d| {
                d.gathered < 1. && d.spell().is_none() && d.action != Action::Block
            });
            blow && p.gap(me.at) < 4. && p.faces(me.at, 0.3)
        };
        let coming = w.sides.foes(view).find(strikes);
        // Nobody is quick enough for every blow.
        let minds = coming.is_some_and(|p| {
            let began = view.time - p.doing.map_or(0., |d| d.since);
            let same = self
                .seen
                .filter(|s| s.0 == p.id && (s.1 - began).abs() < 0.2);
            let minds = same.map_or_else(|| dice.roll() < 0.6, |s| s.2);
            self.seen = Some((p.id, began, minds));
            minds
        });
        if let Some(p) = coming.filter(|_| minds) {
            let covers = me.weapons.off == Some(Action::Block) && !me.broken && me.stamina > 25.;
            if covers {
                orders.block(Target::Who(p.id));
                self.covers = view.time + 0.45;
            } else if me.can_roll && me.stamina > 45. {
                let side = p.facing.perp();
                let out = if w.trial.defense {
                    [side, -side]
                        .into_iter()
                        .find(|&dir| tactics::roll_clear(view, None, dir))
                } else {
                    Some(free_way(view, side, -side))
                };
                if let Some(dir) = out {
                    orders.let_go();
                    orders.roll(dir);
                }
            }
            return Ok(());
        }
        if matches!(orders.hands, Hands::Block { .. }) && view.time > self.covers {
            orders.let_go();
        }
        if orders.hands != Hands::Free || view.time < w.breath {
            return Ok(());
        }
        if w.trial.attacks {
            if !tactics::strike(view, foe, orders, &w.sides.mine) {
                return Ok(());
            }
        } else if gap <= ARM {
            orders.strike(Target::Who(foe.id), false);
        } else {
            return Ok(());
        }
        w.breath = view.time + 0.1 + 0.2 * dice.roll();
        if w.trial.attacks {
            w.breath = w.breath.max(view.time + tactics::pause(me));
        }
        self.blows = match self.blows {
            0 => 2 + (dice.roll() * 3.) as u32,
            1 => {
                self.away = view.time + 0.5 + 0.8 * dice.roll();
                0
            }
            n => n - 1,
        };
        Ok(())
    }
}

/// Health of a friend below which a healer stops fighting and heals.
const MEND: f32 = 60.;

/// Stays behind a friend, heals and raises, and fights when all are well.
#[derive(Default)]
pub struct Healer {
    wits: Wits,
    coming: Option<usize>,
}
impl Brain for Healer {
    fn tactics(&mut self, trial: Tactics) {
        self.wits.trial = trial;
    }
    fn sides(&mut self, mine: &[usize], others: &[usize]) {
        self.wits.sides = Sides::new(mine, others);
    }
    fn think(&mut self, view: &View, orders: &mut Orders, dice: &mut Dice) -> Result<(), Fault> {
        let (w, me) = (&mut self.wits, &view.me);
        w.listen(view);
        if me.helpless {
            return Ok(());
        }
        let foe = w.choose(view);
        // Its life runes keep it standing, and it is the one who can raise.
        w.patch_up(view, orders, 60., 0.8);
        let threat = w.sides.nearest(view);
        let friend = (w.sides.allies(view))
            .filter(|p| p.ghost != Some(Haunt::Free))
            .min_by(|a, b| a.health.total_cmp(&b.health));
        // In the world two who have lost the foe do not just stay together.
        let needed = |p: &&Person| {
            view.walls.0.is_none() || foe.is_some() || p.down || p.health < MEND || fights(p)
        };
        let Some(friend) = friend.filter(needed) else {
            match foe {
                Some(foe) if w.help.is_none() => {
                    orders.circle(foe.id, 6., 8.5, w.weave(view, dice));
                    if !w.dodge(view, orders) {
                        w.attack(view, foe, orders, dice);
                    }
                }
                _ => w.search(view, orders),
            }
            return Ok(());
        };
        let from = threat.map_or(-friend.facing, |t| t.at);
        // A little to one side, or the friend stands in every line of fire.
        let back = (friend.at - from).normalize_or(-friend.facing);
        let back = Vec2::from_angle(0.6).rotate(back);
        let dist = friend.at.distance(me.at);
        if friend.down {
            if orders.casting() == Some(Link) {
                orders.let_go();
            }
            // Revive raises everybody near it, so not beside a fallen foe.
            let foes =
                |p: &&Person| p.down && !w.sides.mine.contains(&p.id) && p.at.distance(me.at) < 4.6;
            let alone = !view.others.iter().any(|p| foes(&p));
            if orders.casting() == Some(Revive) {
                return Ok(());
            }
            if me.can(Revive, 1) && alone {
                if dist < 3.2 {
                    orders.stay();
                    orders.cast(Revive, 1, Target::Ahead);
                } else {
                    orders.go_up(friend.at, friend.height, 2.8, true);
                    w.dodge(view, orders);
                }
                return Ok(());
            }
        }
        // Heal wounds to the end, but do not start for a scratch.
        let healing = orders.casting() == Some(Link);
        let hurt = !friend.down && friend.health < if healing { 99. } else { MEND };
        match foe {
            Some(foe) if !hurt && dist < 9. => {
                orders.circle(foe.id, 6., 8.5, w.weave(view, dice));
                orders.face = Target::Who(foe.id);
            }
            _ if !view.open(friend.at, friend.height) => {
                orders.go_up(friend.at, friend.height, 2., dist > 9.);
                orders.face = Target::Who(friend.id);
            }
            _ => {
                orders.go(view.dry(friend.at + back * 4.5), 1., dist > 9.);
                orders.face = Target::Who(friend.id);
            }
        }
        if hurt && self.coming != Some(friend.id) {
            orders.say(Word::Coming(friend.id));
        }
        self.coming = hurt.then_some(friend.id);
        if w.dodge(view, orders) {
            return Ok(());
        }
        let line: Vec<_> = (view.others.iter())
            .filter(|p| p.id != friend.id && !p.down)
            .map(|p| Solid {
                at: p.at,
                radius: 0.38,
                who: Some(p.id),
            })
            .collect();
        let open = dist < 11.
            && view.open(friend.at, friend.height)
            && way::clear(me.at, friend.at, &line, 0.35)
            && way::clear(me.at, friend.at, &view.solids, 0.1);
        if hurt && open && me.can(Link, 1) {
            // Strong and short, to be back in the fight sooner.
            let power = (1..=3).rev().find(|p| me.can(Link, *p)).unwrap_or(1);
            if !healing {
                orders.hold(Link, power, Target::Who(friend.id), 2.5);
            }
        } else if let Some(foe) = foe {
            if healing && !hurt {
                orders.let_go();
            }
            w.attack(view, foe, orders, dice);
        } else if !hurt {
            orders.let_go();
        }
        Ok(())
    }
}

/// Stands at a place, usually where it began. It turns to whoever comes near and attacks those who come too near.
#[derive(Default)]
pub struct Guard {
    wits: Wits,
    pub home: Option<Vec2>,
    angry: f32,
}
/// A guard fights inside this circle and does not follow farther than the second one.
const POST: f32 = 5.;
const LEASH: f32 = 10.;
impl Brain for Guard {
    fn tactics(&mut self, trial: Tactics) {
        self.wits.trial = trial;
    }
    fn sides(&mut self, mine: &[usize], others: &[usize]) {
        self.wits.sides = Sides::new(mine, others);
    }
    fn think(&mut self, view: &View, orders: &mut Orders, dice: &mut Dice) -> Result<(), Fault> {
        let (w, me) = (&mut self.wits, &view.me);
        w.listen(view);
        if me.helpless {
            return Ok(());
        }
        let home = *self.home.get_or_insert(me.at);
        let foe = w.choose(view);
        let provoked = |e: &Event| match e {
            Event::Hurt { by, .. } => *by != me.id,
            Event::OtherHurt { id, by } => {
                w.sides.mine.contains(id)
                    && !w.sides.mine.contains(by)
                    && view.person(*by).is_some()
            }
            _ => false,
        };
        let close = foe.is_some_and(|p| p.at.distance(home) < POST);
        if close || view.events.iter().any(provoked) {
            self.angry = view.time + 4.;
        }
        w.patch_up(view, orders, LOW, REST);
        let foe = foe.filter(|p| p.at.distance(home) < LEASH + 5.);
        match foe {
            Some(foe) if view.time < self.angry && me.at.distance(home) < LEASH => {
                orders.circle(foe.id, 1.2, 5., w.weave(view, dice) * 0.5);
                if !w.dodge(view, orders) {
                    w.attack(view, foe, orders, dice);
                }
            }
            _ => {
                orders.let_go();
                orders.go(home, 0.6, false);
                orders.face = foe.map_or(Target::Ahead, |p| Target::Who(p.id));
                w.dodge(view, orders);
            }
        }
        Ok(())
    }
}

/// Wanders about, and runs when it is hurt or somebody runs at it.
#[derive(Default)]
pub struct Grazer {
    until: f32,
    fled: Option<(Vec2, f32)>,
}
impl Brain for Grazer {
    fn think(&mut self, view: &View, orders: &mut Orders, dice: &mut Dice) -> Result<(), Fault> {
        let me = &view.me;
        let charging = view.others.iter().find(|p| {
            let to = me.at - p.at;
            !p.down && to.length() < 6. && p.speed.dot(to.normalize_or_zero()) > 3.
        });
        let hurt = view.events.iter().find_map(|e| match e {
            Event::Hurt { by, .. } if *by != me.id => Some(view.person(*by)?.at),
            _ => None,
        });
        if let Some(from) = hurt.or(charging.map(|p| p.at)) {
            self.fled = Some((from, view.time + 3.));
        }
        if let Some((from, until)) = self.fled {
            if view.time < until {
                let away = me.at + (me.at - from).normalize_or(me.facing) * 6.;
                orders.go(view.dry(away), 0.5, true);
                return Ok(());
            }
            (self.fled, self.until) = (None, view.time);
        }
        if view.time >= self.until {
            self.until = view.time + 2. + 4. * dice.roll();
            if dice.roll() < 0.5 {
                orders.stay();
            } else {
                let to = Vec2::from_angle(dice.spread() * 3.14) * (2. + 4. * dice.roll());
                orders.go(view.dry(me.at + to), 0.4, false);
            }
        }
        Ok(())
    }
}

/// Walks up to the nearest foe and holds its beam. The lowest yardstick.
#[derive(Default)]
pub struct BeamHolder(Sides);
impl Brain for BeamHolder {
    fn sides(&mut self, mine: &[usize], others: &[usize]) {
        self.0 = Sides::new(mine, others);
    }
    fn think(&mut self, view: &View, orders: &mut Orders, _: &mut Dice) -> Result<(), Fault> {
        let Some(foe) = self.0.nearest(view) else {
            orders.let_go();
            orders.go(view.dry(view.middle()), 1., false);
            return Ok(());
        };
        orders.keep(foe.id, 0., 8.);
        if foe.at.distance(view.me.at) > 11. {
            orders.let_go();
        } else if orders.hands == Hands::Free {
            orders.hold(Beam, 1, Target::Who(foe.id), 60.);
        }
        Ok(())
    }
}

/// Plays on for a brain that failed: guards itself, attacks nobody and backs off from whoever
/// hurt it last.
#[derive(Default)]
pub struct Careful {
    wits: Wits,
    from: Option<(usize, f32)>,
}
/// Seconds that `Careful` keeps away from somebody after a blow.
const WARY: f32 = 8.;
impl Brain for Careful {
    fn tactics(&mut self, trial: Tactics) {
        self.wits.trial = trial;
    }
    fn forget(&mut self, id: usize) {
        self.from = self.from.filter(|f| f.0 != id);
    }
    fn think(&mut self, view: &View, orders: &mut Orders, _: &mut Dice) -> Result<(), Fault> {
        self.wits.patch_up(view, orders, LOW, REST);
        for e in &view.events {
            if let Event::Hurt { by, .. } = e
                && *by != view.me.id
            {
                self.from = Some((*by, view.time + WARY));
            }
        }
        self.from = self.from.filter(|f| f.1 > view.time);
        match self.from.and_then(|f| view.person(f.0)) {
            Some(p) if !p.down && p.at.distance(view.me.at) < 11. => {
                orders.keep(p.id, 11., 13.);
                orders.face = Target::Who(p.id);
            }
            _ => orders.stay(),
        }
        if !self.wits.dodge(view, orders) && !matches!(orders.casting(), Some(Shield)) {
            orders.let_go();
        }
        Ok(())
    }
}
