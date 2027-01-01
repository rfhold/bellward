//! What a wild mob wants. Some want to eat in peace, some take what lies about, and some go for
//! whoever comes near. All of them press the same keys as a player. `fight` holds how they fight, and
//! `habits` what only some of them do.
use super::{
    Beast, Clip, Row, Temper,
    drive::{bough, leads},
    fight::Fight,
    ground::Ground,
    herds::Herd,
    moves::{Button, Cry, What},
    pose::{Animal, Doing, Place},
};
use crate::{
    draw::rand,
    sim::{
        Actor, Arrow, Body, DT, Effect, Kind, Snapshot, Spell,
        ails::Ail,
        foot, level,
        motion::{SPRINT, WALK},
        play::{Action, Fighter, Pad, Play},
        solid::reaches,
    },
};
use glam::{Vec2, Vec3Swizzles};

/// Ticks between two thoughts, and the same with nobody within `ALONE` metres.
pub(super) const PAUSE: u32 = 6;
const DOZE: u32 = 60;
const ALONE: f32 = 60.;
/// With nobody this close a calm mob falls asleep. It wakes when somebody comes within `ALONE`, and
/// the widest view ends at 32 m.
const UNSEEN: f32 = 70.;
/// Metres to a spell or an arrow that frighten, and to a neighbour whose fright is catching.
const FRIGHT: f32 = 6.5;
const CATCHING: f32 = 11.;
/// Metres it looks ahead for free ground, and its steps in doing so.
pub(super) const AHEAD: f32 = 7.;
pub(super) const STEP: f32 = 0.5;
/// Metres up to which one that leaves others alone goes for whoever hurts it. All others do so only
/// close by.
fn minds(kind: Beast) -> Option<f32> {
    match kind {
        Beast::Bull => Some(24.),
        Beast::Crab => Some(18.),
        _ => None,
    }
}
/// With less free ground than this in every direction it is cornered.
const CORNER: f32 = 2.5;
/// How far past the pasture a mob runs before it turns back.
const STRAY: f32 = 18.;
/// Metres to a goal from which wings are quicker than feet, and metres around one where it lands.
const WINGS: f32 = 9.;
const LANDS: f32 = 1.4;
/// Metres to a goal at which it has got there.
const THERE: f32 = 0.5;
/// Ticks between two looks for the way down from the stairs.
const LOOKS: u32 = 30;
/// Ticks for which it keeps off the way on which it got nowhere.
const DETOUR: u32 = 240;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Wish {
    Rest,
    Eat,
    /// Walk or fly there.
    Go(Vec2),
    /// Look at somebody.
    Watch(usize),
    /// Away from there. How often this fright was passed on already.
    Flee(Vec2, u8),
    Fight(usize),
    /// Take the thing that lies there.
    Fetch(Vec2),
    /// Hang on a thread or stay under water until somebody comes.
    Lurk,
    /// Run back to its herd and get well on the way.
    Home,
}
#[derive(Clone, Debug)]
pub(crate) struct Mind {
    /// Number of its herd.
    pub home: usize,
    pub(super) wish: Wish,
    /// Ticks for which the wish lasts.
    pub(super) left: u32,
    /// Ticks since it was frightened.
    pub(super) scare: u32,
    /// The way it goes now.
    pub(super) way: Vec2,
    /// A way that something stops, a fence for one, and the ticks until it tries it again.
    barred: (Vec2, u32),
    /// The next place on its way down from the stairs of its house, and the ticks until it looks
    /// again.
    pub(super) down: Option<(Vec2, u32)>,
    /// Where it set out on this walk.
    from: Vec2,
    /// Who it has got used to, and how close they may come before it looks again.
    used: Option<(usize, f32)>,
    pub(super) fight: Fight,
    /// How often it hid from somebody without one attack in between.
    pub(super) vain: u32,
    /// Ticks that a strong one has been up its thread, and whether somebody hurt it there.
    pub(super) aloft: (u32, bool),
    /// Ticks before it hunts or bolts again.
    pub(super) truce: u32,
    /// It is about to go under water.
    pub(super) hide: bool,
    /// Counts what it rolled.
    rolls: usize,
}
/// The keys of a mob in this tick, and what has changed about it.
pub(crate) struct Thought {
    pub pad: Pad,
    pub mind: Mind,
    pub doing: Doing,
    pub glance: f32,
    pub asleep: bool,
    /// It gets well in this tick.
    pub heals: bool,
}
/// Something flies, bursts or cries out and frightens whoever is near.
struct Noise {
    at: Vec2,
    lift: f32,
    reach: f32,
    /// The kind that does not mind.
    by: Option<Beast>,
}
/// Somebody of whom a mob takes notice: whoever is not wild, and all that hunt.
pub(super) struct Seen {
    pub id: usize,
    pub at: Vec2,
    pub lift: f32,
    /// Metres a second.
    pub speed: f32,
    pub kind: Option<Beast>,
    pub wild: bool,
}
/// A wild mob that goes for others.
pub(super) struct Hunter {
    pub id: usize,
    pub kind: Beast,
    pub at: Vec2,
    pub foe: Option<usize>,
    /// It goes in now and does not wait for its turn.
    pub turn: bool,
    /// It has made a move at its foe already.
    pub begun: bool,
    /// It is in the middle of a leap at somebody.
    pub leaps: bool,
}
/// What everybody can see and hear in this tick.
pub(crate) struct Scene<'a> {
    pub(super) controllers: Option<&'a super::boss::Controllers>,
    pub(super) s: &'a Snapshot,
    pub(super) play: &'a Play,
    pub(super) people: Vec<Seen>,
    pub(super) hunters: Vec<Hunter>,
    eyes: Vec<Vec2>,
    noise: Vec<Noise>,
    /// Mobs that run from something: herd, place, what they fear and how often it was passed on.
    frights: Vec<(usize, Vec2, Vec2, u8)>,
    /// Where each herd stands on average.
    middles: Vec<Vec2>,
}
impl<'a> Scene<'a> {
    pub fn of(s: &'a Snapshot) -> Self {
        let play = s.play.as_ref().unwrap();
        let mut middles = vec![(Vec2::ZERO, 0.); play.herds.len()];
        let (mut frights, mut people, mut hunters) = (vec![], vec![], vec![]);
        for (id, (p, f)) in s.actors.iter().zip(&play.fighters).enumerate() {
            if p.hp <= 0. || p.kind == Body::Gone {
                continue;
            }
            let b = f.beast.as_ref();
            let mind = b.and_then(|b| b.mind.as_ref());
            let kind = b.map(|b| b.kind);
            if let (Some(mind), Some(kind)) = (mind, kind) {
                let sum = &mut middles[mind.home];
                *sum = (sum.0 + p.at, sum.1 + 1.);
                if let Wish::Flee(from, passed) = mind.wish
                    && mind.scare < 90
                {
                    frights.push((mind.home, p.at, from, passed));
                }
                if !kind.hunts() {
                    continue;
                }
                hunters.push(Hunter {
                    id,
                    kind,
                    at: p.at,
                    foe: match mind.wish {
                        Wish::Fight(foe) => Some(foe),
                        _ => None,
                    },
                    // One that shoots does not take the place of another.
                    turn: mind.fight.turn > 0
                        && !(kind == Beast::Skeleton && f.hand_for(Action::Bow, false).is_some()),
                    begun: mind.fight.last.is_some(),
                    leaps: b
                        .and_then(|b| b.current())
                        .is_some_and(|m| matches!(m.what, What::Blow(blow) if blow.far > 0.)),
                });
            }
            if b.is_some_and(|b| b.buried()) {
                continue;
            }
            people.push(Seen {
                id,
                at: p.at,
                lift: p.lift,
                speed: if b.is_some_and(|b| b.silent()) {
                    0.
                } else {
                    p.locomotion.length()
                },
                kind,
                wild: mind.is_some(),
            });
        }
        let loud = |e: &&Effect| {
            let spell = match e.kind {
                Kind::Ray(s) | Kind::Tail(s) | Kind::Hit(s) | Kind::Shot(s) | Kind::Wave(s) => s,
                _ => return false,
            };
            e.power > 0. && !matches!(spell, Spell::Link | Spell::Mend | Spell::Revive)
        };
        let bursts = (s.effects.iter().filter(loud)).flat_map(|e| [(e.a, e.lift), (e.b, e.lift)]);
        let flying = |a: &&Arrow| a.rest.is_none();
        let arrows = (play.arrows.iter().filter(flying)).map(|a| (a.at.xz(), a.at.y - 1.));
        let sudden = bursts.chain(arrows).map(|(at, lift)| Noise {
            at,
            lift,
            reach: FRIGHT,
            by: None,
        });
        let frightful = play.cries.iter().filter(|c| c.what == Cry::Fright);
        let cries = frightful.map(|c| Noise {
            at: c.at,
            lift: c.lift,
            reach: c.reach,
            by: Some(c.kind),
        });
        Self {
            controllers: None,
            s,
            play,
            people,
            hunters,
            eyes: eyes(&s.actors, &play.fighters).collect(),
            noise: sudden.chain(cries).collect(),
            frights,
            middles: (middles.iter().zip(play.herds.iter()))
                .map(|((sum, n), herd)| if *n > 0. { *sum / *n } else { herd.at })
                .collect(),
        }
    }
}
/// The mob that thinks, and what it knows.
pub(super) struct Me<'a> {
    pub id: usize,
    pub p: &'a Actor,
    pub f: &'a Fighter,
    pub b: &'a Animal,
    pub row: &'static Row,
    pub herd: &'a Herd,
    pub ground: Ground,
    pub scene: &'a Scene<'a>,
}
impl Me<'_> {
    /// Height of the floor, however high it hangs or flies over it.
    pub fn floor(&self) -> f32 {
        if self.b.lifted() {
            self.b.base()
        } else {
            self.p.lift
        }
    }
    /// Whether nothing stands between it and this one.
    pub fn sees(&self, q: &Actor) -> bool {
        let solid = self.scene.play.land.solid;
        let clear = reaches(solid, self.p.at, self.floor(), q.at, q.lift);
        clear && (self.b.kind == Beast::Ghost || !self.ground.shelters(q.at))
    }
    /// Whether its body can go there from here: into the air, up a thread, under water.
    pub fn leads(&self, to: Place) -> bool {
        let land = &self.scene.play.land;
        leads(to, self.p, self.f.depth, land, &self.scene.s.actors)
    }
    /// Whether a thread would hold there, and also where it stops on its way there.
    pub fn bough(&self, at: Vec2) -> bool {
        self.floor() < -1.75 || bough(at, THERE, &self.scene.play.land, &self.scene.s.actors)
    }
    /// Metres of free ground in this direction.
    pub fn room(&self, way: Vec2) -> f32 {
        let steps = (AHEAD / STEP) as usize;
        let free = |k: &usize| self.ground.free(self.p.at + way * (*k as f32 * STEP));
        (1..=steps).take_while(free).count() as f32 * STEP
    }
    pub fn middle(&self, home: usize) -> Vec2 {
        self.scene.middles[home]
    }
}
/// 0 for somebody who is quiet, up to 1 for somebody who runs.
pub(super) fn loud(speed: f32) -> f32 {
    let quiet = 0.3 * WALK;
    ((speed - quiet) / (SPRINT - quiet)).clamp(0., 1.).powi(2)
}
/// What a wild mob does in this tick. Nothing for one that sleeps on.
pub(crate) fn think(id: usize, scene: &Scene, hurt: Option<usize>) -> Option<Thought> {
    let (p, f) = (&scene.s.actors[id], &scene.play.fighters[id]);
    if f.ridden.is_some() || f.mount.is_some() {
        return None;
    }
    let b = f.beast.as_deref()?;
    let mut out = Thought {
        pad: Pad {
            aim: p.at + p.dir * 10.,
            ground: p.at,
            ..Default::default()
        },
        mind: b.mind.clone()?,
        doing: b.doing,
        glance: b.glance,
        asleep: false,
        heals: false,
    };
    let beat = scene.s.tick + id as u32;
    if let Some(c) = b.coming.filter(|c| c.age > 0)
        && p.hp > 0.
        && f.doll.is_none()
        && f.frozen == 0.
        && hurt.is_none()
        && (c.age <= 130 || b.place == Place::Air)
    {
        let home = &scene.play.herds[out.mind.home];
        c.walk(b, p, home, scene.play, &mut out);
        return Some(out);
    }
    let fights = matches!(out.mind.wish, Wish::Fight(_));
    let still = match b.place {
        Place::Ground => f.depth == 0. || b.model().has(Clip::Swimming),
        Place::Thread | Place::Sand => true,
        Place::Air | Place::Under => false,
    };
    let calm = hurt.is_none()
        && p.hp > 0.
        && (p.heat, p.chill, p.fall) == (0., 0., 0.)
        && p.velocity.length_squared() < 1e-4
        && f.doll.is_none()
        && f.frozen == 0.
        && b.act.is_none()
        && still
        && !fights
        && !matches!(out.mind.wish, Wish::Flee(..));
    let alone = |by: f32| (scene.eyes.iter()).all(|e| e.distance_squared(p.at) > by * by);
    out.asleep = calm
        && if b.asleep {
            !beat.is_multiple_of(PAUSE) || alone(ALONE)
        } else {
            // Once a burrow closes there is no more motion to finish.
            beat.is_multiple_of(if b.buried() { PAUSE } else { DOZE }) && alone(UNSEEN)
        };
    if out.asleep {
        return (!b.asleep).then_some(out);
    }
    if p.hp > 0. && f.doll.is_none() && f.frozen == 0. {
        let me = Me {
            id,
            p,
            f,
            b,
            row: b.kind.row(),
            herd: &scene.play.herds[out.mind.home],
            ground: Ground::of(b.kind, &scene.play.land).at_lift(if b.lifted() {
                b.base()
            } else {
                p.lift
            }),
            scene,
        };
        let near = |q: &Seen| !q.wild && q.at.distance_squared(p.at) < ALONE * ALONE;
        let due = beat.is_multiple_of(DOZE)
            || beat.is_multiple_of(PAUSE) && (fights || scene.people.iter().any(near));
        let mut mind = out.mind.clone();
        mind.left = mind.left.saturating_sub(1);
        mind.scare = mind.scare.saturating_add(1);
        mind.truce = mind.truce.saturating_sub(1);
        mind.barred.1 = mind.barred.1.saturating_sub(1);
        mind.finds_down(&me);
        if hurt.is_some() || due {
            mind.weigh(&me, hurt);
        }
        mind.press(&me, &mut out);
        // It lets go of the key, or it would not run again once it has its breath back.
        out.pad.sprint &= !f.tired;
        let whole = me.p.hp >= scene.play.balance.animal(b.kind).health;
        mind.fight.mends &= !whole && !matches!(mind.wish, Wish::Fight(_));
        out.heals = mind.fight.mends;
        out.mind = mind;
    }
    Some(out)
}
impl Mind {
    /// Somebody left the world.
    pub(crate) fn forget(&mut self, id: usize) {
        if matches!(self.wish, Wish::Watch(j) | Wish::Fight(j) if j == id) {
            (self.wish, self.left) = (Wish::Rest, 0);
        }
        self.used = self.used.filter(|u| u.0 != id);
    }
    pub fn new(home: usize, salt: usize) -> Self {
        Self {
            home,
            wish: Wish::Rest,
            left: 30 + (rand(salt * 3) * 200.) as u32,
            scare: u32::MAX,
            way: Vec2::ZERO,
            barred: (Vec2::ZERO, 0),
            down: None,
            from: Vec2::INFINITY,
            used: None,
            fight: Fight::default(),
            vain: 0,
            aloft: (0, false),
            truce: 0,
            hide: false,
            rolls: salt * 100_003,
        }
    }
    pub(super) fn roll(&mut self) -> f32 {
        self.rolls += 1;
        rand(self.rolls)
    }
    pub(super) fn ticks(&mut self, low: f32, high: f32) -> u32 {
        ((low + (high - low) * self.roll()) / DT) as u32
    }
    /// Sees what is around and decides.
    fn weigh(&mut self, me: &Me, hurt: Option<usize>) {
        let p = me.p;
        let (wanted, made) = (p.locomotion.length(), p.speed * WALK);
        if wanted > me.paces()[0] * 0.5 && made < wanted * 0.4 {
            self.barred = (p.dir, 90);
        }
        // In a throng its own kind hits it now and then, and it does not mind.
        let fighters = &me.scene.play.fighters;
        let hurt = hurt.filter(|&by| {
            by < fighters.len()
                && !(Beast::wild(&fighters[by]) && me.scene.s.actors[by].kind == p.kind)
        });
        match &me.row.temper {
            Temper::Fierce(how) => self.hunt(me, how, hurt),
            _ => self.graze(me, hurt),
        }
    }
    /// What those want who leave others alone.
    fn graze(&mut self, me: &Me, hurt: Option<usize>) {
        let (p, row, actors) = (me.p, me.row, &me.scene.s.actors);
        let bolts = me.b.kind.bolts();
        if me.b.kind == Beast::Goat && hurt.is_none() && self.sneak(me) {
            return;
        }
        let calm = matches!(row.temper, Temper::Calm);
        if let Some(by) = hurt {
            let from = actors[by].at;
            let spits = me.b.kind == Beast::Goblin
                || row.moves.iter().any(|m| matches!(m.what, What::Spit));
            let close = from.distance(p.at)
                < if let Some(far) = minds(me.b.kind) {
                    far
                } else if spits {
                    crate::sim::webs::RANGE
                } else {
                    me.b.kind.arm() + 2.5
                };
            let share = row.defends[usize::from(self.cornered(me, from))];
            if close && self.roll() < share {
                if bolts {
                    self.truce = 0;
                }
                self.defend(me, by);
            } else if !matches!(self.wish, Wish::Fight(_)) || self.fight.over() && me.b.free() {
                // What it has begun it brings to an end.
                self.escape(me, from, 0);
            }
        }
        if let Wish::Fight(foe) = self.wish {
            let q = &actors[foe];
            let far = q.at.distance(p.at) > minds(me.b.kind).unwrap_or(9.);
            let done = self.fight.over() && me.b.free() && !me.b.silent();
            if q.hp > 0. && !far && self.left > 0 && !done {
                let to = (q.at - p.at).normalize_or(p.dir);
                self.way = self.passage(me, false, |way| way.dot(to));
                return;
            }
            if calm {
                (self.wish, self.left) = (Wish::Watch(foe), self.ticks(2., 4.));
            } else {
                self.escape(me, q.at, 0);
            }
        }
        if bolts && self.truce > 0 {
            return;
        }
        let shy = |v: f32| row.shy + (row.hearing - row.shy).max(0.) * loud(v);
        let mut threat: Option<(f32, usize, Vec2, f32)> = None;
        for q in &me.scene.people {
            // Of all kinds only those that hunt are to be feared.
            if q.kind.is_some_and(|k| k == me.b.kind || !k.hunts()) {
                continue;
            }
            let d = q.at.distance(p.at);
            if d < row.sight.max(row.hearing)
                && level(
                    crate::terrain::TERRAIN.over(q.at, q.lift),
                    crate::terrain::TERRAIN.over(p.at, p.lift),
                )
            {
                let share = d / me.scene.play.fighters[q.id].noticed(shy(q.speed));
                if threat.is_none_or(|t| share < t.0) {
                    threat = Some((share, q.id, q.at, d));
                }
            }
        }
        if let Wish::Flee(from, passed) = self.wish {
            let again = threat.filter(|t| t.0 < 1.7);
            let from = again.map_or(from, |t| t.2);
            if !bolts && again.is_some() && self.left < 30 {
                self.left = self.ticks(1., 2.5);
            }
            if self.left > 0 {
                self.wish = Wish::Flee(from, passed);
                self.flee(me, from);
                let foe = again.filter(|t| t.3 < 2.6 && self.scare > 20);
                if let Some((_, foe, at, _)) = foe
                    && self.scare < 600
                    && self.cornered(me, at)
                {
                    // One chance for each fright.
                    self.scare = 600;
                    if self.roll() < row.defends[1] {
                        self.defend(me, foe);
                    }
                }
                return;
            }
            self.wish = match threat {
                Some((_, i, _, d)) => {
                    self.used = Some((i, d * 0.8));
                    Wish::Watch(i)
                }
                None => Wish::Rest,
            };
            if bolts {
                self.left = self.ticks(3., 4.5);
                self.truce = self.left;
                return;
            }
            self.left = if threat.is_some() {
                self.ticks(1.5, 3.)
            } else {
                self.ticks(1., 2.5)
            };
        }
        if !calm {
            if let Some(at) = self.startled(me) {
                self.escape(me, at, 0);
                return self.flee(me, at);
            }
            if let Some((share, _, at, _)) = threat
                && share < 1.
            {
                self.escape(me, at, 0);
                return self.flee(me, at);
            }
            let caught = me.scene.frights.iter().find(|(home, at, _, passed)| {
                *home == self.home && *passed < 2 && at.distance(p.at) < CATCHING
            });
            if let Some(&(_, _, from, passed)) = caught
                && from.distance(p.at) < AHEAD + CATCHING
            {
                self.escape(me, from, passed + 1);
                return self.flee(me, from);
            }
        }
        if let Some((share, i, _, d)) = threat
            && d < me.scene.play.fighters[i].noticed(row.sight)
            && share < 2.2
            && matches!(self.wish, Wish::Rest | Wish::Eat | Wish::Go(_))
            && me.b.place == Place::Ground
            && self.used.is_none_or(|(who, near)| who != i || d < near)
        {
            // It looks up once, and again when they have come closer.
            self.used = Some((i, d * 0.78));
            (self.wish, self.left) = (Wish::Watch(i), self.ticks(2., 5.));
        }
        if threat.is_none() {
            self.used = None;
        }
        if !self.goes_on(me) {
            self.idle(me);
        }
    }
    /// Whether it is still busy with what it does in peace. Looks for the way on.
    pub(super) fn goes_on(&mut self, me: &Me) -> bool {
        match self.wish {
            _ if self.left == 0 => false,
            Wish::Go(goal) if goal.distance(me.p.at) > THERE => {
                self.towards(me, goal);
                true
            }
            Wish::Go(_) => false,
            Wish::Fetch(at) => {
                self.towards(me, at);
                self.fetches(me, at)
            }
            _ => me.b.place != Place::Air,
        }
    }
    pub(super) fn towards(&mut self, me: &Me, goal: Vec2) {
        let ahead = (goal - me.p.at).normalize_or(me.p.dir);
        self.way = self.passage(me, true, |way| way.dot(ahead));
        if me.b.soars() {
            self.way = ahead;
        }
    }
    /// Where something bursts or cries out so close that it runs.
    pub(super) fn startled(&self, me: &Me) -> Option<Vec2> {
        let p = me.p;
        let near = (me.scene.noise.iter())
            .filter(|n| n.at.distance(p.at) < n.reach && (n.lift - p.lift).abs() < 2.5)
            .filter(|n| n.by != Some(me.b.kind));
        let nearest = near.min_by(|a, b| {
            let far = |n: &Noise| n.at.distance(p.at);
            far(a).total_cmp(&far(b))
        });
        nearest.map(|n| n.at)
    }
    /// The same, for those who are used to spells and arrows.
    pub(super) fn called_off(&self, me: &Me) -> Option<Vec2> {
        let mut cries = me.scene.noise.iter().filter(|n| n.by.is_some());
        let cry = cries.find(|n| {
            let close = n.at.distance(me.p.at) < n.reach && (n.lift - me.p.lift).abs() < 2.5;
            close && n.by != Some(me.b.kind)
        });
        cry.map(|n| n.at)
    }
    fn escape(&mut self, me: &Me, from: Vec2, passed: u8) {
        if !me.b.kind.bolts() {
            return self.run(from, passed);
        }
        if self.truce > 0 || matches!(self.wish, Wish::Flee(..)) {
            return;
        }
        self.wish = Wish::Flee(from, passed);
        self.left = if me.row.flies.is_some() {
            let up = if me.b.place == Place::Ground {
                me.b.model().length(Clip::TakeOff)
            } else {
                0.
            };
            self.ticks(up + 0.18, up + 0.35)
        } else {
            self.ticks(0.45, 0.65)
        };
        self.scare = 0;
    }
    pub(super) fn run(&mut self, from: Vec2, passed: u8) {
        self.wish = Wish::Flee(from, passed);
        self.left = self.ticks(3., 5.5);
        self.scare = 0;
    }
    /// The way out that leads furthest off.
    pub(super) fn flee(&mut self, me: &Me, from: Vec2) {
        let p = me.p;
        let off = (p.at - from).normalize_or(p.dir);
        let ran = self.way;
        let worth = |way: Vec2| way.dot(off) + 0.45 * way.dot(ran) + 0.15 * way.dot(p.dir);
        self.way = self.passage(me, true, worth);
    }
    /// Looks for the way down if it got onto the stairs or the upper floor of its house.
    fn finds_down(&mut self, me: &Me) {
        let p = me.p;
        if me.b.soars() || !me.ground.strays(p.at, p.lift) {
            self.down = None;
            return;
        }
        self.down = match self.down {
            Some((to, left)) if left > 0 && to.distance(p.at) > 0.2 => Some((to, left - 1)),
            _ => me.ground.way_down(p.at, p.lift).map(|to| (to, LOOKS)),
        };
    }
    /// The best way with ground to walk on. One that keeps `near` turns back before it is far from
    /// home.
    pub(super) fn passage(&self, me: &Me, near: bool, worth: impl Fn(Vec2) -> f32) -> Vec2 {
        let (p, herd) = (me.p, me.herd);
        let soars = me.b.soars();
        if let Some((to, _)) = self.down {
            return (to - p.at).normalize_or(p.dir);
        }
        if !soars && !me.ground.free(p.at) {
            // Out of the water, the house or the bush first.
            let out = foot::around(p.at).take(2000).find(|q| me.ground.free(*q));
            return (out.unwrap_or(herd.at) - p.at).normalize_or(p.dir);
        }
        let astray = p.at.distance(herd.at) - herd.radius;
        let pull = if near { astray / STRAY } else { 0. };
        let home = (herd.at - p.at).normalize_or_zero() * pull.clamp(0., 1.6);
        let ways = (0..16).map(|k| Vec2::from_angle(k as f32 * std::f32::consts::TAU / 16.));
        let best = ways
            .map(|way| {
                let open = if soars { AHEAD } else { me.room(way) };
                // A short way is worth little, and no way at all is worth nothing.
                let short = if open < 0.6 {
                    9.
                } else {
                    (AHEAD - open) * 0.28
                };
                let shut = self.barred.1 > 0 && way.dot(self.barred.0) > 0.6;
                let shut = f32::from(u8::from(shut)) * 4.;
                (worth(way) + way.dot(home) - short - shut, way)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        best.unwrap().1
    }
    /// Nothing but walls, water and cliffs on the side away from there. Whoever flies has a way out.
    fn cornered(&self, me: &Me, from: Vec2) -> bool {
        let off = (me.p.at - from).normalize_or(me.p.dir);
        let shut = |k: i32| me.room(Vec2::from_angle(k as f32 * 0.39).rotate(off)) < CORNER;
        me.row.flies.is_none() && (-4..=4).all(shut)
    }
    /// Nothing is the matter: eat, look up, walk on.
    fn idle(&mut self, me: &Me) {
        if self.steals(me) {
            return;
        }
        let away = me.p.at.distance(me.herd.at) > me.herd.radius;
        let grazed = self.wish == Wish::Eat;
        let r = self.roll();
        let airborne = me.b.place == Place::Air;
        if away || airborne || r < if grazed { 0.4 } else { 0.25 } {
            self.walk_on(me);
        } else if r < 0.8 {
            (self.wish, self.left) = (Wish::Eat, self.ticks(5., 14.));
        } else {
            (self.wish, self.left) = (Wish::Rest, self.ticks(2., 5.));
        }
    }
    /// Goes to another place of its herd.
    pub(super) fn walk_on(&mut self, me: &Me) {
        let (p, herd) = (me.p, me.herd);
        // It sees only a few steps ahead, so it can swing between two trees for good. A walk that led
        // nowhere makes it try another side.
        if let Wish::Go(goal) = self.wish
            && self.left == 0
            && goal.distance(p.at) > THERE
            && p.at.distance(self.from) < 1.5
        {
            let aside = Vec2::from_angle((self.roll() - 0.5) * 1.6);
            self.barred = (aside.rotate((goal - p.at).normalize_or(p.dir)), DETOUR);
        }
        self.from = p.at;
        let middle = me.middle(self.home);
        // Of a few places the one close to the others, so that the herd stays together.
        let mut best = (f32::MAX, p.at);
        for _ in 0..4 {
            let k = (self.roll() * herd.spots.len() as f32) as usize;
            let to = herd.spots[k.min(herd.spots.len() - 1)];
            let far = to.distance(p.at);
            let cost = to.distance(middle) * 0.7 + far * 0.5 + self.roll() * herd.radius * 0.8;
            let cost = cost + self.dislikes(me, to);
            if far > 1. && cost < best.0 {
                best = (cost, to);
            }
        }
        (self.wish, self.left) = (Wish::Go(best.1), self.ticks(5., 14.));
        self.towards(me, best.1);
    }
    /// Presses the keys for what it wants.
    fn press(&mut self, me: &Me, out: &mut Thought) {
        let (p, b) = (me.p, me.b);
        let actors = &me.scene.s.actors;
        let ease = me.paces()[0] / me.paces()[1];
        let mut eats = false;
        (out.glance, out.doing) = (0., Doing::Standing);
        if me.f.ails.has(Ail::Hold) {
            // It tears at what holds it, again and again.
            out.pad.press = (me.scene.s.tick % 16 < 8).then_some(Button::Space);
            out.doing = Doing::Fighting;
            return;
        }
        if b.kind == Beast::Werewolf && !b.stranger && b.free() && matches!(self.wish, Wish::Rest) {
            out.pad.press = Some(Button::One);
            return;
        }
        if self.comes_down(me, out) {
            return;
        }
        if b.bat() && !matches!(self.wish, Wish::Fight(_)) {
            out.pad.movement = (me.herd.at - p.at).normalize_or(p.dir);
            if b.next.is_none() && b.rest == 0 {
                out.pad.press = me.key(Place::Ground);
            }
            return;
        }
        if b.place == Place::Sand {
            if b.free() && b.rest == 0 && !matches!(self.wish, Wish::Rest | Wish::Lurk) {
                out.pad.press = me.key(Place::Ground);
            }
            return;
        }
        if b.place == Place::Air && b.kind.bolts() && self.truce > 0 {
            if !Animal::lands(p, me.scene.play.land.solid) {
                out.pad.movement = (me.herd.at - p.at).normalize_or(p.dir);
            } else if b.next.is_none() {
                out.pad.press = me.key(Place::Ground);
            }
            return;
        }
        match self.wish {
            Wish::Rest | Wish::Lurk => {
                if b.free() && b.rest == 0 && me.key(Place::Sand).is_some() && me.leads(Place::Sand)
                {
                    out.pad.press = me.key(Place::Sand);
                    return;
                }
                // Now and then it turns its head.
                let turn = rand(self.rolls + (self.left / 100) as usize);
                out.glance = if turn < 0.5 { 0. } else { (turn - 0.75) * 3.6 };
                if self.wish == Wish::Lurk {
                    self.lurks(me, out);
                }
            }
            Wish::Eat => (eats, out.doing) = (true, Doing::Eating),
            Wish::Go(goal) => {
                out.pad.movement = self.way * ease;
                out.doing = Doing::Walking;
                self.wing(me, goal, out);
                if b.kind == Beast::Goblin && b.holds.is_some() {
                    out.pad.movement = self.way;
                    out.pad.sprint = true;
                }
                self.lays_down(me, goal, out);
            }
            Wish::Fetch(at) => {
                out.pad.movement = self.way * ease;
                out.doing = Doing::Walking;
                self.wing(me, at, out);
                self.picks(me, at, out);
            }
            Wish::Watch(i) => {
                let turn = p.dir.angle_to((actors[i].at - p.at).normalize_or(p.dir));
                out.glance = -turn;
                out.doing = Doing::Watching;
                if turn.abs() > 1.9 {
                    // It cannot look behind itself, so it takes a step around.
                    out.pad.movement = (actors[i].at - p.at).normalize_or(p.dir) * 0.05;
                }
            }
            Wish::Home => {
                out.pad.movement = self.way;
                out.pad.sprint = true;
                out.doing = Doing::Fleeing;
            }
            Wish::Flee(..) => {
                out.pad.movement = self.way;
                out.pad.sprint = true;
                out.doing = Doing::Fleeing;
                let turned = p.dir.dot(self.way) > 0.6;
                // One leap for each fright of its own, and none that ends in the river.
                let leaps = self.scare == 12 && turned && rand(self.rolls) < me.row.leaps;
                if leaps && me.room(p.dir) > AHEAD * 0.7 {
                    out.pad.press = Some(Button::Space);
                }
                if me.row.flies.is_some() && self.rises(me) {
                    out.pad.press = Some(Button::Space);
                }
            }
            Wish::Fight(foe) => return self.strike(me, foe, out),
        }
        let rush = b.kind == Beast::Horse
            && matches!(self.wish, Wish::Flee(from, _) if from.distance(p.at) < me.row.shy);
        if rush || matches!(b.kind, Beast::Goat | Beast::Ibex) {
            self.hoof_escape(me, out);
        }
        if b.kind.upright() && out.pad.movement != Vec2::ZERO {
            // It has a face like a person, and that goes first.
            out.pad.aim = p.at + self.way * 10.;
        }
        if eats != b.eating && b.free() {
            out.pad.pickup = true;
        }
    }
    /// Whether it can take off now.
    fn rises(&self, me: &Me) -> bool {
        me.b.place == Place::Ground && me.b.free() && me.b.rest == 0 && me.leads(Place::Air)
    }
    /// Whoever has wings takes them for a long way, and comes down at its end.
    fn wing(&self, me: &Me, goal: Vec2, out: &mut Thought) {
        if me.row.flies.is_none() {
            return;
        }
        let far = goal.distance(me.p.at);
        if me.b.place == Place::Air {
            // It slows down on the last metres, or it would fly around the place for ever.
            out.pad.movement = self.way * (far / 6.).clamp(0.3, 1.);
            // The dragon cannot fly a narrower bend.
            let near = if me.b.kind == Beast::Dragon {
                4.
            } else {
                LANDS
            };
            if far < near && me.b.next.is_none() {
                out.pad.press = me.down();
            }
        } else if far > WINGS && self.rises(me) {
            out.pad.press = me.key(Place::Air);
        }
    }
}
impl Beast {
    /// These clear the danger in a short burst, then stop to look back.
    fn bolts(self) -> bool {
        matches!(
            self,
            Self::Horse | Self::Pigeon | Self::Parrot | Self::Raven
        )
    }
    /// Whether this one is wild and not somebody's.
    pub(crate) fn wild(f: &Fighter) -> bool {
        f.ridden.is_none() && f.beast.as_ref().is_some_and(|b| b.mind.is_some())
    }
    /// Nobody is close enough to see this one, so it does not move until somebody comes.
    pub(crate) fn asleep(f: &Fighter) -> bool {
        f.beast.as_ref().is_some_and(|b| b.asleep)
    }
    /// Whether this kind goes for others.
    pub(crate) fn hunts(self) -> bool {
        matches!(self.row().temper, Temper::Fierce(_))
    }
}

/// The pursuer stays close enough to keep frightening the animal.
#[test]
fn short_escapes_end_on_the_ground_before_another_burst() {
    use crate::sim::{Part, Server};
    let at = Vec2::new(0., 12.);
    let part = |at| Part {
        name: "One".into(),
        at,
        dir: Vec2::X,
        human: 0,
        kit: vec![],
        runes: 0,
        skills: Default::default(),
    };
    for kind in [Beast::Horse, Beast::Pigeon, Beast::Parrot, Beast::Raven] {
        let mut s = Server::crowd(5, &[part(at - Vec2::X * 2.), part(at)]);
        s.loose(kind, &[1]);
        let mut flew = false;
        let mut landed = false;
        let mut bursts = 0;
        let mut running = false;
        for tick in 0..420 {
            let actors = &mut s.state.actors;
            let play = s.state.play.as_mut().unwrap();
            play.land.crowd = None;
            let b = play.fighters[1].beast.as_ref().unwrap();
            let flees = matches!(b.mind.as_ref().unwrap().wish, Wish::Flee(..));
            if flees && !running {
                bursts += 1;
            }
            running = flees;
            flew |= b.place == Place::Air;
            landed |= flew && b.place == Place::Ground && bursts == 1;
            if tick == 210 {
                let distance = actors[1].at.distance(at);
                assert!(distance > 2., "{kind:?}: {distance}");
                assert!(!running && bursts == 1, "{kind:?}");
            }
            actors[0].at = actors[1].at - Vec2::X * 2.;
            play.fighters[0].previous_at = actors[0].at;
            s.play_step([Pad::default()]);
        }
        assert_eq!(flew, kind != Beast::Horse);
        assert_eq!(landed, flew, "{kind:?}");
        assert_eq!(bursts, 2, "{kind:?}");
    }
}
/// The places from which somebody looks at the world: bodies and ghosts of all who are not wild.
fn eyes(actors: &[Actor], fighters: &[Fighter]) -> impl Iterator<Item = Vec2> {
    let led = (actors.iter().zip(fighters)).filter(|(_, f)| !Beast::wild(f));
    led.flat_map(|(p, f)| {
        let there = p.kind != Body::Gone || f.beast.is_some() || f.wisp.is_some();
        let ghost = f.ghost.as_ref().map(|g| g.me.at);
        there.then_some(p.at).into_iter().chain(ghost)
    })
}
/// Whether somebody could see this place.
pub(crate) fn watched(actors: &[Actor], fighters: &[Fighter], at: Vec2, reach: f32) -> bool {
    eyes(actors, fighters).any(|e| e.distance(at) < reach)
}
