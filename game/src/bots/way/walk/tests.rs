use super::{super::tests::peopled, *};
use crate::{
    bots::Dice,
    build::storey_at,
    sim::{Beast, Pad, Server, start::START},
};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    iter::once,
    time::Instant,
};

/// How a walk went.
#[derive(Clone, Copy, Debug)]
struct Run {
    /// Ticks until the first step.
    waited: u32,
    /// Where the ring was, if there was one.
    ring: Option<(Vec2, f32)>,
    no_way: bool,
    at: Vec2,
    lift: f32,
}
fn put(s: &mut Server, at: Vec2, lift: f32) {
    let (actors, play) = s.stage();
    (actors[0].at, actors[0].lift) = (at, lift);
    (actors[0].locomotion, actors[0].velocity) = (Vec2::ZERO, Vec2::ZERO);
    play.fighters[0].previous_at = at;
}
/// Milliseconds of each tick, and whether the finder searched in it.
type Took = Vec<(f64, bool)>;
/// Taps on a place and goes on until the walk is over.
fn tap(s: &mut Server, walk: &mut Walk, spot: Spot, sprint: bool, took: &mut Took) -> Run {
    walk.press();
    let (mut ticks, mut waited, mut ring) = (0, None, None);
    // Keep the allowance for short detours. On long crossings allow 1.5 m/s for sand and water.
    let distance = s.snapshot().actors[0].at.distance(spot.at);
    let limit = 6000.max((distance * 60. / 1.5).ceil() as u32);
    while ticks < limit {
        let asks = |walk: &Walk| walk.now.as_ref().is_some_and(|n| n.legs.asked.is_some());
        let (begun, asked) = (Instant::now(), asks(walk));
        let way = walk.go(s.snapshot(), false, sprint, |_, _| spot);
        let time = begun.elapsed().as_secs_f64() * 1e3;
        took.push((time, asked || asks(walk)));
        let Some(movement) = way else { break };
        ring = walk.goal();
        if movement != Vec2::ZERO {
            waited.get_or_insert(ticks);
        }
        s.play_step([Pad {
            movement,
            sprint,
            aim: spot.at,
            ..Pad::default()
        }]);
        ticks += 1;
    }
    let me = s.snapshot().actors[0];
    assert!(ticks < limit, "still walking to {} from {}", spot.at, me.at);
    Run {
        waited: waited.unwrap_or(ticks),
        ring,
        no_way: walk.sign.is_some(),
        at: me.at,
        lift: me.lift,
    }
}
fn node(i: u32) -> (Vec2, f32) {
    (MAP.at(i), MAP.nodes[i as usize].height)
}
/// All places that hang together get the same number, also through deep water. It looks at each
/// step on its own and knows neither areas nor shores.
fn flood() -> Vec<u32> {
    let mut name = vec![0; MAP.nodes.len()];
    for i in 0..name.len() as u32 {
        if name[i as usize] > 0 {
            continue;
        }
        name[i as usize] = i + 1;
        let mut open = vec![i];
        while let Some(j) = open.pop() {
            for k in (0..8).filter_map(|way| MAP.go(j, way, true)) {
                if name[k as usize] == 0 {
                    name[k as usize] = i + 1;
                    open.push(k);
                }
            }
        }
    }
    name
}
/// From which numbers of the flood one gets over an edge to which other ones. There is no way back,
/// and nobody leaves the largest one like that.
fn falls(flood: &[u32]) -> HashSet<(u32, u32)> {
    let mut sizes = HashMap::new();
    flood
        .iter()
        .for_each(|f| *sizes.entry(*f).or_insert(0) += 1);
    let main = *sizes.iter().max_by_key(|s| s.1).unwrap().0;
    let high = (0..).zip(flood).filter(|(_, f)| **f != main);
    high.flat_map(|(i, f)| {
        let over = (0..8).flat_map(move |way| [MAP.fall(i, way), MAP.step(i, way)]);
        over.flatten().map(move |j| (*f, flood[j as usize]))
    })
    .collect()
}
/// Whether there is a way, as the flood sees it.
fn leads(flood: &[u32], falls: &HashSet<(u32, u32)>, (from, to): (u32, u32)) -> bool {
    let (to, mut all) = (flood[to as usize], vec![flood[from as usize]]);
    let mut i = 0;
    while i < all.len() && !all.contains(&to) {
        let below = falls.iter().filter(|f| f.0 == all[i]).map(|f| f.1);
        let more: Vec<u32> = below.filter(|f| !all.contains(f)).collect();
        all.extend(more);
        i += 1;
    }
    all.contains(&to)
}
/// Whether feet get from one place to another without touching those who stand around.
fn passes((from, to): (u32, u32), people: &[Actor], wide: f32) -> bool {
    let free = |i: &u32| {
        let (at, height) = node(*i);
        let touch = |a: &Actor| level(a.lift, height) && a.at.distance(at) < BODY + wide;
        !people.iter().any(touch)
    };
    let mut seen = HashSet::from([from]);
    let mut open = VecDeque::from([from]);
    while let Some(i) = open.pop_front() {
        if i == to {
            return true;
        }
        let near = |i: &u32| MAP.at(*i).distance(START) < 60.;
        let next = (0..8).filter_map(|way| MAP.go(i, way, true));
        open.extend(next.filter(|j| near(j) && free(j) && seen.insert(*j)));
    }
    false
}
/// Random places, always the same ones. Half of the starts and half of the ends are upstairs.
fn pairs(count: usize) -> Vec<(u32, u32)> {
    let all = 0..MAP.nodes.len() as u32;
    let high = |i: &u32| storey_at(MAP.nodes[*i as usize].height) > 0;
    let (upper, all) = (all.clone().filter(high).collect(), all.collect());
    let mut dice = Dice::new(35);
    let mut one = |high: bool| {
        let from: &Vec<u32> = if high { &upper } else { &all };
        from[((dice.roll() * from.len() as f32) as usize).min(from.len() - 1)]
    };
    let mut all = (0..).map(|i| (one(i % 4 > 1), one(i % 2 > 0)));
    let all = all.by_ref().filter(|(from, to)| from != to);
    all.take(count).collect()
}
fn line((from, to): &(u32, u32)) -> f32 {
    MAP.at(*from).distance(MAP.at(*to))
}
/// Walks all of them on six threads, each with a world of its own.
fn walked(all: &[(u32, u32)]) -> (Vec<Run>, Took) {
    let part = |k: usize| {
        let mut s = peopled(&[START]);
        let mut walk = Walk::default();
        walk.wait(s.snapshot());
        let mut took = vec![];
        let mine = all.iter().enumerate().skip(k).step_by(6);
        let runs: Vec<_> = mine
            .map(|(i, &(from, to))| {
                let ((at, lift), (goal, height)) = (node(from), node(to));
                put(&mut s, at, lift);
                let goal = Spot::ground(goal, height);
                (i, tap(&mut s, &mut walk, goal, i % 3 > 0, &mut took))
            })
            .collect();
        (runs, took)
    };
    let (mut runs, mut took) = (vec![], vec![]);
    std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..6).map(|k| scope.spawn(move || part(k))).collect();
        for job in jobs {
            let (all, times) = job.join().unwrap();
            runs.extend(all);
            took.extend(times);
        }
    });
    runs.sort_by_key(|r| r.0);
    (runs.into_iter().map(|r| r.1).collect(), took)
}
/// Whether somebody arrived, or was right to say that there is no way.
fn fault(run: &Run, (from, to): (u32, u32), way: bool) -> Option<String> {
    let (goal, height) = node(to);
    let fine = match run.ring.filter(|_| !run.no_way) {
        // A tree may stand on the place.
        Some((at, h)) => {
            run.at.distance(at) < 0.12
                && (run.lift - h).abs() < 0.3
                && at.distance(goal) < if way { BESIDE } else { 2.5 }
                && (h - height).abs() < 1.2
        }
        None => run.no_way && !way,
    };
    let (from, to) = (node(from), node(to));
    (!fine).then(|| format!("{from:?} to {to:?}, a way is there: {way}, {run:?}"))
}
#[test]
fn two_hundred_walks_all_over_the_world_arrive() {
    let flood = flood();
    let falls = falls(&flood);
    let mut all = pairs(200);
    // And one to each area to which there may be no way.
    let areas = MAP.nodes.iter().map(|n| n.area).max().unwrap();
    let home = MAP.here(START, 0.).unwrap();
    all.extend((1..=areas).map(|a| {
        let mut nodes = (0..).zip(&MAP.nodes);
        (home, nodes.find(|(_, n)| n.area == a).unwrap().0)
    }));
    // Keep the long climb and swim when more land changes the random pairs.
    for (from, lift, to, height) in [
        (Vec2::new(-434.25, 8.25), 0., Vec2::new(71., 34.), 3.1),
        (Vec2::new(-315.75, 84.), 0., Vec2::new(102., 131.), 0.),
        (
            Vec2::new(-427., -338.75),
            0.,
            Vec2::new(43., 102.75),
            1.8957675,
        ),
        (
            Vec2::new(-120., 154.75),
            6.1,
            Vec2::new(-249.75, -368.75),
            -3.,
        ),
        (Vec2::new(-121., 154.75), 6.1, Vec2::new(-353.5, -261.), 0.),
        // Down from the wall of the Old Bell.
        (Vec2::new(220.25, -79.), 2.407, Vec2::new(47.5, -19.5), 3.1),
        (
            Vec2::new(-382.75, 143.25),
            3.8628,
            Vec2::new(-301.75, -246.5),
            -3.,
        ),
    ] {
        let start = MAP.here(from, WORLD.stand(from, lift)).unwrap();
        all.push((start, MAP.here(to, height).unwrap()));
    }
    let (runs, _) = walked(&all);
    let faults = runs
        .iter()
        .zip(&all)
        .filter_map(|(r, p)| fault(r, *p, leads(&flood, &falls, *p)));
    let faults: Vec<_> = faults.collect();
    assert!(faults.is_empty(), "{}: {}", faults.len(), faults.join("\n"));
    assert!(runs.iter().any(|r| r.no_way));
    // The window shows at most about 45 m.
    let waited = |far: f32| {
        let near = runs.iter().zip(&all).filter(|(_, p)| line(p) < far);
        near.map(|(r, _)| r.waited).max().unwrap()
    };
    let (near, far) = (waited(45.), waited(f32::MAX));
    assert!(near <= TAP && far <= 60, "{near} and {far} ticks");
}
/// Whoever stands on a wall, a roof or a frame gets down from it and goes on.
#[test]
fn one_comes_down_from_every_top_in_the_world() {
    let s = peopled(&[START]);
    let state = s.snapshot();
    let own = Own::new(&state.actors);
    let land = own.land(state, true);
    let mut tops: HashMap<u16, Vec<u32>> = HashMap::new();
    for i in own.edges.keys() {
        tops.entry(own.coast(*i)).or_default().push(*i);
    }
    // The nearest free place some metres on from the landing.
    let on = |l: u32| {
        let mut seen = HashSet::from([l]);
        let mut open = VecDeque::from([l]);
        while let Some(j) = open.pop_front() {
            if MAP.at(j).distance(MAP.at(l)) > 5. && !land.blocked(j) {
                return Some(j);
            }
            open.extend(
                (0..8)
                    .filter_map(|w| MAP.step(j, w))
                    .filter(|k| seen.insert(*k)),
            );
        }
        None
    };
    let mut all = vec![];
    for mut edges in tops.into_values() {
        edges.sort_unstable();
        // Both ends and the middle of each.
        for i in [0, edges.len() / 2, edges.len() - 1].map(|k| edges[k]) {
            let landing = own.down(i, own.main).last().copied();
            let landing = landing.filter(|l| own.coast(*l) == own.main);
            all.extend(landing.and_then(on).map(|goal| (i, goal)));
        }
    }
    all.sort_unstable();
    all.dedup();
    assert!(all.len() > 1000, "{}", all.len());
    let (runs, _) = walked(&all);
    let arrives = |r: &Run| !r.no_way && r.ring.is_some_and(|(at, _)| r.at.distance(at) < 0.12);
    let bad = runs.iter().zip(&all).filter(|(r, _)| !arrives(r));
    let bad: Vec<_> = bad
        .map(|(r, p)| format!("{:?} to {:?}: {r:?}", node(p.0), node(p.1)))
        .collect();
    assert!(
        bad.is_empty(),
        "{} of {}: {}",
        bad.len(),
        all.len(),
        bad.join("\n")
    );
}
#[test]
fn all_thirty_crossings_of_the_great_cave_are_walkable() {
    use crate::terrain::cave::{FLOOR, GREAT, SMALL, foot};
    let below = |door| MAP.here(foot(door) - Vec2::Y, FLOOR).unwrap();
    let doors = GREAT.map(below);
    let mut open = VecDeque::from([doors[0]]);
    let mut reached = HashSet::from([doors[0]]);
    while let Some(i) = open.pop_front() {
        let next = (0..8).filter_map(|way| MAP.step(i, way));
        open.extend(next.filter(|&j| MAP.nodes[j as usize].height == FLOOR && reached.insert(j)));
    }
    assert!(doors.iter().all(|i| reached.contains(i)));
    assert!(SMALL.map(below).iter().all(|i| !reached.contains(i)));
    let mut trips = vec![];
    for i in doors {
        trips.extend(doors.iter().filter(|&&j| j != i).map(|&j| (i, j)));
    }
    for door in SMALL {
        let inside = MAP.here(door - Vec2::Y * 15., FLOOR).unwrap();
        trips.extend([(below(door), inside), (inside, below(door))]);
    }
    let (runs, _) = walked(&trips);
    let faults: Vec<_> = runs
        .iter()
        .zip(&trips)
        .filter_map(|(r, &p)| fault(r, p, true))
        .collect();
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    for (run, pair) in runs.iter().zip(&trips) {
        assert!(
            run.waited <= if line(pair) < 45. { TAP } else { 60 },
            "{run:?}"
        );
    }
}
/// The finder has one question at a time. A walk that has lost its own to another one asks again.
#[test]
fn a_walk_whose_question_is_gone_asks_again() {
    let s = peopled(&[START]);
    let state = s.snapshot();
    let mut walk = Walk::default();
    walk.wait(state);
    let Finder::Ready(own) = &mut walk.finder else {
        panic!("no map");
    };
    let here = here(state.self_of(0)).unwrap();
    // Ticks until it has its way.
    let mut look = |legs: &mut Legs, end: &End, most: usize| {
        let waits = |_: &usize| matches!(legs.toward(own, state, end, here), Go::Wait);
        (0..most).take_while(waits).count()
    };
    // Two ways that take the finder more than a tick.
    let ends = (0..MAP.nodes.len() as u32).step_by(9973).map(|node| {
        let (at, height) = self::node(node);
        End { node, at, height }
    });
    let slow = |end: &End| {
        let mut legs = Legs::default();
        look(&mut legs, end, 100) > 2 && !legs.way.is_empty()
    };
    let ends: Vec<_> = ends.filter(slow).take(2).collect();
    let [mut first, mut second] = [Legs::default(), Legs::default()];
    assert_eq!(look(&mut first, &ends[0], 1), 1);
    assert!(look(&mut second, &ends[1], 100) < 60);
    assert!(look(&mut first, &ends[0], 100) < 60);
    assert_eq!(first.way.last().unwrap().0, ends[0].node);
}
#[test]
fn nobody_leaves_a_coast_within_an_area() {
    // The areas are the work of the map, for the characters that do not swim.
    let mut all = HashMap::new();
    for (n, coast) in MAP.nodes.iter().zip(coasts(&MAP)) {
        if n.area > 0 {
            assert_eq!(*all.entry(n.area).or_insert(coast), coast);
        }
    }
    assert!(all.into_values().collect::<HashSet<_>>().len() > 1);
}
/// Walks through a crowd that stands around the inn, on all storeys. Gives how many arrive.
fn through_a_crowd(beast: Option<Beast>) -> usize {
    let near = |i: &u32| MAP.at(*i).distance(START) < 26. && MAP.nodes[*i as usize].area > 0;
    let nodes: Vec<u32> = (0..MAP.nodes.len() as u32).filter(near).collect();
    let mut dice = Dice::new(35);
    let mut one = || nodes[((dice.roll() * nodes.len() as f32) as usize).min(nodes.len() - 1)];
    let stand: Vec<u32> = (0..80).map(|_| one()).collect();
    let pairs: Vec<_> = (0..150).map(|_| (one(), one())).collect();
    let places: Vec<Vec2> = once(START)
        .chain(stand.iter().map(|i| MAP.at(*i)))
        .collect();
    let part = |k: usize| {
        let mut s = peopled(&places);
        if let Some(beast) = beast {
            s.become_beast(beast);
        }
        for (a, i) in s.stage().0[1..].iter_mut().zip(&stand) {
            a.lift = node(*i).1;
        }
        let mut walk = Walk::default();
        walk.wait(s.snapshot());
        let mut arrive = 0;
        for (i, &(from, to)) in pairs.iter().enumerate().skip(k).step_by(6) {
            let ((at, lift), (goal, height)) = (node(from), node(to));
            put(&mut s, at, lift);
            let goal = Spot::ground(goal, height);
            let run = tap(&mut s, &mut walk, goal, i % 3 > 0, &mut vec![]);
            let s = s.snapshot();
            let (people, wide) = (&s.actors[1..=stand.len()], s.actors[0].radius());
            if run.no_way {
                // Somebody who stands in a door or on a stair cannot be pushed away.
                assert!(!passes((from, to), people, wide), "{i}: {run:?}");
            } else {
                let off = run.ring.map(|r| run.at.distance(r.0));
                assert!(off.is_some_and(|off| off < 1.2), "{i}: {run:?}");
                arrive += 1;
            }
        }
        arrive
    };
    std::thread::scope(|scope| {
        let part = &part;
        let jobs: Vec<_> = (0..6).map(|k| scope.spawn(move || part(k))).collect();
        jobs.into_iter().map(|job| job.join().unwrap()).sum()
    })
}
#[test]
fn people_who_stand_around_stop_nobody_who_can_get_past() {
    for beast in [None, Some(Beast::Stag)] {
        let arrive = through_a_crowd(beast);
        assert!(arrive > 120, "{beast:?}: {arrive}");
    }
}

#[test]
#[ignore = "a measurement"]
fn what_a_walk_costs() {
    let begun = Instant::now();
    drop(Own::new(&[]));
    let time = begun.elapsed().as_secs_f32();
    println!("{time:.2} s for the map and the coasts, in the background");
    let count = std::env::var("PAIRS").map_or(3000, |n| n.parse().unwrap());
    let (flood, all) = (flood(), pairs(count));
    let falls = falls(&flood);
    let begun = Instant::now();
    let (runs, took) = walked(&all);
    let faults = runs.iter().zip(&all).enumerate();
    for (i, (r, p)) in faults {
        let Some(f) = fault(r, *p, leads(&flood, &falls, *p)) else {
            continue;
        };
        println!("BAD {i} {f}");
    }
    let no_way = runs.iter().filter(|r| r.no_way).count();
    let time = begun.elapsed().as_secs_f32();
    println!("{count} walks in {time:.1} s, {no_way} without a way");
    let of = |name: &str, mut all: Vec<f64>, unit: &str| {
        all.sort_by(f64::total_cmp);
        let part = |p: usize| all[(all.len() * p / 1000).min(all.len() - 1)];
        let mean = all.iter().sum::<f64>() / all.len() as f64;
        println!(
            "{name}: {} mean {mean:.4} 50% {:.3} 90% {:.3} 99% {:.3} 99.9% {:.3} most {:.3} {unit}",
            all.len(),
            part(500),
            part(900),
            part(990),
            part(999),
            part(1000)
        );
    };
    of("ticks", took.iter().map(|t| t.0).collect(), "ms");
    let searches = took.iter().filter(|t| t.1);
    of("ticks that search", searches.map(|t| t.0).collect(), "ms");
    let waits = |far: f32| {
        let near = runs.iter().zip(&all).filter(move |(_, p)| line(p) < far);
        near.map(|(r, _)| f64::from(r.waited)).collect()
    };
    of("until the first step", waits(f32::MAX), "ticks");
    of("within 45 m, as in the window", waits(45.), "ticks");
}
