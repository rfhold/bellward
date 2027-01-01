//! The four bosses fight the parties of the README at home, among their own walls and pillars.
use bellward_effects::{
    bots::{Bots, arena::Entrant, way},
    build::{CELL, TOWN},
    sim::{
        Balance, Body, Numbers, Part, Server, WORLD,
        beasts::{Beast, Doing, Place},
    },
    terrain::cave,
};
use glam::{Vec2, vec2};
use std::collections::VecDeque;

const SECONDS: usize = 120;

#[derive(Debug, Default)]
struct Seen {
    /// The most ticks in which it was free and on its feet, and stood still.
    still: usize,
    /// There and back again within a fifth of a second.
    shakes: usize,
    moves: usize,
    hurt: f32,
    /// Share of the free time in which it went somewhere.
    walks: f32,
}
/// A free place for the party, in sight of it.
fn start(kind: Beast, i: usize) -> Vec2 {
    let ring = |middle: Vec2, floor: f32, far: f32| {
        let all = (0..64).map(|k| middle + Vec2::from_angle(k as f32 * 0.098) * far);
        let free = |at: &Vec2| {
            (0..=10).all(|t| {
                let at = middle.lerp(*at, 0.3 + 0.07 * t as f32);
                let lift = WORLD.stand(at, floor);
                (lift - floor).abs() < 1. && WORLD.room(at, lift)
            })
        };
        all.filter(free).nth(i).expect("a free place")
    };
    match kind {
        Beast::Troll => vec2(-252. + 1.2 * i as f32, -358.),
        Beast::SpiderQueen => ring(cave::HALL, cave::FLOOR, 8.),
        Beast::Dragon => ring(vec2(-223., -143.), WORLD.stand(vec2(-223., -143.), 0.), 11.),
        _ => {
            let house = TOWN.iter().find(|p| p.label == "mansion").unwrap();
            house
                .site
                .to_world(vec2(4.9 + 0.75 * i as f32, 12.2) * CELL)
        }
    }
}
/// A boss at home with a party before it, and its place among the actors.
fn meet(kind: Beast, party: &[&str], seed: u32) -> (Server, Bots, usize) {
    let all: Vec<_> = (party.iter().map(|n| Entrant::named(n, 1).unwrap())).collect();
    let people: Vec<Part> = (all.iter().enumerate())
        .map(|(i, e)| Part {
            name: format!("Ash {i}"),
            at: Vec2::ZERO,
            dir: Vec2::NEG_Y,
            human: i,
            kit: e.kit.clone(),
            runes: 1000,
            skills: e.skills,
        })
        .collect();
    let mut s = Server::river(&people);
    let id = (s.snapshot().actors.iter())
        .position(|a| a.kind == Body::Beast(kind))
        .unwrap();
    let mut bots = Bots::default();
    let mine: Vec<usize> = (0..all.len()).collect();
    for (i, e) in all.into_iter().enumerate() {
        let a = &mut s.stage().0[i];
        a.at = start(kind, i);
        let floor = if matches!(kind, Beast::Troll | Beast::SpiderQueen) {
            cave::FLOOR
        } else {
            0.
        };
        a.lift = WORLD.stand(a.at, floor);
        s.stage().1.fighters[i].party = 1;
        let mut brain = e.brain.unwrap();
        brain.sides(&mine, &[id]);
        bots.add(i, e.temper, seed, brain);
    }
    (s, bots, id)
}
fn watch(kind: Beast, party: &[&str], seed: u32) -> Seen {
    let (mut s, mut bots, id) = meet(kind, party, seed);
    let mine: Vec<usize> = (0..party.len()).collect();
    let whole = s.snapshot().actors[id].hp;
    let (mut seen, mut still, mut last) = (Seen::default(), 0, None);
    let (mut free, mut walks, mut woke) = (0, 0, false);
    let mut ways: VecDeque<Vec2> = VecDeque::new();
    for tick in 0..SECONDS * 60 {
        // Nobody wins, and each third of the time has its own phase.
        let share = [0.95, 0.6, 0.3][tick * 3 / (SECONDS * 60)];
        // `stage` counts as a tick too. Done each time, it would hide every other one from them.
        if tick % 6 == 0 {
            let (actors, play) = s.stage();
            actors[id].hp = whole * share;
            for &i in &mine {
                let most = play.most_health(i);
                seen.hurt += most - actors[i].hp.max(0.);
                actors[i].hp = most;
            }
        }
        let was = s.snapshot().actors[id].at;
        let mut pads = bots.pads(s.snapshot());
        // They walk up to it until it notices them. Nobody hears people who stand still.
        for &i in mine.iter().filter(|_| !woke) {
            let at = s.snapshot().actors[i].at;
            pads[i].movement = (was - at).normalize_or_zero();
        }
        s.play_step(&pads);
        let now = s.snapshot();
        let (p, f) = (&now.actors[id], &now.play.as_ref().unwrap().fighters[id]);
        let b = f.beast.as_ref().unwrap();
        let number = b.act.and_then(|a| a.number);
        seen.moves += usize::from(number.is_some() && number != last);
        last = number;
        woke |= b.doing == Doing::Fighting;
        let held = b.act.is_some() || b.place != Place::Ground || b.doing != Doing::Fighting;
        if held || f.doll.is_some() || f.frozen > 0. {
            still = 0;
            ways.clear();
            continue;
        }
        let way = p.at - was;
        free += 1;
        walks += usize::from(way.length() > 0.004);
        still = if way.length() > 0.004 { 0 } else { still + 1 };
        seen.still = seen.still.max(still);
        // What its own feet do. A spell that shoves it about is no step.
        ways.push_front(p.locomotion.normalize_or_zero());
        ways.truncate(13);
        if ways.len() == 13 && ways[0].dot(ways[6]) < -0.5 && ways[6].dot(ways[12]) < -0.5 {
            seen.shakes += 1;
            ways.clear();
        }
    }
    seen.walks = walks as f32 / free.max(1) as f32;
    seen
}
fn numbers() {
    let text = include_str!("../assets/balance.txt");
    Numbers::from(Balance::read(text).unwrap()).play_by();
    way::prepare();
}
/// The parties that the README names.
fn parties() -> [(Beast, &'static [&'static str]); 4] {
    let (s, f, h) = ("swordsman@45", "fighter@45", "healer@45");
    [
        (Beast::Troll, [s, f, f, h].to_vec().leak()),
        (Beast::Dracula, [f, f, f, h, h].to_vec().leak()),
        (Beast::SpiderQueen, [s, f, f, h, h].to_vec().leak()),
        (Beast::Dragon, [s, f, f, f, h, h].to_vec().leak()),
    ]
}
/// Among walls too it neither stands about nor trembles, and it gets at them in each phase.
#[test]
fn they_keep_on_their_feet_at_home() {
    numbers();
    for (kind, party) in parties() {
        for seed in [701, 702] {
            let seen = watch(kind, party, seed);
            println!("{kind:?} {seed}: {seen:?}");
            assert!(seen.still < 90, "{kind:?} stands about: {seen:?}");
            assert!(seen.shakes <= 2, "{kind:?} trembles: {seen:?}");
            assert!(seen.moves > 15 && seen.hurt > 200., "{kind:?}: {seen:?}");
        }
    }
}

/// Seconds in one place without a move, with somebody of the party alive, that are told.
const STANDS: usize = 20;
/// It is caught if somebody is so near, or if it is off its own floor. Else the party ran away from
/// it, and it waits at home.
const NEAR: f32 = 25.;
#[derive(Debug, Default)]
struct Fight {
    seconds: usize,
    left: f32,
    alive: usize,
    /// When, where, how high and for how many seconds it stood about, and how near a foe came.
    stood: Vec<(usize, Vec2, f32, usize, f32)>,
    /// Seconds off the ground that is open to it, and when, where and by what it got there.
    off: f32,
    left_at: Vec<(usize, Vec2, f32, &'static str)>,
}
fn whole(kind: Beast, party: &[&str], seed: u32) -> Fight {
    let (mut s, mut bots, id) = meet(kind, party, seed);
    let mine = 0..party.len();
    let health = s.snapshot().actors[id].hp;
    let (mut out, mut woke) = (Fight::default(), false);
    let (mut spot, mut since, mut told) = (Vec2::MAX, 0, false);
    let mut high = 0;
    for tick in 0..720 * 60 {
        let was = s.snapshot().actors[id].at;
        let mut pads = bots.pads(s.snapshot());
        for i in mine.clone().filter(|_| !woke) {
            let at = s.snapshot().actors[i].at;
            pads[i].movement = (was - at).normalize_or_zero();
        }
        s.play_step(&pads);
        let now = s.snapshot();
        let (p, f) = (&now.actors[id], &now.play.as_ref().unwrap().fighters[id]);
        out.seconds = tick / 60;
        out.left = p.hp.max(0.) / health;
        let near = (now.actors[mine.clone()].iter().filter(|a| a.hp > 0.))
            .map(|a| a.at.distance(p.at))
            .fold(f32::MAX, f32::min);
        if p.hp <= 0. || near == f32::MAX {
            break;
        }
        let b = f.beast.as_ref().unwrap();
        woke |= b.doing == Doing::Fighting;
        if !woke || b.act.is_some() || b.place != Place::Ground || p.at.distance(spot) > 0.5 {
            (spot, since, told) = (p.at, tick, false);
        } else if tick - since > STANDS * 60 {
            if !told {
                out.stood.push((since / 60, p.at, p.lift, 0, near));
                told = true;
            }
            let last = out.stood.last_mut().unwrap();
            (last.3, last.4) = ((tick - since) / 60, last.4.min(near));
        }
        let floor = if matches!(kind, Beast::Troll | Beast::SpiderQueen) {
            cave::FLOOR
        } else {
            0.
        };
        let up = kind == Beast::Dracula && p.lift - floor > 0.6 && f.doll.is_none();
        if up && high == 0 {
            let by = b.current().map_or("walk", |m| m.name);
            out.left_at.push((tick / 60, p.at, p.lift, by));
        }
        high = if up {
            30
        } else {
            usize::saturating_sub(high, 1)
        };
        out.off += f32::from(u8::from(up)) / 60.;
    }
    out.alive = s.snapshot().actors[mine]
        .iter()
        .filter(|a| a.hp > 0.)
        .count();
    out
}
/// Whole fights at home, in which none of the four is caught anywhere.
#[test]
#[ignore = "whole fights take some minutes"]
fn none_of_them_is_caught_at_home() {
    numbers();
    let only = std::env::var("KINDS").unwrap_or_default();
    let seeds: u32 = std::env::var("SEEDS").map_or(16, |n| n.parse().unwrap());
    let mut caught = vec![];
    for (kind, party) in parties() {
        if !only.is_empty() && !only.contains(kind.name()) {
            continue;
        }
        let next = std::sync::atomic::AtomicU32::new(701);
        let all = std::sync::Mutex::new(std::collections::BTreeMap::new());
        std::thread::scope(|scope| {
            for _ in 0..2 {
                scope.spawn(|| {
                    loop {
                        let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if seed >= 701 + seeds {
                            break;
                        }
                        let fight = whole(kind, party, seed);
                        all.lock().unwrap().insert(seed, fight);
                    }
                });
            }
        });
        for (seed, f) in all.into_inner().unwrap() {
            println!("{kind:?} {seed}: {f:?}");
            let floor = if matches!(kind, Beast::Troll | Beast::SpiderQueen) {
                cave::FLOOR
            } else {
                WORLD.stand(start(kind, 0), 0.)
            };
            // The pit of the dragon is no flat floor.
            let high = |lift: f32| kind != Beast::Dragon && lift - floor > 0.5;
            if f.stood.iter().any(|s| s.4 < NEAR || high(s.2)) {
                caught.push((kind, seed));
            }
        }
    }
    assert!(caught.is_empty(), "caught: {caught:?}");
}

/// How long somebody needs to see a boss again that is suddenly `far` metres off and out of sight.
/// Or they are the one who is taken away. It stays where it is then, and nobody dies.
fn finds(kind: Beast, name: &str, seed: u32, far: [f32; 2], taken: bool) -> Option<usize> {
    let (mut s, mut bots, id) = meet(kind, &[name], seed);
    let sees = |s: &Server| {
        let (a, q) = (&s.snapshot().actors[0], &s.snapshot().actors[id]);
        let to = q.at - a.at;
        to.x.abs() < 9.4 && to.y.abs() < 7.9 && WORLD.clear(a.at, q.at, a.lift.max(q.lift))
    };
    let mut home = s.snapshot().actors[id].at;
    let lift = s.snapshot().actors[id].lift;
    let (mut met, mut lost) = (0, None);
    for tick in 0..150 * 60 {
        let mut pads = bots.pads(s.snapshot());
        if met == 0 {
            pads[0].movement = (home - s.snapshot().actors[0].at).normalize_or_zero();
        }
        s.play_step(&pads);
        met += usize::from(sees(&s));
        if tick % 6 == 0 {
            let most = s.snapshot().play.as_ref().unwrap().most_health(0);
            let a = s.stage().0;
            (a[id].at, a[id].lift, a[0].hp) = (home, lift, most);
        }
        match lost {
            None if met > 120 => {
                let at = s.snapshot().actors[0].at;
                let hidden = (0..4000).map(|k| {
                    let out = far[0] + (far[1] - far[0]) * (k % 40) as f32 / 40.;
                    at + Vec2::from_angle((k + seed as usize * 7) as f32 * 2.4) * out
                });
                let mut hidden = hidden.filter(|p| {
                    let y = WORLD.stand(*p, lift);
                    (y - lift).abs() < 0.6 && WORLD.room(*p, y) && !WORLD.clear(*p, at, y.max(lift))
                });
                let place = hidden.next().expect("a place out of sight");
                let who = if taken { 0 } else { id };
                let a = &mut s.stage().0[who];
                (a.at, a.lift) = (place, WORLD.stand(place, lift));
                home = if taken { home } else { place };
                lost = Some(tick);
            }
            Some(then) if sees(&s) => return Some((tick - then) / 60),
            _ => {}
        }
    }
    assert!(lost.is_some(), "{kind:?}: never met");
    None
}
/// Not each time: a place to look at can lie on the other side of a wall of the cave. The way there
/// then leads so far off that it forgets where it was.
#[test]
fn whoever_loses_a_boss_finds_it_again() {
    numbers();
    let mut found = 0;
    for kind in [Beast::Troll, Beast::SpiderQueen, Beast::Dracula] {
        for name in ["swordsman@45", "fighter@45", "healer@45"] {
            let all: Vec<_> = (701..704)
                .map(|seed| finds(kind, name, seed, [14., 22.], false))
                .collect();
            println!("{kind:?} {name}: {all:?}");
            found += all.iter().flatten().count();
        }
    }
    assert!(found >= 20, "only {found} of 27");
}
/// Nobody runs home to a boss from the other end of the island.
#[test]
fn nobody_comes_back_from_far_away() {
    numbers();
    for name in ["swordsman@45", "fighter@45", "healer@45"] {
        assert_eq!(
            finds(Beast::Dragon, name, 701, [95., 110.], true),
            None,
            "{name}"
        );
    }
}
