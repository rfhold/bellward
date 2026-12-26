//! Walks the player to the cursor. The window asks in each tick and gets a direction, as from the
//! direction keys, so the rules know nothing of it. The player has a finder of their own: the
//! characters of the world never wait for it, and find the same ways with it and without.
use super::{
    AHEAD, GAP,
    cursor::{Spot, under},
    map::{MAP, Map},
    past,
    search::{Ask, JAM, Land, Stand, Want, Ways},
    turned,
};
use crate::{
    bots::view::{BODY, Solid},
    draw::Frame,
    sim::{Actor, Body, Ghost, Snapshot, WORLD, ghost::TETHER, land::depth, level},
    terrain::{TERRAIN, to_rim},
};
use glam::Vec2;
use std::{
    collections::{HashMap, VecDeque},
    thread::JoinHandle,
};

/// Ticks from which on a press is no tap any more: a quarter of a second.
const TAP: u32 = 15;
/// Places that the finder looks at in one tick. The way to a place in the picture is there in the
/// time of a tap, and one across the world within a second.
const SHARE: usize = 15_000;
/// Beside a thing one stands within so many metres of it.
const BESIDE: f32 = 1.5;
/// How far along its way a walker looks for a place straight ahead.
const LOOK: [usize; 13] = [24, 20, 16, 13, 10, 8, 6, 5, 4, 3, 2, 1, 0];
/// Ticks without getting nearer until one goes on from place to place, and for how many places.
const CAREFUL: u32 = 24;
const PLACES: usize = 14;
/// So close to a place of the way, the next one counts.
const REACHED: f32 = 0.12;
/// Ticks without getting nearer until another way is looked for.
const STUCK: u32 = 60;
/// Whoever is around the same place for so many ticks, and so many metres, gives up.
const LONG: (u32, f32) = (300, 2.);
/// Ticks off the way until it is looked for again.
const LOST: u32 = 15;
/// Ticks on top of something until one tries to get down on another side.
const SIDE: u32 = 30;
/// Times that somebody leaves the way because the goal is in sight and loses it again.
const FOOLED: u32 = 2;
/// Ticks without a clear step until the finder is asked who stands there now. Whoever then still
/// has somebody in the only way stands before them for so long.
const SHUT: u32 = 8;
const PATIENCE: u32 = 60;
/// So many ticks and metres before a goal where somebody stands, one has arrived.
const CROWDED: (u32, f32) = (20, 1.1);
/// Whoever gives up so close to the goal has arrived too.
const ALMOST: f32 = 1.;
/// After a held key a way takes at most so many times the straight line, and a metre. Once on it,
/// it may be a little longer, or one would turn round and round.
const ROUND: f32 = 3.;
const KEPT: f32 = 4.;
/// About what a metre of a way costs beside walls.
const METRE: f32 = 26.;
/// Ticks between two searches after a held key, and after one that found nothing.
const REST: [u32; 2] = [10, 15];
/// The end of a way that is so far from the cursor needs a new one.
const MOVED: f32 = 0.3;
/// After a held key one stands from so close to the cursor, and goes on from further than that.
const NEAR: [f32; 2] = [0.3, 0.5];
/// Ticks that the sign for no way shows.
const SIGN: u32 = 42;
/// Pace of a person who walks and who sprints, how fast they stop, and the part of it for animals.
const PACES: [f32; 2] = [4.3, 7.15];
const BRAKE: f32 = 74.;
const HEAVY: f32 = 0.32;
/// A ghost keeps so far from a cliff.
const SHY: f32 = 0.31;

/// The map and the searches of the player.
struct Own {
    ways: Ways,
    /// So many questions the finder has had. It has one at a time, so only the last is answered.
    questions: u32,
    /// Places with the same number are reached from each other on foot or swimming.
    coasts: Vec<u16>,
    /// The coast with nearly all places.
    main: u16,
    /// Where one lands who steps over the edge of another one, such as the top of a hay cart, or
    /// climbs onto a bridge from the water under its side.
    edges: HashMap<u32, Vec<u32>>,
    /// Coasts from which one gets down to others.
    falls: Vec<(u16, u16)>,
}
impl Own {
    fn new(actors: &[Actor]) -> Self {
        let mut ways = Ways::new();
        ways.renew(actors);
        let mut own = Self {
            ways,
            questions: 0,
            coasts: coasts(&MAP),
            main: 0,
            edges: HashMap::new(),
            falls: vec![],
        };
        let mut sizes = vec![0; 1 << 16];
        own.coasts.iter().for_each(|c| sizes[usize::from(*c)] += 1);
        own.main = (0..sizes.len()).max_by_key(|c| sizes[*c]).unwrap_or(0) as u16;
        let count = MAP.nodes.len() as u32;
        let high: Vec<u32> = (0..count).filter(|i| own.coast(*i) != own.main).collect();
        for i in high {
            let falls = (0..8).flat_map(|way| [MAP.fall(i, way), MAP.step(i, way)]);
            let falls = falls.flatten().filter(|j| own.coast(*j) != own.coast(i));
            let falls: Vec<u32> = falls.collect();
            if !falls.is_empty() {
                let high = own.coast(i);
                let low: Vec<u16> = falls.iter().map(|j| own.coast(*j)).collect();
                own.falls.extend(low.into_iter().map(|low| (high, low)));
                own.edges.insert(i, falls);
            }
        }
        own.falls.sort_unstable();
        own.falls.dedup();
        own
    }
    fn land<'a>(&'a self, state: &'a Snapshot, swims: bool) -> Land<'a> {
        let mut land = self.ways.land(&state.actors);
        land.swims = swims;
        land
    }
    /// Whether there is a surface of this height here on one of these coasts.
    fn feet(&self, coasts: &[u16], p: Vec2, height: f32) -> bool {
        let node = MAP.here(p, height);
        let node = node.filter(|i| (MAP.nodes[*i as usize].height - height).abs() < 0.3);
        // The closest place can be on the other side of a wall.
        node.is_some_and(|i| {
            let mine = coasts.is_empty() || coasts.contains(&self.coast(i));
            mine && WORLD.clear(p, MAP.at(i), height)
        })
    }
    /// The coasts to which one gets from here: my own, and from the top of a table the one below.
    fn reach(&self, here: u32) -> Vec<u16> {
        let mut all = vec![self.coast(here)];
        let mut i = 0;
        while i < all.len() {
            let below = self.falls.iter().filter(|(high, _)| *high == all[i]);
            let more: Vec<u16> = (below.map(|f| f.1)).filter(|c| !all.contains(c)).collect();
            all.extend(more);
            i += 1;
        }
        all
    }
    fn coast(&self, node: u32) -> u16 {
        self.coasts[node as usize]
    }
    /// The places from the top of a table or a wall down to another coast.
    fn down(&self, here: u32, to: u16) -> Vec<u32> {
        let mut last = HashMap::from([(here, here)]);
        let mut open = VecDeque::from([here]);
        while let Some(i) = open.pop_front() {
            if self.coast(i) == to {
                let mut way = vec![i];
                while way[way.len() - 1] != here {
                    way.push(last[&way[way.len() - 1]]);
                }
                way.reverse();
                return way;
            }
            if self.coast(i) == self.main {
                continue;
            }
            let steps = (0..8).filter_map(|way| MAP.step(i, way));
            for j in steps.chain(self.edges.get(&i).into_iter().flatten().copied()) {
                last.entry(j).or_insert_with(|| {
                    open.push_back(j);
                    i
                });
            }
        }
        vec![]
    }
}
/// Numbers the places. Those that hang together for the finder get the same number.
fn coasts(map: &Map) -> Vec<u16> {
    let (mut all, mut open, mut last) = (vec![0; map.nodes.len()], vec![], 0);
    for i in 0..map.nodes.len() as u32 {
        if all[i as usize] > 0 {
            continue;
        }
        last += 1;
        all[i as usize] = last;
        open.push(i);
        while let Some(j) = open.pop() {
            for k in (0..8).filter_map(|way| map.go(j, way, true)) {
                if all[k as usize] == 0 {
                    all[k as usize] = last;
                    open.push(k);
                }
            }
        }
    }
    all
}

/// Where a walk ends.
#[derive(Clone, Copy, Debug)]
struct End {
    node: u32,
    at: Vec2,
    height: f32,
}
/// What the player points at, or the closest free place beside it. None: nobody gets there.
fn end(own: &Own, state: &Snapshot, spot: &Spot, here: u32) -> Option<End> {
    let (land, me, coasts) = (
        own.land(state, true),
        state.self_of(state.you()),
        own.reach(here),
    );
    let map = land.map;
    let taken = |p: Vec2, height: f32| {
        let mut others = others(state);
        others.any(|a| {
            let near = a.at.distance(p) < 3. && a.hp > 0. && a.kind != Body::Gone;
            let touch = a.radius() + me.radius() + 0.02;
            near && level(a.lift, height) && a.closest(p).distance(p) < touch
        })
    };
    // The top of a table is no place to go to, but one beside it is.
    if spot.thing.is_none()
        && let Some(node) = map.here(spot.at, spot.height)
        && coasts.contains(&own.coast(node))
        && !land.blocked(node)
        && WORLD.room(spot.at, spot.height)
        && !taken(spot.at, spot.height)
    {
        return Some(End {
            node,
            at: spot.at,
            height: spot.height,
        });
    }
    let far = BESIDE + spot.thing.unwrap_or(0.);
    let fine = |i: &u32| {
        (map.nodes[*i as usize].height - spot.height).abs() < 1.2
            && map.at(*i).distance(spot.from) < far
            && coasts.contains(&own.coast(*i))
            && !land.blocked(*i)
    };
    let mut all: Vec<_> = (map.around(spot.from, far).filter(fine))
        .map(|i| {
            // Of places as good as each other the one on my side.
            let at = map.at(i);
            (at.distance(spot.from) + 0.15 * at.distance(me.at), i)
        })
        .collect();
    all.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    all.into_iter().find_map(|(_, node)| {
        let (at, height) = (map.at(node), map.nodes[node as usize].height);
        let open = !taken(at, height) && WORLD.clear(spot.from, at, height.max(spot.height));
        (open && !pocket(&land, node)).then_some(End { node, at, height })
    })
}
/// Whether trees and rocks close a place in after a few steps.
fn pocket(land: &Land, node: u32) -> bool {
    let (map, mut seen) = (land.map, vec![node]);
    let mut i = 0;
    while i < seen.len() {
        if map.at(seen[i]).distance(map.at(node)) > 2. {
            return false;
        }
        let next = (0..8).filter_map(|way| map.go(seen[i], way, true));
        let next: Vec<u32> = next
            .filter(|j| !land.blocked(*j) && !seen.contains(j))
            .collect();
        seen.extend(next);
        i += 1;
    }
    true
}
/// The place on which somebody stands, or else the closest one to step or drop to.
fn here(me: &Actor) -> Option<u32> {
    let map = &*MAP;
    map.here(me.at, me.lift).or_else(|| {
        let off = |i: &u32| map.at(*i).distance(me.at);
        let height = |i: &u32| me.lift - map.nodes[*i as usize].height;
        let mut near: Vec<u32> = (map.around(me.at, 2.))
            .filter(|i| (-0.5..1.5).contains(&height(i)))
            .collect();
        near.sort_unstable_by(|a, b| off(a).total_cmp(&off(b)));
        near.into_iter()
            .find(|i| WORLD.clear(me.at, map.at(*i), me.lift))
    })
}
/// Whether the first steps to a place have ground under them. The top of a wall is narrow, and one
/// can be beside the line that the map knows to be free.
fn firm(me: &Actor, to: Vec2) -> bool {
    let ahead = (to - me.at).clamp_length_max(1.);
    let mut lift = me.lift;
    (1..=4).all(|k| {
        let ground = WORLD.stand(me.at + ahead * (k as f32 / 4.), lift);
        let firm = lift - ground < 0.4;
        lift = ground;
        firm
    })
}
/// Whether somebody who can walk away stands so close to a place that there is no room for me.
fn others(state: &Snapshot) -> impl Iterator<Item = &Actor> {
    let id = state.you();
    state
        .actors
        .iter()
        .enumerate()
        .filter_map(move |(i, a)| (i != id).then_some(a))
}
fn crowds(a: &Actor, me: &Actor, p: Vec2) -> bool {
    a.kind.living() && a.closest(p).distance(p) < a.radius() + me.radius() + GAP
}
/// Those who stand around, for the finder. Whoever walks is somewhere else soon, unless they are
/// so `near` to me.
fn crowd(state: &Snapshot, near: f32) -> Vec<Stand> {
    let me = state.self_of(state.you());
    let still = |a: &&Actor| {
        let slow = (a.locomotion + a.velocity).length() < 0.5;
        a.kind.living() && a.hp > 0. && (slow || a.at.distance(me.at) < near)
    };
    let all = others(state).filter(still);
    all.flat_map(|a| {
        // An animal is long.
        let ends = a.kind.beast().map_or([0.; 2], |b| b.model().reach);
        let long = usize::from(ends != [0.; 2]) * 2;
        ([0., ends[0], ends[1]].into_iter().take(1 + long)).map(|end| Stand {
            at: a.at + a.dir * end,
            lift: a.lift,
            touch: a.radius() + me.radius(),
        })
    })
    .collect()
}
/// Trees, rocks, people and animals to go round. For a wider body than that of a person they are
/// wider too.
fn solids(state: &Snapshot) -> Vec<Solid> {
    let me = state.self_of(state.you());
    let near = |a: &&Actor| {
        let living = a.hp > 0. && a.kind != Body::Gone;
        a.at.distance(me.at) < 4. && living && level(a.lift, me.lift)
    };
    (others(state).filter(near))
        .map(|a| Solid {
            at: a.closest(me.at),
            radius: a.radius() + me.radius() - BODY,
            who: None,
        })
        .collect()
}
/// Whether nobody stands on a line. One may be as close to somebody as one is at its ends.
fn clears(from: Vec2, to: Vec2, solids: &[Solid]) -> bool {
    let way = to - from;
    solids.iter().all(|s| {
        let along = (s.at - from).dot(way) / way.length_squared().max(1e-6);
        let near = s.at.distance(from + way * along.clamp(0., 1.));
        let ends = s.at.distance(from).min(s.at.distance(to));
        let touch = s.radius + BODY;
        along <= 0. || near > touch && near > (touch + GAP).min(ends) - 0.03
    })
}
/// From how close somebody has arrived. An animal has to turn first.
fn close(me: &Actor) -> f32 {
    if me.kind.beast().is_some() { 0.3 } else { 0.1 }
}
/// The part of the full pace from which one still stops in time. `way` leads to the next place.
fn ease(me: &Actor, way: Vec2, left: f32, sprint: bool) -> f32 {
    let stop = |grip: f32| (2. * BRAKE * grip * 0.6 * left).sqrt();
    let sprint = usize::from(sprint);
    let part = match me.kind {
        Body::Beast(b) => {
            // It goes where it faces. Faster than this it would run in circles round the place.
            let across = me.dir.perp_dot(way.normalize_or(me.dir)).abs();
            let bend = b.row().turn * 0.5 * way.length() / across.max(0.02);
            stop(HEAVY).min(bend) / b.row().paces[1 + sprint]
        }
        _ => stop(1.) / PACES[sprint],
    };
    part.min(1.)
}
/// An animal has to turn before it goes anywhere, so it gets so many times the patience.
fn patience(me: &Actor) -> u32 {
    if me.kind.beast().is_some() { 2 } else { 1 }
}

/// What the legs do in this tick.
#[derive(Clone, Copy, Debug)]
enum Go {
    /// In this direction, and so many metres are left.
    On(Vec2, f32),
    /// The way is not found yet.
    Wait,
    There,
    NoWay,
}
/// What a walker remembers on the way.
#[derive(Debug, Default)]
struct Legs {
    /// The places of the way, each with the metres from there to its end.
    way: Vec<(u32, f32)>,
    /// How far along it.
    at: usize,
    swims: bool,
    /// The finder looks for a way that is at most so long, from below the table on which I stand.
    /// The number of that question comes second.
    asked: Option<(f32, u32)>,
    down: Vec<u32>,
    /// So many places are still walked one by one.
    careful: usize,
    /// The way leads round something that stopped me, so it is kept for a while.
    round: bool,
    /// The least that was left, and the ticks since then.
    best: f32,
    idle: u32,
    lost: u32,
    /// Ticks without a clear step.
    shut: u32,
    /// Where I have been for so many ticks.
    place: (Vec2, u32),
    /// What stopped me without being on the map.
    jams: Vec<(Vec2, f32, u32)>,
    /// How often I left the way because the goal was in sight, and where the goal was.
    fooled: (u32, Vec2),
    /// Ticks until the finder is asked again after a held key.
    rest: u32,
    /// Ticks without a place of the map under me.
    air: u32,
    /// Which way round the last thing was taken.
    side: f32,
}
impl Legs {
    /// Whether to go straight to the end. What is in sight may still be out of reach behind the
    /// edge of a stair. Then the way is right.
    fn straight(&mut self, sees: bool, end: &End) -> bool {
        if self.fooled.1.distance(end.at) > 1. {
            self.fooled = (0, end.at);
        }
        let straight = sees && !self.round && self.fooled.0 <= FOOLED;
        self.fooled.0 += u32::from(straight && !self.way.is_empty());
        straight
    }
    /// The next step to a place, by any way there is.
    fn toward(&mut self, own: &mut Own, state: &Snapshot, end: &End, here: u32) -> Go {
        let me = state.self_of(state.you());
        let off = me.at.distance(end.at);
        let sees = own.land(state, self.swims).sees(here, end.node) && firm(me, end.at);
        let flat = (me.lift - end.height).abs() < 0.3;
        if off < close(me) && flat && (sees || here == end.node) {
            return Go::There;
        }
        let there = off < ALMOST && level(me.lift, end.height);
        let give_up = if there { Go::There } else { Go::NoWay };
        if self.place.0.distance(me.at) > LONG.1 {
            self.place = (me.at, 0);
        }
        self.place.1 += 1;
        if self.place.1 > LONG.0 * patience(me) {
            return give_up;
        }
        let straight = self.straight(sees && lets(state, end.at), end);
        if straight {
            self.forget(own);
        } else if self.way.is_empty() && self.asked.is_none() {
            self.ask(own, state, here, end, f32::MAX);
        }
        let news = self.news(own, state);
        let solids = solids(state);
        let follows = !straight && !self.way.is_empty();
        let (aim, node, left) = if follows {
            self.follow(own, state, here, &solids)
        } else if sees {
            // Somebody may be in between. Until the way round them is found, I feel for it.
            (end.at, end.node, off)
        } else {
            return if news.is_some() { Go::NoWay } else { Go::Wait };
        };
        if follows && self.shut == SHUT && self.asked.is_none() {
            self.ask(own, state, here, end, f32::MAX);
        }
        if follows && self.shut > SHUT && self.asked.is_none() && self.barred(state) {
            return if self.shut > PATIENCE {
                give_up
            } else {
                Go::Wait
            };
        }
        self.count(state, left);
        if (self.idle > STUCK * patience(me) || self.lost > LOST) && self.asked.is_none() {
            let ahead = (aim - me.at).normalize_or_zero();
            if clears(me.at, me.at + ahead * 0.5, &solids) {
                // It is nobody, but something that is not on the map.
                self.jams.push((me.at + ahead * 0.6, 0.5, JAM));
            }
            self.round = true;
            self.ask(own, state, here, end, f32::MAX);
            (self.idle, self.lost) = (0, 0);
        } else if self.round && self.asked.is_none() {
            self.round = self.at <= 12 && self.at + 1 < self.way.len();
        }
        let step = self.step(own, state, here, (aim, node), &solids);
        Go::On(step, self.brake(me, aim, left))
    }
    /// Whether the next steps of the way lead through somebody who stands there. The finder does
    /// that only where there is no other way.
    fn barred(&self, state: &Snapshot) -> bool {
        let crowd = crowd(state, 0.);
        self.way.iter().skip(self.at + 1).take(8).any(|(i, _)| {
            let (at, height) = (MAP.at(*i), MAP.nodes[*i as usize].height);
            crowd.iter().any(|s| s.fills(at, height))
        })
    }
    /// Metres until one has to stand. From place to place one goes slowly.
    fn brake(&self, me: &Actor, aim: Vec2, left: f32) -> f32 {
        if self.careful > 0 {
            left.min(me.at.distance(aim).max(0.03))
        } else {
            left
        }
    }
    /// The next step after the cursor. There is no way if it is much longer than the line.
    fn after(&mut self, own: &mut Own, state: &Snapshot, end: &End, here: u32) -> Go {
        let me = state.self_of(state.you());
        let line = me.at.distance(end.at);
        let solids = solids(state);
        let sees = own.land(state, self.swims).sees(here, end.node) && firm(me, end.at);
        if self.straight(sees && lets(state, end.at), end) {
            self.forget(own);
            let step = self.step(own, state, here, (end.at, end.node), &solids);
            return Go::On(step, line);
        }
        let most = if self.way.is_empty() {
            ROUND * line + 1.
        } else {
            KEPT * line + 1.5
        };
        // From the end of my way to where the cursor is now.
        let moved = |way: &[(u32, f32)]| {
            let last = way.last().map(|n| MAP.at(n.0));
            last.map_or(f32::MAX, |p| p.distance(end.at))
        };
        let gone = moved(&self.way);
        let ended = gone < 2. && self.at + 1 >= self.way.len();
        self.rest = self.rest.saturating_sub(1);
        if gone > MOVED && self.asked.is_none() && (self.rest == 0 || ended) {
            self.ask(own, state, here, end, most);
            self.rest = REST[0];
        }
        if let Some(None) = self.news(own, state) {
            self.way.clear();
            self.rest = REST[1];
        }
        if self.way.is_empty() {
            return if sees {
                let step = self.step(own, state, here, (end.at, end.node), &solids);
                Go::On(step, line)
            } else if self.asked.is_some() {
                Go::Wait
            } else {
                Go::NoWay
            };
        }
        let gone = moved(&self.way);
        let (aim, node, left) = self.follow(own, state, here, &solids);
        if left + gone > most.max(KEPT * line + 1.5) || self.lost > LOST {
            self.forget(own);
            return Go::NoWay;
        }
        self.count(state, left);
        let step = self.step(own, state, here, (aim, node), &solids);
        Go::On(step, self.brake(me, aim, left + gone))
    }
    /// The next step of a ghost: through everything but cliffs, and up only where feet get up.
    fn haunt(&mut self, own: Option<&mut Own>, state: &Snapshot, ghost: &Ghost, spot: &Spot) -> Go {
        let me = &ghost.me;
        let mut to = spot.at;
        if ghost.bound {
            let body = state.actors[state.you()].at;
            to = body + (to - body).clamp_length_max(TETHER - 0.02);
        }
        let off = me.at.distance(to);
        let straight = ghost.bound || glides(me, to, spot.height);
        if off < close(me) && straight {
            return Go::There;
        }
        let own = match own {
            Some(own) if !straight => own,
            _ => return Go::On(to - me.at, off),
        };
        if cliff(to) {
            return Go::NoWay;
        }
        let near = |p: Vec2, height: f32| {
            let level = |i: &u32| (MAP.nodes[*i as usize].height - height).abs() < 1.;
            let off = |i: &u32| MAP.at(*i).distance(p);
            let all = MAP.around(p, 2.).filter(level);
            all.min_by(|a, b| off(a).total_cmp(&off(b)))
        };
        let (Some(here), Some(node)) = (near(me.at, me.lift), near(to, spot.height)) else {
            return Go::NoWay;
        };
        if self.way.is_empty() && self.asked.is_none() {
            let end = End {
                node,
                at: to,
                height: spot.height,
            };
            self.ask(own, state, here, &end, f32::MAX);
        }
        let news = self.news(own, state);
        if self.way.is_empty() {
            return if news.is_some() { Go::NoWay } else { Go::Wait };
        }
        let (aim, _, left) = self.follow(own, state, here, &[]);
        Go::On(aim - me.at, left)
    }
    /// In the air, or on top of something that is not on the map. If one does not get down on the
    /// side of the goal, one tries the others.
    fn down(&mut self, state: &Snapshot, spot: &Spot) -> Go {
        let me = state.self_of(state.you());
        let under = |n: &&(u32, f32)| MAP.nodes[n.0 as usize].height < me.lift;
        if me.fall > 0.
            && let Some(next) = self.way.iter().skip(self.at).take(4).find(under)
        {
            // Over an edge one falls to the next place of the way, and not past it.
            let to = MAP.at(next.0) - me.at;
            return Go::On(to, to.length());
        }
        let ahead = spot.from - me.at;
        let f = state.controlled();
        self.air += u32::from(f.frozen == 0. && f.stagger == 0);
        if self.air > 8 * SIDE {
            return Go::NoWay;
        }
        let turn = Vec2::from_angle((self.air / SIDE) as f32 * 2.);
        Go::On(turn.rotate(ahead), ahead.length())
    }
    /// Just straight on: on the small field, and as long as there is no map.
    fn blind(&mut self, state: &Snapshot, spot: &Spot) -> Go {
        let me = state.self_of(state.you());
        let to = match spot.thing {
            Some(round) if round > 0. => {
                let side = (me.at - spot.at).normalize_or(Vec2::Y);
                spot.at + side * (round + BODY + 0.15)
            }
            _ => spot.from,
        };
        let off = me.at.distance(to);
        if off < close(me) {
            return Go::There;
        }
        self.count(state, off);
        if state.solid().is_some() || depth(to) > 0. {
            return Go::On(to - me.at, off);
        }
        let solids = solids(state);
        Go::On(super::step(me.at, to, &solids, &mut self.side), off)
    }

    /// Goes on along the way: the place to aim at, its node, and the metres that are left.
    fn follow(
        &mut self,
        own: &Own,
        state: &Snapshot,
        here: u32,
        solids: &[Solid],
    ) -> (Vec2, u32, f32) {
        let land = own.land(state, self.swims);
        let (map, body) = (land.map, state.self_of(state.you()));
        let me = body.at;
        let last = self.way.len() - 1;
        let height = map.nodes[here as usize].height;
        let off = |i: &usize| {
            let n = self.way[*i].0;
            map.at(n).distance(me) + 2. * (map.nodes[n as usize].height - height).abs()
        };
        if self.careful == 0 && self.idle > CAREFUL * patience(body) {
            self.careful = PLACES;
        }
        let mut next = self.at;
        if self.careful == 0 {
            let near = self.at.saturating_sub(4)..=(self.at + 14).min(last);
            self.at = (near.min_by(|a, b| off(a).total_cmp(&off(b)))).unwrap_or(next);
            let (mut seen, mut far) = (false, None);
            for k in LOOK.map(|k| (self.at + k).min(last)) {
                let (node, to) = (self.way[k].0, map.at(self.way[k].0));
                let sees = land.sees(here, node);
                seen |= sees;
                if sees && firm(body, to) && to.distance(me) > REACHED {
                    far = far.or(Some(k));
                    // Rather a little less far than round somebody: the way leads past them.
                    if clears(me, to, solids) {
                        far = Some(k);
                        break;
                    }
                }
            }
            self.lost = if seen { 0 } else { self.lost + 1 };
            next = far.unwrap_or(self.at);
            if far.is_none() && seen {
                // Down from a ledge, or along a very narrow one.
                self.careful = 3;
            }
        }
        if self.careful > 0 {
            // Whoever stands at a trunk has places in it before them.
            while self.at < last && land.blocked(self.way[self.at].0) {
                self.at += 1;
            }
            let (place, height) = {
                let node = self.way[self.at].0;
                (map.at(node), map.nodes[node as usize].height)
            };
            // The feet have to be up on a stair too, or one walks on under it, and down from a
            // wall, or one walks on along its top.
            if me.distance(place) < REACHED && (-0.7..0.3).contains(&(height - body.lift)) {
                self.at = (self.at + 1).min(last);
                self.careful -= 1;
            }
            next = self.at;
        }
        let (node, left) = self.way[next];
        let mut aim = map.at(node);
        if self.careful > 0 && next > 0 && body.lift - map.nodes[node as usize].height > 0.7 {
            // On over the edge until one falls. A ledge above the place would hold me.
            aim += (aim - map.at(self.way[next - 1].0)).normalize_or_zero() * 0.6;
        }
        self.shut = if clears(me, aim, solids) {
            0
        } else {
            self.shut + 1
        };
        // Over the aim, since a short cut leads away from the places of the way.
        (aim, node, left + aim.distance(me))
    }
    /// A direction that leads round trees and people, and never into a wall.
    fn step(
        &mut self,
        own: &Own,
        state: &Snapshot,
        here: u32,
        (to, node): (Vec2, u32),
        solids: &[Solid],
    ) -> Vec2 {
        let (land, me) = (own.land(state, self.swims), state.self_of(state.you()).at);
        let ahead = to - me;
        // The map has nothing in between. Only somebody can be there.
        if clears(me, me + ahead.clamp_length_max(AHEAD), solids) {
            self.side = 0.;
            return ahead;
        }
        let water = |i: u32| land.map.nodes[i as usize].water;
        let worst = water(here).max(water(node));
        turned(me, to, &mut self.side, |dir, reach| {
            past(me, dir, reach, solids)
                && (land.line(here, me + dir * reach, worst, false)).is_some()
        })
    }
    /// Notes how much is left, to know when somebody does not get on.
    fn count(&mut self, state: &Snapshot, left: f32) {
        let f = state.controlled();
        if self.idle == 0 && self.best == 0. || left < self.best - 0.3 {
            (self.best, self.idle) = (left, 0);
        } else if f.frozen == 0. && f.stagger == 0 {
            self.idle += 1;
        }
    }
    fn ask(&mut self, own: &mut Own, state: &Snapshot, from: u32, end: &End, most: f32) {
        self.down = own.down(from, own.coast(end.node));
        let from = self.down.pop().unwrap_or(from);
        let [a, b] = [from, end.node].map(|i| MAP.nodes[i as usize].area);
        // Nobody swims where feet get there too.
        self.swims = a == 0 || a != b;
        own.questions += 1;
        self.asked = Some((most, own.questions));
        own.ways.ask(Ask {
            who: 0,
            from,
            want: Want::Place(end.node),
            avoid: self.jams.clone(),
            crowd: crowd(state, if self.round { 3. } else { 0. }),
            swims: self.swims,
            most: (most * METRE) as u32,
        });
    }
    /// Lets the finder work. `Some(None)`: there is no way, or it is too long.
    fn news(&mut self, own: &mut Own, state: &Snapshot) -> Option<Option<()>> {
        let (most, number) = self.asked?;
        if number != own.questions {
            // Another walk has asked since, so nobody looks for this way any more.
            self.asked = None;
            return None;
        }
        own.ways.spend(&state.actors, SHARE);
        let news = own.ways.answer(0)?;
        self.asked = None;
        let Some(way) = news else {
            return Some(None);
        };
        let (mut left, mut last) = (0., None);
        let way = std::mem::take(&mut self.down).into_iter().chain(way);
        let mut way: Vec<_> = (way.collect::<Vec<_>>().into_iter().rev())
            .map(|n| {
                let at = MAP.at(n);
                left += last.replace(at).map_or(0., |p: Vec2| p.distance(at));
                (n, left)
            })
            .collect();
        if left > most {
            return Some(None);
        }
        way.reverse();
        (self.way, self.at, self.careful, self.lost) = (way, 0, 0, 0);
        self.best = left;
        Some(Some(()))
    }
    fn forget(&mut self, own: &mut Own) {
        let asked = self.asked.take();
        if asked.is_some_and(|(_, number)| number == own.questions) {
            own.ways.forget(0);
        }
        if !self.way.is_empty() {
            self.way.clear();
            (self.best, self.idle, self.careful) = (0., 0, 0);
        }
    }
}
/// Whether nobody stands on the line to a place in sight. Those who walk are no reason to look for
/// a way.
fn lets(state: &Snapshot, to: Vec2) -> bool {
    let me = state.self_of(state.you());
    let near = crowd(state, 0.).into_iter();
    let near = near.filter(|s| level(s.lift, me.lift));
    let near = near.map(|s| Solid {
        at: s.at,
        radius: s.touch - BODY,
        who: None,
    });
    clears(me.at, to, &near.collect::<Vec<_>>())
}
fn cliff(p: Vec2) -> bool {
    TERRAIN.cliffs.iter().any(|c| to_rim(&c.rim, p) > -SHY)
}
/// Whether a ghost gets straight to a place at this height.
fn glides(me: &Actor, to: Vec2, height: f32) -> bool {
    let n = (me.at.distance(to) / 0.25).ceil().max(1.);
    let mut lift = me.lift;
    for k in 1..=n as i32 {
        let p = me.at.lerp(to, k as f32 / n);
        if cliff(p) {
            return false;
        }
        lift = WORLD.stand(p, lift);
    }
    (lift - height).abs() < 0.5
}

/// Where the map and the searches are.
#[derive(Default)]
enum Finder {
    #[default]
    None,
    Making(JoinHandle<Box<Own>>),
    Ready(Box<Own>),
}
/// The key of a walk.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Key {
    /// Down for so many ticks. It may still be a tap.
    New(u32),
    /// It was a tap.
    Up,
    Held,
}
struct Now {
    key: Key,
    ghost: bool,
    /// What the cursor is on, or was on when the key went down.
    spot: Option<Spot>,
    end: Option<End>,
    legs: Legs,
    /// Close to the cursor, with the key held.
    still: bool,
    /// Something else was done, so that a tap is over at once.
    spent: bool,
}
impl Now {
    /// `look` tells what the cursor is on.
    fn tread(
        &mut self,
        finder: &mut Finder,
        state: &Snapshot,
        look: &impl Fn(&dyn Fn(Vec2, f32) -> bool, bool) -> Spot,
    ) -> Go {
        let (me, follows) = (state.self_of(state.you()), self.key == Key::Held);
        let f = state.controlled();
        let free = f
            .beast
            .as_ref()
            .is_some_and(|b| b.place != crate::sim::beasts::Place::Ground);
        if f.wisp.is_some() || free {
            let spot = *self.spot.get_or_insert_with(|| look(&|_, _| true, false));
            let spot = if follows {
                look(&|_, _| true, false)
            } else {
                spot
            };
            self.spot = Some(spot);
            self.end = None;
            let to = spot.at - me.at;
            return if to.length() < close(me) {
                Go::There
            } else {
                Go::On(to, to.length())
            };
        }
        let mut own = match finder {
            Finder::Ready(own) if state.solid().is_some() => Some(&mut **own),
            _ => None,
        };
        // Without a finder the map may still be in the making, and to touch it is to wait for it.
        let here = own.as_ref().and_then(|_| here(me));
        let spot = match self.spot {
            Some(spot) if !follows => spot,
            _ => {
                let own = own.as_deref();
                let coasts = own.zip(here).map(|(own, i)| own.reach(i));
                let coasts = coasts.unwrap_or_default();
                let feet = |p, h| own.is_none_or(|own| own.feet(&coasts, p, h));
                look(&feet, !follows)
            }
        };
        self.spot = Some(spot);
        if let Some(own) = &mut own {
            own.ways.renew(&state.actors);
            if follows || self.end.is_none() {
                self.end = here.and_then(|here| end(own, state, &spot, here));
            }
        }
        let off = me.at.distance(spot.at);
        let line = self.end.map_or(off, |e| me.at.distance(e.at));
        if follows {
            // Beside a thing one is there too.
            self.still = off.min(line) < NEAR[usize::from(self.still)];
            if self.still {
                own.into_iter().for_each(|own| self.legs.forget(own));
                return Go::There;
            }
        }
        let blind = own.is_none();
        let ghost = &state.controlled().ghost;
        let go = match (ghost, own, here, &self.end) {
            (Some(ghost), own, ..) => self.legs.haunt(own, state, ghost, &spot),
            (_, None, ..) => self.legs.blind(state, &spot),
            (_, _, None, _) => self.legs.down(state, &spot),
            (.., None) => Go::NoWay,
            (_, Some(own), Some(here), Some(end)) => {
                self.legs.air = 0;
                if follows {
                    self.legs.after(own, state, end, here)
                } else {
                    self.legs.toward(own, state, end, here)
                }
            }
        };
        if follows {
            // Along the wall, as with the direction keys. While the finder looks, only where the
            // next steps are free.
            let ahead = (spot.at - me.at).normalize_or_zero();
            let free = || WORLD.slide(me.at, me.at + ahead * 0.5, me.lift).1.is_none();
            return match go {
                Go::NoWay => Go::On(ahead, off),
                Go::Wait if free() => Go::On(ahead, off),
                go => go,
            };
        }
        let (ticks, near) = CROWDED;
        let goal = self.end.map_or(spot.at, |e| e.at);
        let mut others = others(state);
        let full = self.legs.idle > ticks && line < near && others.any(|a| crowds(a, me, goal));
        if full || blind && self.legs.idle > STUCK {
            return Go::There;
        }
        // Nobody sets out on a way that a held key would not take, as long as it may become one.
        let long = |w: &(u32, f32)| w.1 > ROUND * line + 1.;
        if self.key != Key::Up && self.legs.way.first().is_some_and(long) {
            return Go::Wait;
        }
        go
    }
}

/// The walk of the player to the cursor, or none.
#[derive(Default)]
pub struct Walk {
    finder: Finder,
    now: Option<Now>,
    /// The walk that goes on if there is no way to the new place.
    before: Option<Now>,
    /// Where there was no way, and the ticks since then.
    sign: Option<(Vec2, f32, u32)>,
}
impl Walk {
    /// Makes the map and all that a search needs in the background. Until then one walks straight.
    pub fn prepare(&mut self, state: &Snapshot) {
        if state.solid().is_none() || !matches!(self.finder, Finder::None) {
            return;
        }
        let actors = state.actors.clone();
        let make = move || Box::new(Own::new(&actors));
        let thread = std::thread::Builder::new().name("way of the player".into());
        // Without it one still walks straight.
        self.finder = thread.spawn(make).map_or(Finder::None, Finder::Making);
    }
    /// Waits until that is done, for captures and tests.
    pub fn wait(&mut self, state: &Snapshot) {
        self.prepare(state);
        self.take(true);
    }
    fn take(&mut self, wait: bool) {
        self.finder = match std::mem::take(&mut self.finder) {
            Finder::Making(job) if wait || job.is_finished() => {
                job.join().map_or(Finder::None, Finder::Ready)
            }
            finder => finder,
        }
    }
    /// The key goes down.
    pub fn press(&mut self) {
        let old = self.now.take().filter(|n| n.key == Key::Up);
        self.before = old.or(self.before.take());
        self.now = Some(Now {
            key: Key::New(0),
            ghost: false,
            spot: None,
            end: None,
            legs: Legs::default(),
            still: false,
            spent: false,
        });
        self.sign = None;
    }
    /// Something else that one does ends the walk after a tap. After a held key it goes on.
    pub fn stop(&mut self) {
        self.now.take_if(|n| n.key == Key::Up);
        self.before = None;
        if let Some(now) = &mut self.now {
            now.spent = true;
        }
    }
    pub fn end(&mut self) {
        (self.now, self.before) = (None, None);
    }
    /// Where a tap leads, and the height of the ground there.
    pub fn goal(&self) -> Option<(Vec2, f32)> {
        let now = self.now.as_ref().filter(|n| n.key == Key::Up)?;
        let end = now.end.map(|e| (e.at, e.height));
        end.or_else(|| now.spot.map(|s| (s.from, s.height)))
    }
    /// Where there is no way, and how much of its time the sign for it has been there.
    pub fn sign(&self) -> Option<(Vec2, f32, f32)> {
        let (at, height, age) = self.sign?;
        Some((at, height, age as f32 / SIGN as f32))
    }
    /// One tick. Gives the direction in the world, or None if there is no walk. `held`: the key is
    /// down.
    pub fn step(
        &mut self,
        frame: &Frame,
        cursor: Vec2,
        state: &Snapshot,
        held: bool,
        sprint: bool,
    ) -> Option<Vec2> {
        self.go(state, held, sprint, |feet, bodies| {
            under(frame, cursor, state, feet, bodies)
        })
    }
    fn go(
        &mut self,
        state: &Snapshot,
        held: bool,
        sprint: bool,
        look: impl Fn(&dyn Fn(Vec2, f32) -> bool, bool) -> Spot,
    ) -> Option<Vec2> {
        self.sign = (self.sign.map(|(at, h, age)| (at, h, age + 1))).filter(|s| s.2 < SIGN);
        self.take(false);
        let mut now = self.now.take()?;
        let (me, f) = (
            state.self_of(state.you()),
            &state.play.as_ref()?.fighters[state.you()],
        );
        if now.spot.is_none() {
            now.ghost = f.ghost.is_some();
        }
        now.key = match now.key {
            Key::New(_) if !held && now.spent => return None,
            Key::New(_) if !held => Key::Up,
            Key::New(n) if n < TAP => Key::New(n + 1),
            Key::New(_) => Key::Held,
            Key::Held if !held => return None,
            key => key,
        };
        let (tapped, follows) = (now.key == Key::Up, now.key == Key::Held);
        // Whoever falls or dies gets up as somebody with other plans.
        let same = now.ghost == f.ghost.is_some() && (now.ghost || f.wisp.is_some() || me.hp > 0.);
        if !follows && (!same || f.doll.is_some() && !now.ghost) {
            self.before = None;
            return None;
        }
        now.ghost = f.ghost.is_some();
        let mut go = now.tread(&mut self.finder, state, &look);
        if matches!(go, Go::NoWay) && !follows {
            if tapped {
                self.sign = now.spot.map(|s| (s.seen.0, s.seen.1, 0));
            }
            // Nothing else comes of it: the walk before it goes on.
            if let Some(mut old) = self.before.take() {
                go = old.tread(&mut self.finder, state, &look);
                if tapped {
                    now = old;
                } else if matches!(go, Go::On(..) | Go::Wait) {
                    self.before = Some(old);
                }
            }
        } else if follows || !matches!(go, Go::Wait) {
            self.before = None;
        }
        let step = match go {
            // A wisp coasts for another (1 - ease) / ease ticks when the key comes up.
            Go::On(way, _) if f.wisp.is_some() => crate::sim::wisp::steer(way, f.wisp.unwrap()),
            Go::On(way, left) => way.normalize_or_zero() * ease(me, way, left, sprint),
            Go::There | Go::NoWay if tapped => return None,
            _ => Vec2::ZERO,
        };
        self.now = Some(now);
        Some(step)
    }
}

#[cfg(test)]
mod tests;
