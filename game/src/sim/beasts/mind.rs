//! What a wild animal wants: to eat in peace and to be far from trouble. It presses the same keys
//! as a player.
use super::{
    Beast,
    ground::open,
    herds::Herd,
    moves::{Button, Cry},
    pose::{Animal, Doing, Place},
};
use crate::{
    draw::rand,
    sim::{
        Actor, Arrow, Body, DT, Effect, Kind, Snapshot, Spell, foot, level,
        motion::{SPRINT, WALK},
        play::{Fighter, Pad},
    },
};
use glam::{Vec2, Vec3Swizzles};

/// Ticks between two thoughts, and the same with nobody within `ALONE` metres.
const PAUSE: u32 = 6;
const DOZE: u32 = 60;
const ALONE: f32 = 60.;
/// With nobody this close a calm animal falls asleep. It wakes when somebody comes within `ALONE`,
/// and the widest view ends at 32 m.
const UNSEEN: f32 = 70.;
/// Metres to a spell or an arrow that frighten, and to a neighbour whose fright is catching.
const FRIGHT: f32 = 6.5;
const CATCHING: f32 = 11.;
/// Metres it looks ahead for free ground, and its steps in doing so.
const AHEAD: f32 = 7.;
const STEP: f32 = 0.5;
/// With less free ground than this in every direction it is cornered.
const CORNER: f32 = 2.5;
/// How far past the pasture an animal runs before it turns back.
const STRAY: f32 = 18.;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Wish {
    Rest,
    Eat,
    /// Walk there.
    Go(Vec2),
    /// Look at somebody.
    Watch(usize),
    /// Away from there. How often this fright was passed on already.
    Flee(Vec2, u8),
    Fight(usize),
}
#[derive(Clone, Debug)]
pub(crate) struct Mind {
    /// Number of its herd.
    pub home: usize,
    wish: Wish,
    /// Ticks for which the wish lasts.
    left: u32,
    /// Ticks since it was frightened.
    scare: u32,
    /// The way it goes now.
    way: Vec2,
    /// A way that something stops, a fence for one, and the ticks until it tries it again.
    barred: (Vec2, u32),
    /// Who it has got used to, and how close they may come before it looks again.
    used: Option<(usize, f32)>,
    /// Blows it still wants to strike.
    blows: u32,
    /// Counts what it rolled.
    rolls: usize,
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
            used: None,
            blows: 0,
            rolls: salt * 100_003,
        }
    }
    fn roll(&mut self) -> f32 {
        self.rolls += 1;
        rand(self.rolls)
    }
    fn ticks(&mut self, low: f32, high: f32) -> u32 {
        ((low + (high - low) * self.roll()) / DT) as u32
    }
}
/// Something flies, bursts or cries out and frightens whoever is near.
struct Noise {
    at: Vec2,
    lift: f32,
    reach: f32,
    /// The kind that does not mind.
    by: Option<Beast>,
}
/// What everybody can see and hear in this tick.
pub(crate) struct Scene {
    herds: &'static [Herd],
    /// People and animals.
    actors: Vec<Actor>,
    /// Persons who are there: number, place, height and speed.
    people: Vec<(usize, Vec2, f32, f32)>,
    eyes: Vec<Vec2>,
    noise: Vec<Noise>,
    /// Animals that run from something: herd, place, what they fear and how often it was passed on.
    frights: Vec<(usize, Vec2, Vec2, u8)>,
    /// Where each herd stands on average.
    middles: Vec<Vec2>,
}
impl Scene {
    pub fn of(s: &Snapshot, herds: &'static [Herd]) -> Self {
        let play = s.play.as_ref().unwrap();
        let mut middles = vec![(Vec2::ZERO, 0.); herds.len()];
        let mut frights = vec![];
        let mut people = vec![];
        for (i, (p, f)) in s.actors.iter().zip(&play.fighters).enumerate() {
            if p.hp <= 0. {
                continue;
            }
            let Some(mind) = f.beast.as_ref().and_then(|b| b.mind.as_ref()) else {
                people.push((i, p.at, p.lift, p.locomotion.length()));
                continue;
            };
            let sum = &mut middles[mind.home];
            *sum = (sum.0 + p.at, sum.1 + 1.);
            if let Wish::Flee(from, passed) = mind.wish
                && mind.scare < 90
            {
                frights.push((mind.home, p.at, from, passed));
            }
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
            herds,
            actors: s.actors[..play.fighters.len()].to_vec(),
            people,
            eyes: eyes(&s.actors, &play.fighters).collect(),
            noise: sudden.chain(cries).collect(),
            frights,
            middles: (middles.iter().zip(herds))
                .map(|((sum, n), herd)| if *n > 0. { *sum / *n } else { herd.at })
                .collect(),
        }
    }
}
/// Metres of free ground in this direction.
fn free(at: Vec2, way: Vec2) -> f32 {
    let steps = (AHEAD / STEP) as usize;
    let ahead = (1..=steps).take_while(|k| open(at + way * (*k as f32 * STEP)));
    ahead.count() as f32 * STEP
}
/// The pad of a wild animal in this tick.
pub(crate) fn think(
    id: usize,
    tick: u32,
    f: &mut Fighter,
    scene: &Scene,
    hurt: Option<usize>,
) -> Pad {
    let p = &scene.actors[id];
    let mut pad = Pad {
        aim: p.at + p.dir * 10.,
        ground: p.at,
        ..Default::default()
    };
    let tired = f.tired;
    let Some(b) = f.beast.as_deref_mut() else {
        return pad;
    };
    let Some(mut mind) = b.mind.take() else {
        return pad;
    };
    let beat = tick + id as u32;
    let calm = hurt.is_none()
        && p.hp > 0.
        && (p.heat, p.chill, p.fall) == (0., 0., 0.)
        && p.velocity.length_squared() < 1e-4
        && f.doll.is_none()
        && (f.frozen, f.depth) == (0., 0.)
        && b.act.is_none()
        && b.place == Place::Ground
        && !matches!(mind.wish, Wish::Flee(..) | Wish::Fight(_));
    let alone = |by: f32| (scene.eyes.iter()).all(|e| e.distance_squared(p.at) > by * by);
    b.asleep = calm
        && if b.asleep {
            !beat.is_multiple_of(PAUSE) || alone(ALONE)
        } else {
            beat.is_multiple_of(DOZE) && alone(UNSEEN)
        };
    if b.asleep {
        b.mind = Some(mind);
        return pad;
    }
    if p.hp > 0. && f.doll.is_none() && f.frozen == 0. {
        let near = |q: &(usize, Vec2, f32, f32)| q.1.distance_squared(p.at) < ALONE * ALONE;
        let due = beat.is_multiple_of(DOZE)
            || beat.is_multiple_of(PAUSE) && scene.people.iter().any(near);
        mind.left = mind.left.saturating_sub(1);
        mind.scare = mind.scare.saturating_add(1);
        mind.barred.1 = mind.barred.1.saturating_sub(1);
        if hurt.is_some() || due {
            mind.weigh(p, b, scene, hurt);
        }
        mind.press(p, b, &scene.actors, &mut pad);
        // It lets go of the key, or it would not run again once it has its breath back.
        pad.sprint &= !tired;
    }
    b.mind = Some(mind);
    pad
}
impl Mind {
    /// Sees what is around and decides.
    fn weigh(&mut self, p: &Actor, b: &Animal, scene: &Scene, hurt: Option<usize>) {
        let row = b.kind.row();
        let herd = &scene.herds[self.home];
        let (wanted, made) = (p.locomotion.length(), p.speed * WALK);
        if wanted > row.paces[0] * 0.5 && made < wanted * 0.4 {
            self.barred = (p.dir, 90);
        }
        if let Some(by) = hurt.filter(|by| *by < scene.actors.len()) {
            let from = scene.actors[by].at;
            let close = from.distance(p.at) < b.kind.arm() + 2.5;
            let share = row.defends[usize::from(self.cornered(p, from))];
            if close && self.roll() < share {
                (self.wish, self.blows) = (Wish::Fight(by), 1 + (self.roll() * 2.) as u32);
                self.left = self.ticks(4., 7.);
            } else if !matches!(self.wish, Wish::Fight(_)) || self.blows == 0 {
                self.run(from, 0);
            }
        }
        if let Wish::Fight(foe) = self.wish {
            let q = &scene.actors[foe];
            let far = q.at.distance(p.at) > 9.;
            if q.hp > 0. && !far && self.left > 0 && self.blows > 0 {
                self.way = self.passage(p, herd, |way| way.dot((q.at - p.at).normalize_or(p.dir)));
                return;
            }
            self.run(q.at, 0);
        }
        // Whoever runs is heard further than one who walks slowly.
        let shy = |v: f32| {
            let loud = ((v - 0.3 * WALK) / (SPRINT - 0.3 * WALK)).clamp(0., 1.);
            row.shy + (row.hearing - row.shy).max(0.) * loud * loud
        };
        let mut threat: Option<(f32, usize, Vec2, f32)> = None;
        for &(i, at, lift, speed) in &scene.people {
            let d = at.distance(p.at);
            if d < row.sight.max(row.hearing) && level(lift, p.lift) {
                let share = d / shy(speed);
                if threat.is_none_or(|t| share < t.0) {
                    threat = Some((share, i, at, d));
                }
            }
        }
        if let Wish::Flee(from, passed) = self.wish {
            let again = threat.filter(|t| t.0 < 1.7);
            let from = again.map_or(from, |t| t.2);
            if again.is_some() && self.left < 30 {
                self.left = self.ticks(1., 2.5);
            }
            if self.left > 0 {
                self.wish = Wish::Flee(from, passed);
                self.flee(p, herd, from);
                let foe = again.filter(|t| t.3 < 2.6 && self.scare > 20);
                if let Some((_, foe, at, _)) = foe
                    && self.scare < 600
                    && self.cornered(p, at)
                {
                    // One chance for each fright.
                    self.scare = 600;
                    if self.roll() < row.defends[1] {
                        (self.wish, self.blows) = (Wish::Fight(foe), 1);
                        self.left = self.ticks(2., 4.);
                    }
                }
                return;
            }
            (self.wish, self.left) = match threat {
                Some((_, i, _, d)) => {
                    self.used = Some((i, d * 0.8));
                    (Wish::Watch(i), self.ticks(1.5, 3.))
                }
                None => (Wish::Rest, self.ticks(1., 2.5)),
            };
        }
        let noise = (scene.noise.iter())
            .filter(|n| n.at.distance(p.at) < n.reach && (n.lift - p.lift).abs() < 2.5)
            .filter(|n| n.by != Some(b.kind))
            .min_by(|a, b| a.at.distance(p.at).total_cmp(&b.at.distance(p.at)));
        if let Some(noise) = noise {
            self.run(noise.at, 0);
            return self.flee(p, herd, noise.at);
        }
        if let Some((share, _, at, _)) = threat
            && share < 1.
        {
            self.run(at, 0);
            return self.flee(p, herd, at);
        }
        let caught = scene.frights.iter().find(|(home, at, _, passed)| {
            *home == self.home && *passed < 2 && at.distance(p.at) < CATCHING
        });
        if let Some(&(_, _, from, passed)) = caught
            && from.distance(p.at) < AHEAD + CATCHING
        {
            self.run(from, passed + 1);
            return self.flee(p, herd, from);
        }
        if let Some((share, i, _, d)) = threat
            && d < row.sight
            && share < 2.2
            && !matches!(self.wish, Wish::Watch(_))
            && self.used.is_none_or(|(who, near)| who != i || d < near)
        {
            // It looks up once, and again when they have come closer.
            self.used = Some((i, d * 0.78));
            (self.wish, self.left) = (Wish::Watch(i), self.ticks(2., 5.));
        }
        if threat.is_none() {
            self.used = None;
        }
        match self.wish {
            Wish::Go(goal) if self.left > 0 && goal.distance(p.at) > 0.5 => {
                let ahead = (goal - p.at).normalize_or(p.dir);
                self.way = self.passage(p, herd, |way| way.dot(ahead));
            }
            _ if self.left > 0 && !matches!(self.wish, Wish::Go(_)) => {}
            _ => self.idle(p, herd, scene.middles[self.home]),
        }
    }
    fn run(&mut self, from: Vec2, passed: u8) {
        self.wish = Wish::Flee(from, passed);
        self.left = self.ticks(3., 5.5);
        self.scare = 0;
    }
    /// The way out that leads furthest off.
    fn flee(&mut self, p: &Actor, herd: &Herd, from: Vec2) {
        let off = (p.at - from).normalize_or(p.dir);
        let ran = self.way;
        self.way = self.passage(p, herd, |way| {
            way.dot(off) + 0.45 * way.dot(ran) + 0.15 * way.dot(p.dir)
        });
    }
    /// The best way with ground to walk on.
    fn passage(&self, p: &Actor, herd: &Herd, worth: impl Fn(Vec2) -> f32) -> Vec2 {
        if !open(p.at) {
            // Out of the water, the house or the bush first.
            let out = foot::around(p.at).take(2000).find(|q| open(*q));
            return (out.unwrap_or(herd.at) - p.at).normalize_or(p.dir);
        }
        let astray = p.at.distance(herd.at) - herd.radius;
        let home = (herd.at - p.at).normalize_or_zero() * (astray / STRAY).clamp(0., 1.6);
        let ways = (0..16).map(|k| Vec2::from_angle(k as f32 * std::f32::consts::TAU / 16.));
        let best = ways
            .map(|way| {
                let open = free(p.at, way);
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
    /// Nothing but walls, water and cliffs on the side away from there.
    fn cornered(&self, p: &Actor, from: Vec2) -> bool {
        let off = (p.at - from).normalize_or(p.dir);
        (-4..=4).all(|k| {
            let way = Vec2::from_angle(k as f32 * 0.39).rotate(off);
            free(p.at, way) < CORNER
        })
    }
    /// Nothing is the matter: eat, look up, walk on.
    fn idle(&mut self, p: &Actor, herd: &Herd, middle: Vec2) {
        let away = p.at.distance(herd.at) > herd.radius;
        let grazed = self.wish == Wish::Eat;
        let r = self.roll();
        if away || r < if grazed { 0.4 } else { 0.25 } {
            // Of a few places the one close to the others, so that the herd stays together.
            let mut best = (f32::MAX, p.at);
            for _ in 0..4 {
                let k = (self.roll() * herd.spots.len() as f32) as usize;
                let to = herd.spots[k.min(herd.spots.len() - 1)];
                let far = to.distance(p.at);
                let cost = to.distance(middle) * 0.7 + far * 0.5 + self.roll() * herd.radius * 0.8;
                if far > 1. && cost < best.0 {
                    best = (cost, to);
                }
            }
            (self.wish, self.left) = (Wish::Go(best.1), self.ticks(5., 14.));
            let ahead = (best.1 - p.at).normalize_or(p.dir);
            self.way = self.passage(p, herd, |way| way.dot(ahead));
        } else if r < 0.8 {
            (self.wish, self.left) = (Wish::Eat, self.ticks(5., 14.));
        } else {
            (self.wish, self.left) = (Wish::Rest, self.ticks(2., 5.));
        }
    }
    /// Presses the keys for what it wants.
    fn press(&mut self, p: &Actor, b: &mut Animal, actors: &[Actor], pad: &mut Pad) {
        let row = b.kind.row();
        let ease = row.paces[0] / row.paces[1];
        let mut eats = false;
        b.glance = 0.;
        b.doing = Doing::Standing;
        match self.wish {
            Wish::Rest => {
                // Now and then it turns its head.
                let turn = rand(self.rolls + (self.left / 100) as usize);
                b.glance = if turn < 0.5 { 0. } else { (turn - 0.75) * 3.6 };
            }
            Wish::Eat => (eats, b.doing) = (true, Doing::Eating),
            Wish::Go(_) => {
                pad.movement = self.way * ease;
                b.doing = Doing::Walking;
            }
            Wish::Watch(i) => {
                let turn = p.dir.angle_to((actors[i].at - p.at).normalize_or(p.dir));
                b.glance = -turn;
                b.doing = Doing::Watching;
                if turn.abs() > 1.9 {
                    // It cannot look behind itself, so it takes a step around.
                    pad.movement = (actors[i].at - p.at).normalize_or(p.dir) * 0.05;
                }
            }
            Wish::Flee(..) => {
                pad.movement = self.way;
                pad.sprint = true;
                b.doing = Doing::Fleeing;
                let turned = p.dir.dot(self.way) > 0.6;
                // One leap for each fright of its own, and none that ends in the river.
                let leaps = self.scare == 12 && turned && rand(self.rolls) < row.leaps;
                if leaps && free(p.at, p.dir) > AHEAD * 0.7 {
                    pad.press = Some(Button::Space);
                }
            }
            Wish::Fight(foe) => {
                b.doing = Doing::Fighting;
                let q = &actors[foe];
                let to = q.at - p.at;
                let reach = b.kind.arm() + q.radius() * 0.5;
                if b.striking().is_some() {
                    pad.aim = q.at;
                } else if to.length() < reach * 0.92 {
                    pad.aim = q.at;
                    if p.dir.dot(to.normalize_or(p.dir)) > 0.9 && b.free() && b.rest == 0 {
                        pad.press = Some(Button::Left);
                        self.blows -= 1;
                        self.left = self.left.max(90);
                        if self.blows == 0 {
                            // Long enough for this one to land.
                            self.blows = 1;
                            self.left = b.kind.strike_pause();
                        }
                    } else {
                        pad.movement = to.normalize_or(p.dir) * 0.05;
                    }
                } else {
                    pad.movement = self.way;
                    pad.sprint = to.length() > 4.;
                }
            }
        }
        if eats != b.eating && b.free() {
            pad.pickup = true;
        }
    }
}
impl Beast {
    /// Whether this one is wild and not somebody's.
    pub(crate) fn wild(f: &Fighter) -> bool {
        f.beast.as_ref().is_some_and(|b| b.mind.is_some())
    }
    /// Nobody is close enough to see this one, so it does not move until somebody comes.
    pub(crate) fn asleep(f: &Fighter) -> bool {
        f.beast.as_ref().is_some_and(|b| b.asleep)
    }
}
/// The places from which somebody looks at the world: bodies and ghosts of all who are not wild.
fn eyes(actors: &[Actor], fighters: &[Fighter]) -> impl Iterator<Item = Vec2> {
    let led = (actors.iter().zip(fighters)).filter(|(_, f)| !Beast::wild(f));
    led.flat_map(|(p, f)| {
        let there = p.kind != Body::Gone || f.beast.is_some();
        let ghost = f.ghost.as_ref().map(|g| g.me.at);
        there.then_some(p.at).into_iter().chain(ghost)
    })
}
/// Whether somebody could see this place.
pub(crate) fn watched(actors: &[Actor], fighters: &[Fighter], at: Vec2, reach: f32) -> bool {
    eyes(actors, fighters).any(|e| e.distance(at) < reach)
}
