use crate::{
    bots::{Bots, Brain, Dice, Event, Fault, Orders, Temper, View},
    sim::{Actor, Body, Pad, Server, WORLD, land::Grove, start::START},
};
use glam::{Vec2, vec2};
use std::{
    f32::consts::TAU,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    time::Instant,
};

/// A brain made of one function.
struct Act<F>(F);
impl<F: FnMut(&View, &mut Orders) + Send + Sync> Brain for Act<F> {
    fn think(&mut self, view: &View, orders: &mut Orders, _: &mut Dice) -> Result<(), Fault> {
        (self.0)(view, orders);
        Ok(())
    }
}
/// The world with other people in it.
pub(super) fn peopled(places: &[Vec2]) -> Server {
    let mut s = Server::world();
    let (actors, play) = s.stage();
    let wild = actors.split_off(play.fighters.len());
    let like = play.fighters[1].clone();
    actors.clear();
    play.fighters.clear();
    for &at in places {
        let mut p = Actor::new(at, Vec2::X, Body::Person);
        p.lift = WORLD.stand(at, 0.);
        actors.push(p);
        let mut f = like.clone();
        f.previous_at = at;
        play.fighters.push(f);
    }
    actors.extend(wild);
    play.land.grove = Some(Arc::new(Grove::new(actors)));
    s
}
/// Far places on the ground, all over the world.
const FAR: [Vec2; 12] = [
    vec2(90.6, 92.8),
    vec2(-17.6, 90.),
    vec2(48.4, 9.6),
    vec2(29.5, 66.5),
    vec2(-100., 0.),
    vec2(-60., 60.),
    vec2(100., 0.),
    vec2(10., 100.),
    vec2(70., 50.),
    vec2(-120., 100.),
    vec2(-40., -20.),
    vec2(41.2, -9.4),
];

/// Prints how long a tick of twelve walkers takes. Run it with `--ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn pads_time() {
    let places: Vec<_> = (0..13)
        .map(|i| START + Vec2::from_angle(i as f32 * 2.4) * (0.9 * (i as f32).sqrt()))
        .collect();
    let run = || {
        let mut s = peopled(&places);
        let mut bots = Bots::default();
        for id in 1..13 {
            let mut n = id;
            let brain = Act(move |view: &View, orders: &mut Orders| {
                // All ask at once in the beginning, and again each 40 s.
                let turn = id + (view.time / 40.) as usize;
                if n != turn || orders.walk == crate::bots::Walk::Stay {
                    n = if n == turn { n + 7 } else { turn };
                    orders.go(FAR[n % 12], 1., true);
                }
            });
            bots.add(id, Temper::default(), 1, Box::new(brain));
        }
        bots.spread();
        let mut took = vec![];
        for _ in 0..7200 {
            let begun = Instant::now();
            let pads = bots.pads(s.snapshot());
            took.push(begun.elapsed().as_secs_f64() * 1e3);
            s.play_step(pads);
        }
        let ends: Vec<_> = s.snapshot().actors[..13].iter().map(|a| a.at).collect();
        (took, ends)
    };
    let runs: Vec<_> = (0..3).map(|_| run()).collect();
    assert!(runs.iter().all(|r| r.1 == runs[0].1), "not the same run");
    // The fastest of each tick counts, so that other work on the machine does not.
    let least = |t: usize| runs.iter().map(|r| r.0[t]).fold(f64::MAX, f64::min);
    let mut took: Vec<_> = (0..7200).map(least).collect();
    println!("first tick: {:.3} ms", took.remove(0));
    took.sort_by(f64::total_cmp);
    println!(
        "pads: mean {:.3} ms, 99% {:.3} ms, longest {:.3} ms",
        took.iter().sum::<f64>() / took.len() as f64,
        took[took.len() * 99 / 100],
        took[took.len() - 1]
    );
}

/// Prints how large the map is and how long it takes to make.
#[test]
#[ignore = "a measurement, not a check"]
fn map_size() {
    let _ = (&*WORLD, WORLD.stand(Vec2::ZERO, 0.));
    let begun = Instant::now();
    let map = &*super::map::MAP;
    println!(
        "map: {:.2} s, {} places, {:.1} MB, {} areas, {} floors",
        begun.elapsed().as_secs_f32(),
        map.nodes.len(),
        map.bytes() as f32 / 1e6,
        map.nodes.iter().map(|n| n.area).max().unwrap(),
        map.nodes.iter().map(|n| n.floor).max().unwrap(),
    );
}

/// A walker that goes to one place, and what it was told.
fn walker(to: Vec2, near: f32) -> (Box<dyn Brain>, Arc<AtomicBool>) {
    let (no_way, mut told) = (Arc::new(AtomicBool::new(false)), false);
    let news = no_way.clone();
    let brain = Act(move |view: &View, orders: &mut Orders| {
        if view.events.iter().any(|e| matches!(e, Event::NoWay { .. })) {
            news.store(true, Relaxed);
        }
        if !told {
            orders.go(to, near, true);
            told = true;
        }
    });
    (Box::new(brain), no_way)
}
/// The farmhouse has two doors, and somebody stands in the nearer one.
#[test]
fn a_blocked_door_leads_to_the_other_one() {
    let (from, door) = (vec2(-34.37, 87.12), vec2(-34.39, 88.34));
    for (to, near) in [(vec2(-33., 90.), 1.), (vec2(-42., 83.), 2.)] {
        let mut s = peopled(&[from, door]);
        let (brain, no_way) = walker(to, near);
        let mut bots = Bots::default();
        bots.add(0, Temper::default(), 1, brain);
        let there = (0..15 * 60).any(|_| {
            let mut pads = bots.pads(s.snapshot());
            pads.resize(2, Pad::default());
            s.play_step(pads);
            s.snapshot().actors[0].at.distance(to) < near + 0.3
        });
        let all = &s.snapshot().actors;
        assert!(there && !no_way.load(Relaxed), "{to}: at {}", all[0].at);
        assert!(all[1].at.distance(door) < 0.3, "pushed to {}", all[1].at);
    }
}
#[test]
fn a_felled_tree_opens_the_way() {
    let to = START + vec2(-1., 4.);
    // Trees from elsewhere, in a ring around the goal.
    let ring = |s: &mut Server| {
        let (actors, play) = s.stage();
        let trees = (0..actors.len())
            .rev()
            .filter(|&i| actors[i].kind == Body::Post);
        let ids: Vec<_> = trees.take(14).collect();
        for (i, &id) in ids.iter().enumerate() {
            actors[id].at = to + Vec2::from_angle(i as f32 * TAU / 14.) * 2.6;
        }
        play.land.grove = Some(Arc::new(Grove::new(actors)));
        ids
    };
    let run = |felled: bool| {
        let mut s = peopled(&[START + vec2(6., 4.)]);
        let ids = ring(&mut s);
        if felled {
            for &id in &ids[..2] {
                s.stage().0[id].hp = 0.;
            }
        }
        let mut bots = Bots::default();
        let (brain, no_way) = walker(to, 0.5);
        bots.add(0, Temper::default(), 1, brain);
        for _ in 0..600 {
            let pads = bots.pads(s.snapshot());
            s.play_step(pads);
        }
        let off = s.snapshot().actors[0].at.distance(to);
        (no_way.load(Relaxed), off)
    };
    let (no_way, off) = run(false);
    assert!(no_way && off > 2.5, "through the trees: {no_way} {off}");
    let (no_way, off) = run(true);
    assert!(!no_way && off < 0.8, "the gap is not used: {no_way} {off}");
}
#[test]
fn twelve_walk_at_once_and_twice_the_same() {
    let places: Vec<_> = (0..13)
        .map(|i| START + Vec2::from_angle(i as f32 * 2.4) * (0.9 * (i as f32).sqrt()))
        .collect();
    let run = || {
        let mut s = peopled(&places);
        let mut bots = Bots::default();
        for (i, to) in FAR.into_iter().enumerate() {
            bots.add(i + 1, Temper::default(), 1, walker(to, 1.).0);
        }
        for _ in 0..70 * 60 {
            let pads = bots.pads(s.snapshot());
            s.play_step(pads);
        }
        let all = &s.snapshot().actors[1..13];
        all.iter().map(|a| a.at).collect::<Vec<_>>()
    };
    let ends = run();
    for (at, to) in ends.iter().zip(FAR) {
        assert!(at.distance(to) < 1.4, "{at} is not {to}");
    }
    assert_eq!(ends, run());
}

#[test]
fn two_scripts_cross_the_desert_in_opposite_directions() {
    let desert = vec2(-315.75, 84.);
    let mut s = peopled(&[desert, START]);
    let mut bots = Bots::default();
    let goals = [START, desert];
    let mut failed = vec![];
    for (id, goal) in goals.into_iter().enumerate() {
        let (brain, no_way) = walker(goal, 1.);
        bots.add(id, Temper::default(), 1, brain);
        failed.push(no_way);
    }
    let arrived = (0..120 * 60).any(|_| {
        s.play_step(bots.pads(s.snapshot()));
        let actors = &s.snapshot().actors;
        actors
            .iter()
            .zip(goals)
            .all(|(a, goal)| a.at.distance(goal) < 1.3)
    });
    let [a, b] = [0, 1].map(|i| s.snapshot().actors[i].at);
    assert!(
        arrived && !failed.iter().any(|f| f.load(Relaxed)),
        "{a} and {b}"
    );
}
