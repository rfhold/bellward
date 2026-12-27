//! Looks for ways over the map, a little in each tick, for one character after the other.
use super::map::{MAP, Map, WAYS, Water};
use crate::sim::{Actor, solid::level};
use glam::Vec2;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

/// Places looked at in one tick, for all characters together.
const SHARE: usize = 2000;
/// A search that has seen as many gives up, and one that also swims after twice as many.
const MOST: usize = 250_000;
/// So many are looked at from the goal, to see whether trees shut it in.
const PROBE: usize = 300;
/// So many are looked at by somebody who flees, about 14 m around.
const FLIGHT: usize = 6000;
/// Somebody beside a trunk is closer than that. Two steps lead away from it.
const LEAVE: u32 = 14;
/// Price of a step where somebody was stuck.
pub(super) const JAM: u32 = 60;
/// Price of a step where somebody stands in the way. Another door is worth about 40 m.
pub(super) const CROWD: u32 = 200;
/// The same for `Ask::crowd`: whoever stands cannot be pushed, so the way round them may be long.
const FULL: u8 = 250;
/// And of a step beside them, so many metres further away than a touch.
const TIGHT: (u8, f32) = (8, 0.15);

/// What a character looks for.
#[derive(Clone, Debug)]
pub(super) enum Want {
    Place(u32),
    /// The best place to be far from here.
    Away(Vec2),
}
/// Somebody who stands around.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stand {
    pub at: Vec2,
    pub lift: f32,
    /// Others get so close to them.
    pub touch: f32,
}
#[derive(Clone, Debug)]
pub(super) struct Ask {
    pub who: usize,
    pub from: u32,
    pub want: Want,
    /// Better not through these places: how far around, and the price of a step there.
    pub avoid: Vec<(Vec2, f32, u32)>,
    /// Nor through these people.
    pub crowd: Vec<Stand>,
    /// Through deep water too, and not only out of it.
    pub swims: bool,
    /// A way that costs more is none.
    pub most: u32,
}
/// Which trees and rocks are close to a place, counted from the first of them.
#[derive(Default)]
struct Wild {
    spots: Vec<[u16; 2]>,
    first: usize,
    count: usize,
}
const NONE: u16 = u16::MAX;

/// The land as it is now, trees and all.
#[derive(Clone, Copy)]
pub(super) struct Land<'a> {
    pub map: &'static Map,
    wild: &'a Wild,
    actors: &'a [Actor],
    /// Whether one may go into deep water.
    pub swims: bool,
}
impl Land<'_> {
    /// Does a tree or a rock stand here?
    pub fn blocked(&self, node: u32) -> bool {
        let n = &self.map.nodes[node as usize];
        let spot = self.wild.spots[n.cell as usize];
        spot[0] != NONE
            && spot.iter().any(|&i| {
                let tree = self.actors.get(self.wild.first + usize::from(i));
                i != NONE && tree.is_some_and(|a| a.hp > 0. && level(n.height, a.lift))
            })
    }
    /// Goes straight from a node to a place. Gives the end, or None if something is in the way or
    /// if the water is deeper than that.
    pub fn line(&self, from: u32, to: Vec2, worst: Water, trees: bool) -> Option<u32> {
        let wide = self.map.wide;
        let grid = |cell: usize| ((cell % wide) as i32, (cell / wide) as i32);
        let start = grid(self.map.nodes[from as usize].cell as usize);
        let end = grid(self.map.cell(to));
        let (dx, dz) = (end.0 - start.0, end.1 - start.1);
        let n = dx.abs().max(dz.abs());
        let part = |d: i32, i: i32| (2 * d * i + n * d.signum()) / (2 * n);
        let (mut node, mut last) = (from, (0, 0));
        for i in 1..=n {
            let next = (part(dx, i), part(dz, i));
            let step = (next.0 - last.0, next.1 - last.1);
            let way = WAYS.iter().position(|w| *w == step)?;
            let plain = self.map.nodes[node as usize].plain & 1 << way != 0;
            if n > 1 && !plain {
                return None;
            }
            node = self.map.go(node, way, self.swims)?;
            let wet = self.map.nodes[node as usize].water > worst;
            if wet || trees && i > 2 && self.blocked(node) {
                return None;
            }
            last = next;
        }
        Some(node)
    }
    /// Whether one can go straight from one node to another.
    pub fn sees(&self, from: u32, to: u32) -> bool {
        let water = |i: u32| self.map.nodes[i as usize].water;
        let worst = water(from).max(water(to));
        let cell = self.map.nodes[to as usize].cell;
        self.line(from, self.map.middle(cell as usize), worst, true) == Some(to)
    }
    /// The area that somebody can walk through from here.
    pub fn area(&self, from: u32) -> u16 {
        let shore = self.map.ashore(from);
        self.map.nodes[shore[shore.len() - 1] as usize].area
    }
}

struct Run {
    ask: Ask,
    /// Approximate prices from each connecting stair to a goal on the other floor.
    stairs: Vec<(Vec2, u32)>,
    /// Favour progress on long crossings where many detours cost nearly the same.
    long: bool,
    /// The way out of the water.
    swim: Vec<u32>,
    seen: usize,
    /// Where it is best to flee to.
    best: (f32, u32),
}
/// All that the characters of one world need to find their ways.
pub(crate) struct Ways {
    map: &'static Map,
    wild: Wild,
    asks: VecDeque<Ask>,
    now: Option<Run>,
    found: Vec<(usize, Option<Vec<u32>>)>,
    /// Price so far, the search it is from, one more once it is final, and the last step.
    price: Vec<u32>,
    mark: Vec<u32>,
    last: Vec<u8>,
    /// What a step costs more because of the crowd. Empty without one.
    dear: Vec<u8>,
    open: BinaryHeap<Reverse<(u32, u32, u32)>>,
    round: u32,
}
impl Stand {
    /// Whether there is no room for others on this place.
    pub fn fills(&self, at: Vec2, height: f32) -> bool {
        level(height, self.lift) && at.distance(self.at) < self.touch + 0.02
    }
}
impl Ways {
    pub fn new() -> Self {
        let map = &*MAP;
        let count = map.nodes.len();
        Self {
            map,
            wild: Wild::default(),
            asks: VecDeque::new(),
            now: None,
            found: vec![],
            // Written once, so that no search waits for the memory.
            price: vec![1; count],
            mark: vec![1; count],
            last: vec![1; count],
            dear: vec![],
            open: BinaryHeap::with_capacity(8192),
            round: 2,
        }
    }
    /// Notes where trees and rocks are, when there are other ones than before.
    pub fn renew(&mut self, actors: &[Actor]) {
        let first = actors.iter().take_while(|a| !a.kind.rooted()).count();
        let count = actors.len() - first;
        // More people move the trees on in the list, but not in the world.
        self.wild.first = first;
        if self.wild.count == count && !self.wild.spots.is_empty() {
            return;
        }
        let map = self.map;
        let mut spots = vec![[NONE; 2]; map.wide * map.deep];
        for (id, a) in actors[first..].iter().enumerate() {
            for cell in map.under(a) {
                if let Some(free) = spots[cell].iter_mut().find(|s| **s == NONE) {
                    *free = id as u16;
                }
            }
        }
        self.wild = Wild {
            spots,
            first,
            count,
        };
    }
    pub(super) fn land<'a>(&'a self, actors: &'a [Actor]) -> Land<'a> {
        Land {
            map: self.map,
            wild: &self.wild,
            actors,
            swims: false,
        }
    }
    pub(super) fn ask(&mut self, ask: Ask) {
        self.forget(ask.who);
        self.asks.push_back(ask);
    }
    pub fn forget(&mut self, who: usize) {
        self.asks.retain(|a| a.who != who);
        self.now.take_if(|r| r.ask.who == who);
        self.found.retain(|f| f.0 != who);
    }
    /// The answer, once it is there. `Some(None)`: there is no way.
    pub fn answer(&mut self, who: usize) -> Option<Option<Vec<u32>>> {
        let i = self.found.iter().position(|f| f.0 == who)?;
        Some(self.found.swap_remove(i).1)
    }
    /// The work of one tick. It counts places and not time, so each run finds the same.
    pub fn work(&mut self, actors: &[Actor]) {
        self.spend(actors, SHARE);
    }
    /// Looks at so many places.
    pub(super) fn spend(&mut self, actors: &[Actor], mut left: usize) {
        while left > 0 {
            if self.now.is_none() {
                let Some(ask) = self.asks.pop_front() else {
                    return;
                };
                left = left.saturating_sub(self.begin(ask, actors));
                continue;
            }
            left -= 1;
            if let Some(way) = self.look(actors) {
                let run = self.now.take().unwrap();
                self.found.push((run.ask.who, way));
            }
        }
    }
    fn begin(&mut self, ask: Ask, actors: &[Actor]) -> usize {
        let swim = if ask.swims {
            vec![ask.from]
        } else {
            self.map.ashore(ask.from)
        };
        let start = swim[swim.len() - 1];
        let mut seen = 1;
        if let Want::Place(goal) = ask.want {
            let area = |i: u32| self.map.nodes[i as usize].area;
            let open = (ask.swims || area(start) == area(goal)) && {
                let all;
                (all, seen) = self.probe(goal, start, ask.swims, actors);
                all
            };
            if !open {
                self.found.push((ask.who, None));
                return seen;
            }
        }
        self.press(&ask.crowd);
        self.round += 2;
        self.open.clear();
        self.mark[start as usize] = self.round;
        self.price[start as usize] = 0;
        self.open.push(Reverse((0, u32::MAX, start)));
        let long = matches!(ask.want, Want::Place(goal) if self.map.at(start).distance(self.map.at(goal)) > 100.);
        let mut stairs = vec![];
        if let Want::Place(goal) = ask.want {
            use crate::terrain::cave;
            let to = self.map.nodes[goal as usize];
            let below = to.height < 0.;
            if below != (self.map.nodes[start as usize].height < 0.) {
                for door in cave::mouths() {
                    let Some(base) = self.map.here(cave::foot(door) - Vec2::Y, cave::FLOOR) else {
                        continue;
                    };
                    if below && to.floor != 0 && to.floor != self.map.nodes[base as usize].floor {
                        continue;
                    }
                    let far = self.map.least_wet(base, goal);
                    let cost = if below {
                        far.max(self.map.least(base, goal))
                    } else {
                        far
                    };
                    stairs.push((self.map.at(base), cost));
                }
            }
        }
        self.now = Some(Run {
            ask,
            stairs,
            long,
            swim,
            seen: 0,
            best: (f32::MIN, start),
        });
        seen
    }
    /// Makes it dear to go through people. Where there is no other way, one still leads there.
    fn press(&mut self, crowd: &[Stand]) {
        self.dear.clear();
        if !crowd.is_empty() {
            self.dear.resize(self.map.nodes.len(), 0);
        }
        let (price, room) = TIGHT;
        for s in crowd {
            for i in self.map.around(s.at, s.touch + room) {
                let (at, height) = (self.map.at(i), self.map.nodes[i as usize].height);
                let price = match () {
                    _ if s.fills(at, height) => FULL,
                    _ if level(height, s.lift) && at.distance(s.at) < s.touch + room => price,
                    _ => 0,
                };
                let dear = &mut self.dear[i as usize];
                *dear = price.max(*dear);
            }
        }
    }
    /// Whether one gets away from the goal, or to the start. Also how many places it took.
    fn probe(&mut self, goal: u32, start: u32, swims: bool, actors: &[Actor]) -> (bool, usize) {
        self.round += 2;
        let mut all = vec![goal];
        self.mark[goal as usize] = self.round;
        let map = self.map;
        let mut i = 0;
        while i < all.len() && all.len() < PROBE {
            let at = all[i];
            for j in (0..8).filter_map(|way| map.go(at, way, swims)) {
                if j == start {
                    return (true, i);
                }
                if self.mark[j as usize] != self.round && !self.land(actors).blocked(j) {
                    self.mark[j as usize] = self.round;
                    all.push(j);
                }
            }
            i += 1;
        }
        // Next to a trunk one may stand closer than a way goes.
        let near = self.map.at(goal).distance(self.map.at(start)) < 1.;
        (all.len() >= PROBE || near, i)
    }
    /// Looks at one place. Gives the answer at the end.
    fn look(&mut self, actors: &[Actor]) -> Option<Option<Vec<u32>>> {
        let run = self.now.as_mut()?;
        let Some(Reverse((_, rest, node))) = self.open.pop() else {
            return Some(match run.ask.want {
                Want::Place(_) => None,
                Want::Away(_) => Some(self.trace(self.now.as_ref()?.best.1)),
            });
        };
        let price = self.price[node as usize];
        if u32::MAX - rest != price || self.mark[node as usize] == self.round + 1 {
            return None;
        }
        self.mark[node as usize] = self.round + 1;
        run.seen += 1;
        let goal = match run.ask.want {
            Want::Place(goal) if goal == node => return Some(Some(self.trace(node))),
            Want::Place(_) if run.seen > MOST * (1 + usize::from(run.ask.swims)) => {
                return Some(None);
            }
            Want::Place(goal) => Some(goal),
            Want::Away(foe) => {
                let worth = self.map.at(node).distance(foe) - price as f32 * 0.05 * 0.35;
                if worth > run.best.0 {
                    run.best = (worth, node);
                }
                if run.seen > FLIGHT {
                    let best = run.best.1;
                    return Some(Some(self.trace(best)));
                }
                None
            }
        };
        let land = Land {
            map: self.map,
            wild: &self.wild,
            actors,
            swims: run.ask.swims,
        };
        for way in 0..8 {
            let Some(next) = self.map.go(node, way, land.swims) else {
                continue;
            };
            let i = next as usize;
            let crowd = self.dear.get(i).map_or(0, |d| u32::from(*d));
            let mut more = price + self.map.price(node, next, way) + crowd;
            if self.mark[i] == self.round + 1
                || self.mark[i] == self.round && self.price[i] <= more
                || price > LEAVE && land.blocked(next)
            {
                continue;
            }
            if !run.ask.avoid.is_empty() {
                let p = self.map.at(next);
                let jam = run.ask.avoid.iter().filter(|a| a.0.distance(p) < a.1);
                more += jam.map(|a| a.2).max().unwrap_or(0);
                if self.mark[i] == self.round && self.price[i] <= more {
                    continue;
                }
            }
            let left = goal.map_or(0, |goal| match land.swims {
                true => self.map.least_wet(next, goal),
                false => self.map.least(next, goal),
            });
            if more.saturating_add(left) > run.ask.most {
                continue;
            }
            // Weight only the queue order, keeping the price limit in the original units.
            let left = if !run.stairs.is_empty()
                && goal.is_some_and(|g| {
                    (self.map.nodes[i].height < 0.) != (self.map.nodes[g as usize].height < 0.)
                }) {
                let at = self.map.at(next);
                let via = run
                    .stairs
                    .iter()
                    .map(|(p, cost)| self.map.direct(at, *p) + cost)
                    .min()
                    .unwrap();
                left.max(via)
            } else {
                left
            };
            let left = match (run.long, land.swims) {
                (true, true) => left + left / 2,
                (true, false) => left + left / 4,
                _ => left,
            };
            (self.mark[i], self.price[i], self.last[i]) = (self.round, more, way as u8);
            self.open
                .push(Reverse((more + left, u32::MAX - more, next)));
        }
        None
    }
    fn trace(&self, mut node: u32) -> Vec<u32> {
        let Run { swim, ask, .. } = self.now.as_ref().unwrap();
        let start = swim[swim.len() - 1];
        let mut all = vec![];
        while node != start {
            all.push(node);
            let back = (usize::from(self.last[node as usize]) + 4) % 8;
            let last = self.map.go(node, back, ask.swims);
            node = last.expect("each step has a way back");
        }
        all.extend(swim.iter().rev());
        all.reverse();
        all
    }
}
