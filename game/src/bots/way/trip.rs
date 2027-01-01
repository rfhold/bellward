//! Walks one character to its goal: straight where it can, else along a way from the search.
use super::{
    AHEAD,
    map::PITCH,
    past,
    search::{Ask, CROWD, JAM, Land, Want, Ways},
    turned,
};
use crate::{
    bots::{
        sight::room,
        view::{BODY, Solid, View},
    },
    sim::{
        Actor, WORLD,
        items::PICKUP_REACH,
        solid::{level, reaches},
    },
    terrain::TERRAIN,
};
use glam::Vec2;

/// A place counts as reached from this much further, as for scripts.
const SLACK: f32 = 0.3;
/// Hands reach a thing from here, a little closer than by the rules.
const GRASP: f32 = PICKUP_REACH - 0.01;
/// The closest node to a place with room is not further.
const NEXT: f32 = 0.36;
/// So many ends of a walk are tried for one from which the goal is open.
const TRIES: usize = 80;
/// Goals further away are not looked for in a straight line.
const SIGHT: f32 = 12.;
/// Times that somebody walks straight to a goal in sight and loses it again.
const FOOLED: u32 = 2;
/// Ticks without getting nearer until another way is looked for.
const STUCK: u32 = 120;
/// Ticks without getting nearer until one goes on from place to place, and for how many places.
const CAREFUL: u32 = 24;
const PLACES: usize = 14;
/// Ticks between two searches after a goal that moves.
const REST: u32 = 30;
/// Ticks off the way until it is looked for again.
const LOST: u32 = 15;

/// Where somebody wants to go.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::bots) struct Goal {
    pub at: Vec2,
    /// None: on my floor, or else as low as there is one.
    pub height: Option<f32>,
    pub near: f32,
    /// It is a thing, and these lie around it.
    pub among: Option<Vec<Vec2>>,
}
impl Goal {
    /// The node to end on.
    fn end(&self, land: &Land, here: u32) -> Option<u32> {
        let map = land.map;
        let (me, area) = (map.nodes[here as usize], land.area(here));
        // A little less, since nobody stops exactly on a place.
        let far = self
            .among
            .as_ref()
            .map_or(self.near + SLACK - 0.04, |_| GRASP);
        let fine = |i: &u32| {
            let n = &map.nodes[*i as usize];
            let p = map.at(*i);
            (n.area == area || n.area == 0 && me.area == 0)
                && p.distance(self.at) < far
                && self.height.is_none_or(|h| level(n.height, h))
                && (self.among.is_none() || self.grabs(p, n.height))
                && !land.blocked(*i)
        };
        let worth = |i: &u32| {
            let n = &map.nodes[*i as usize];
            let off = map.at(*i).distance(self.at);
            let mine = me.floor > 0 && n.floor == me.floor || self.height.is_some();
            let high = self
                .height
                .map_or(n.height / 1.5, |h| (n.height - h).abs() / 0.3);
            // Nobody goes down into a cave for a place that lies under the sky too, or the other way.
            let below = |at: Vec2, height: f32| crate::terrain::cave::below(at, height);
            let other = self.height.is_none()
                && below(map.at(*i), n.height) != below(map.at(here), me.height);
            // Beside the place itself the floor counts first.
            (other, off > NEXT, !mine, high as i32, (off * 1000.) as i32)
        };
        let all = map.around(self.at, far).filter(fine);
        let mut all: Vec<_> = all.map(|i| (worth(&i), i)).collect();
        all.sort_unstable();
        let open = |i: u32| self.open(map.at(i), map.nodes[i as usize].height);
        let side = all.iter().take(TRIES).find(|(_, i)| open(*i));
        side.or(all.first()).map(|(_, i)| *i)
    }
    /// Whether a place is on the same side of the walls, and in the room if it is in one.
    fn open(&self, p: Vec2, height: f32) -> bool {
        let at = self.height.unwrap_or(height);
        room(p, height) == room(self.at, at) && reaches(Some(&WORLD), p, height, self.at, at)
    }
    /// Whether hands at a place take this thing and no other.
    fn grabs(&self, p: Vec2, height: f32) -> bool {
        let far = p.distance(self.at);
        let mut others = self.among.iter().flatten();
        far < GRASP
            && others.all(|o| o.distance(p) > far + 0.05)
            && reaches(
                Some(&WORLD),
                p,
                height,
                self.at,
                self.height.unwrap_or(height),
            )
    }
    fn like(&self, other: &Self) -> bool {
        let same = match (self.height, other.height) {
            (Some(a), Some(b)) => (a - b).abs() < 0.5,
            (a, b) => a == b,
        };
        same && self.at.distance(other.at) < 0.1
            && self.near == other.near
            && self.among.is_some() == other.among.is_some()
    }
}
/// What the legs do now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::bots) enum Leg {
    Go(Vec2),
    There,
    NoWay,
}
/// The world for the legs of one character.
pub(in crate::bots) struct Guide<'a> {
    pub ways: &'a mut Ways,
    pub actors: &'a [Actor],
    pub who: usize,
}

#[derive(Clone, Debug, Default)]
pub(in crate::bots) struct Trip {
    goal: Option<Goal>,
    end: Option<u32>,
    way: Vec<u32>,
    /// How far along it.
    at: usize,
    asked: bool,
    flees: bool,
    /// So many places are still walked one by one.
    careful: usize,
    /// The way leads round something that stopped me, so it is kept for a while.
    round: bool,
    rest: u32,
    lost: u32,
    /// The least that was left, and the ticks since then.
    best: f32,
    idle: u32,
    /// How often I left the way because the goal was in sight.
    left: u32,
    /// Who stands on the way, in the moment in which I have been stuck for long enough.
    pub blocked: Option<usize>,
    /// Who is followed, and where it was seen last.
    pub seen: Option<(usize, Vec2, f32)>,
    /// Whether a cliff was on the line of a ghost, and the ticks until it looks again.
    cliff: (bool, u32),
}

/// A step that knows trees and people, and walls and water from the map.
fn step(
    land: &Land,
    here: Option<u32>,
    me: Vec2,
    to: Vec2,
    solids: &[Solid],
    side: &mut f32,
) -> Vec2 {
    turned(me, to, side, |dir, reach| {
        past(me, dir, reach, solids)
            && here.is_none_or(|here| {
                let water = land.map.nodes[here as usize].water;
                (land.line(here, me + dir * reach, water, false)).is_some()
            })
    })
}

impl Trip {
    pub fn forget(&mut self, guide: &mut Guide) {
        if self.asked {
            guide.ways.forget(guide.who);
        }
        *self = Self {
            seen: self.seen,
            cliff: self.cliff,
            ..Self::default()
        };
    }
    /// Does a cliff stand between a ghost and its goal?
    pub fn cliff(&mut self, me: Vec2, goal: Vec2) -> bool {
        self.cliff.1 = self.cliff.1.saturating_sub(1);
        if self.cliff.1 == 0 {
            let n = me.distance(goal).ceil().max(1.);
            let on = |k: i32| TERRAIN.cliff(me.lerp(goal, k as f32 / n)).is_some();
            self.cliff = ((0..n as i32).any(on), 30);
        }
        self.cliff.0
    }
    /// Just on into a direction, round what stands there.
    pub fn plain(guide: &Guide, view: &View, to: Vec2, solids: &[Solid], side: &mut f32) -> Vec2 {
        // Whoever is told to go this way over the edge of the island in the sky jumps.
        let sky = &crate::terrain::TERRAIN;
        if sky.sky(view.me.at) && sky.shore(to) > 0. {
            return (to - view.me.at).normalize_or_zero();
        }
        let land = guide.ways.land(guide.actors);
        let here = land.map.here(view.me.at, view.me.height);
        step(&land, here, view.me.at, to, solids, side)
    }
    /// Can I walk straight to somebody?
    pub fn open(guide: &Guide, view: &View, to: Vec2, height: f32) -> bool {
        let land = guide.ways.land(guide.actors);
        let here = land.map.here(view.me.at, view.me.height);
        here.zip(land.map.here(to, height))
            .is_some_and(|(a, b)| land.sees(a, b))
    }
    /// The next step to a goal. `busy`: something else keeps me from walking.
    pub fn toward(
        &mut self,
        guide: &mut Guide,
        view: &View,
        goal: Goal,
        solids: &[Solid],
        side: &mut f32,
        busy: bool,
    ) -> Leg {
        self.walk(
            guide,
            Feet {
                at: view.me.at,
                height: view.me.height,
            },
            goal,
            solids,
            side,
            busy,
        )
    }
    fn walk(
        &mut self,
        guide: &mut Guide,
        me: Feet,
        goal: Goal,
        solids: &[Solid],
        side: &mut f32,
        busy: bool,
    ) -> Leg {
        self.blocked = None;
        if self.flees {
            self.forget(guide);
        }
        let news = self.news(guide);
        let land = guide.ways.land(guide.actors);
        let map = land.map;
        let Some(here) = map.here(me.at, me.height) else {
            // In the air, or on top of something.
            return Leg::Go(step(&land, None, me.at, goal.at, solids, side));
        };
        if self.goal.as_ref().is_none_or(|g| !g.like(&goal)) {
            let other = (self.goal.as_ref()).is_none_or(|g| {
                g.at.distance(goal.at) > 3. || g.height.is_some() != goal.height.is_some()
            });
            let end = goal.end(&land, here);
            if other {
                self.forget(guide);
            }
            (self.goal, self.end, self.left) = (Some(goal.clone()), end, 0);
        }
        let land = guide.ways.land(guide.actors);
        let Some(end) = self.end else {
            return Leg::NoWay;
        };
        let spot = map.at(end);
        let to = if spot.distance(goal.at) < NEXT {
            goal.at
        } else {
            spot
        };
        let straight = me.at.distance(to) < SIGHT && land.sees(here, end);
        let off = me.at.distance(goal.at);
        let beside = spot.distance(goal.at) > goal.near && me.at.distance(spot) < 0.15;
        let near = off <= goal.near.max(0.15);
        // Not yet on the stair that leads there.
        let flat = (me.height - map.nodes[end as usize].height).abs() < 0.3;
        let done = if goal.among.is_some() {
            (near || beside) && goal.grabs(me.at, me.height)
        } else {
            let open = || {
                let n = &map.nodes[end as usize];
                goal.open(me.at, me.height) || !goal.open(spot, n.height)
            };
            (near || beside && off < goal.near + SLACK - 0.02) && flat && straight && open()
        };
        if done {
            return Leg::There;
        }
        match news {
            Some(None) if self.way.is_empty() && !straight => return Leg::NoWay,
            Some(None) => self.round = false,
            _ => {}
        }
        if self.round && self.at > 12 {
            self.round = false;
        }
        let mut wish = None;
        let mut aim = to;
        let mut left = me.at.distance(to);
        // What is in sight may still be out of reach behind a table. Then the way is right.
        let fooled = self.left > FOOLED;
        if straight && !fooled && !(self.round && !self.way.is_empty()) {
            self.left += u32::from(!self.way.is_empty());
            self.way.clear();
        } else {
            if !self.way.is_empty() {
                if self.careful == 0 {
                    let next = self.follow(&land, here, me.at);
                    aim = map.at(self.way[next.unwrap_or(self.at)]);
                    self.lost = if next.is_some() { 0 } else { self.lost + 1 };
                    if self.idle > CAREFUL {
                        self.careful = PLACES;
                    }
                }
                if self.careful > 0 {
                    aim = map.at(self.way[self.at]);
                    if me.at.distance(aim) < 0.12 {
                        self.at = (self.at + 1).min(self.way.len() - 1);
                        self.careful -= 1;
                        aim = map.at(self.way[self.at]);
                    }
                }
                left = (self.way.len() - self.at) as f32 * PITCH;
            }
            let last = self.way.last().map(|i| map.at(*i));
            let right = last.is_some_and(|p| p.distance(spot) < 1. && self.lost < LOST);
            // Nobody swims to a goal in deep water unless it is straight ahead.
            let dry = map.nodes[end as usize].area > 0;
            if !right && !self.asked && self.rest == 0 && dry {
                wish = Some(vec![]);
            }
        }
        if left < self.best - 0.3 || self.best == 0. {
            (self.best, self.idle) = (left, 0);
        } else if !busy {
            self.idle += 1;
        }
        if self.idle > STUCK && !self.asked {
            let ahead = (aim - me.at).normalize_or_zero();
            let mut avoid = vec![(me.at + ahead * 0.6, 0.5, JAM)];
            let near = |s: &&Solid| s.at.distance(me.at) < 3.;
            let price = |s: &Solid| if s.who.is_some() { CROWD } else { JAM };
            let all = solids.iter().filter(near);
            avoid.extend(all.map(|s| (s.at, s.radius + 0.4, price(s))));
            wish = Some(avoid);
            self.blocked = self.blocker(&land, me.at, aim, solids);
            (self.round, self.idle, self.best) = (true, 0, 0.);
        }
        let ahead = aim - me.at;
        let free = past(me.at, ahead.normalize_or_zero(), ahead.length(), solids);
        let dir = if self.careful > 0 && free {
            ahead.normalize_or_zero()
        } else {
            step(&land, Some(here), me.at, aim, solids, side)
        };
        if let Some(avoid) = wish {
            self.ask(guide, here, Want::Place(end), avoid);
        }
        Leg::Go(dir)
    }
    /// The next step away from somebody, out of the door if there is one.
    pub fn away(
        &mut self,
        guide: &mut Guide,
        view: &View,
        (foe, to): (Vec2, Vec2),
        solids: &[Solid],
        side: &mut f32,
    ) -> Vec2 {
        let me = &view.me;
        if !self.flees {
            self.forget(guide);
            self.flees = true;
        }
        self.news(guide);
        let land = guide.ways.land(guide.actors);
        let Some(here) = land.map.here(me.at, me.height) else {
            return step(&land, None, me.at, to, solids, side);
        };
        let water = land.map.nodes[here as usize].water;
        let reach = (to - me.at).clamp_length_max(AHEAD);
        if land.line(here, me.at + reach, water, false).is_some() {
            self.way.clear();
            return step(&land, Some(here), me.at, to, solids, side);
        }
        let mut aim = to;
        if !self.way.is_empty() {
            let next = self.follow(&land, here, me.at);
            aim = land.map.at(self.way[next.unwrap_or(self.at)]);
            if next.is_none() || self.at + 2 >= self.way.len() {
                self.way.clear();
            }
        }
        let dir = step(&land, Some(here), me.at, aim, solids, side);
        if self.rest == 0 && !self.asked {
            self.ask(guide, here, Want::Away(foe), vec![(foe, 2., JAM)]);
        }
        dir
    }
    /// Who stands on the next three metres of the way.
    fn blocker(&self, land: &Land, me: Vec2, aim: Vec2, solids: &[Solid]) -> Option<usize> {
        const STEPS: usize = 12;
        let ahead: Vec<_> = if self.way.is_empty() {
            let step = (aim - me).clamp_length_max(PITCH * STEPS as f32) / STEPS as f32;
            (0..=STEPS).map(|k| me + step * k as f32).collect()
        } else {
            let next = self.way[self.at..].iter().take(STEPS);
            next.map(|i| land.map.at(*i)).collect()
        };
        let on = |s: &&Solid| ahead.iter().any(|p| p.distance(s.at) < s.radius + BODY);
        let all = solids.iter().filter(|s| s.who.is_some()).filter(on);
        all.min_by(|a, b| a.at.distance(me).total_cmp(&b.at.distance(me)))?
            .who
    }
    fn ask(&mut self, guide: &mut Guide, from: u32, want: Want, avoid: Vec<(Vec2, f32, u32)>) {
        guide.ways.ask(Ask {
            who: guide.who,
            from,
            want,
            avoid,
            crowd: vec![],
            swims: false,
            most: u32::MAX,
        });
        (self.asked, self.rest) = (true, REST);
    }
    fn news(&mut self, guide: &mut Guide) -> Option<Option<()>> {
        self.rest = self.rest.saturating_sub(1);
        if !self.asked {
            return None;
        }
        let news = guide.ways.answer(guide.who)?;
        self.asked = false;
        Some(news.map(|way| {
            (self.way, self.at, self.lost) = (way, 0, 0);
            (self.best, self.idle, self.careful) = (0., 0, 0);
        }))
    }
    /// Goes on along the way and gives the furthest place on it that is straight ahead.
    fn follow(&mut self, land: &Land, here: u32, me: Vec2) -> Option<usize> {
        let (map, last) = (land.map, self.way.len() - 1);
        let height = map.nodes[here as usize].height;
        let off = |i: &usize| {
            let n = self.way[*i];
            map.at(n).distance(me) + 2. * (map.nodes[n as usize].height - height).abs()
        };
        let near = self.at.saturating_sub(4)..=(self.at + 14).min(last);
        self.at = near.min_by(|a, b| off(a).total_cmp(&off(b)))?;
        let ahead = [24, 16, 10, 6, 4, 2, 1, 0].map(|k| (self.at + k).min(last));
        ahead.into_iter().find(|k| land.sees(here, self.way[*k]))
    }
}

struct Feet {
    at: Vec2,
    height: f32,
}

#[derive(Default)]
pub(crate) struct Trail {
    trip: Trip,
    side: f32,
}
impl Trail {
    pub fn lead(
        &mut self,
        ways: &mut Ways,
        actors: &[Actor],
        who: usize,
        to: usize,
        near: Vec<usize>,
    ) -> Vec2 {
        let (p, owner) = (&actors[who], &actors[to]);
        let solids: Vec<_> = near
            .into_iter()
            .filter_map(|j| {
                let a = &actors[j];
                (j != who && j != to && a.hp > 0. && level(a.lift, p.lift)).then_some(Solid {
                    at: a.at,
                    radius: a.radius() + (p.radius() - BODY).max(0.),
                    who: a.kind.living().then_some(j),
                })
            })
            .collect();
        let feet = Feet {
            at: p.at,
            height: p.lift,
        };
        let goal = Goal {
            at: owner.at,
            height: Some(owner.lift),
            near: 1.35,
            among: None,
        };
        let mut guide = Guide { ways, actors, who };
        match self
            .trip
            .walk(&mut guide, feet, goal, &solids, &mut self.side, false)
        {
            Leg::Go(dir) => dir,
            _ => Vec2::ZERO,
        }
    }
}
