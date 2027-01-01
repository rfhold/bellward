//! The party that the README names for Dracula meets him in his own hall, with the numbers of the
//! game, and he comes back into it after his death.
use bellward_effects::{
    bots::{
        Bots,
        arena::{Entrant, Outcome, Score},
        way,
    },
    build::{CELL, Place, TOWN},
    sim::{
        Actor, Balance, Body, Numbers, Pad, Part, Server, WORLD,
        ails::Ail,
        beasts::{Beast, Doing, HERDS},
        foot,
    },
};
use glam::{Vec2, vec2};
use std::{collections::BTreeMap, sync::Once};

const PARTY: [&str; 5] = [
    "fighter@45",
    "fighter@45",
    "fighter@45",
    "healer@45",
    "healer@45",
];
const LONGEST: usize = 720;
/// Seconds without getting on that count as caught. The steering of the scripts wavers between two
/// ways round a pillar or a person for up to 9 seconds, at places where anybody can walk off:
/// `nobody_is_caught_where_the_scripts_turned`.
const STUCK: usize = 15;

fn house() -> &'static Place {
    TOWN.iter().find(|p| p.label == "mansion").unwrap()
}
fn cell(x: f32, z: f32) -> Vec2 {
    house().site.to_world(vec2(x, z) * CELL)
}
/// The numbers of the game, except that he stays away for one minute only.
fn numbers() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let text = include_str!("../assets/balance.txt");
        let row = (text.lines())
            .find(|l| l.starts_with("Dracula") && l.matches('|').count() == 2)
            .unwrap();
        let (all, _) = row.rsplit_once('|').unwrap();
        let text = text.replace(row, &format!("{all}| 1"));
        Numbers::from(Balance::read(&text).unwrap()).play_by();
    });
}
fn master(a: &Actor) -> bool {
    a.kind == Body::Beast(Beast::Dracula)
}

#[derive(Debug)]
struct Seen {
    out: Outcome,
    /// His health at the end, as a share.
    left: f32,
    moves: BTreeMap<&'static str, usize>,
    /// Who wanted to walk and did not get on for so long: who, when and where in the plan.
    stuck: Vec<(usize, usize, Vec2)>,
    /// The longest time he neither moved nor did anything while his nearest foe was out of reach.
    idle: f32,
    /// The share of the time he was in the great hall, and in the house.
    hall: f32,
    home: f32,
    /// Seconds he was above the ground floor, and where he left it.
    up: f32,
    left_at: Vec<(usize, Vec2, &'static str)>,
    /// When, where, how high and for how many seconds he stood in one place without a move, and how
    /// near somebody alive came.
    stands: Vec<(usize, Vec2, f32, usize, f32)>,
}
/// Seconds of that which are told.
const STANDS: usize = 20;
impl Seen {
    /// Whether he could not get away. Else the party ran from him, and he waits at home.
    fn caught(&self) -> bool {
        self.stands.iter().any(|s| s.2 > 0.5 || s.4 < 25.)
    }
}
fn fight(seed: u32) -> Seen {
    let entrants = PARTY.map(|name| Entrant::named(name, 1).unwrap());
    let people: Vec<Part> = (entrants.iter().enumerate())
        .map(|(i, e)| Part {
            name: format!("Ash {i}"),
            at: cell(6., 12.4),
            dir: Vec2::NEG_Y,
            human: i,
            kit: e.kit.clone(),
            runes: 1000,
            skills: e.skills,
        })
        .collect();
    let mut s = Server::river(&people);
    let id = s.snapshot().actors.iter().position(master).unwrap();
    let mut bots = Bots::default();
    let mine: Vec<usize> = (0..PARTY.len()).collect();
    for (i, e) in entrants.into_iter().enumerate() {
        let a = &mut s.stage().0[i];
        a.at = cell(4.9 + 0.75 * i as f32, 12.2);
        a.lift = WORLD.stand(a.at, 0.);
        assert!(WORLD.room(a.at, a.lift), "{i}");
        s.stage().1.fighters[i].party = 1;
        let mut brain = e.brain.unwrap();
        brain.sides(&mine, &[id]);
        bots.add(i, e.temper, seed, brain);
    }
    let mut sides = vec![0; id + 1];
    sides[..PARTY.len()].fill(1);
    sides[id] = 2;
    let whole = s.snapshot().actors[id].hp;
    let mut score = Score::new(&sides);
    let start = s.snapshot().tick;
    let (mut moves, mut stuck) = (BTreeMap::new(), vec![]);
    let (mut last, mut still, mut idle) = (None, 0, 0);
    let (mut hall, mut home, mut ticks) = (0, 0, 0);
    let (mut up, mut was_low, mut left_at) = (0, true, vec![]);
    let mut stood = [(Vec2::ZERO, 0); 5];
    let mut was = s.snapshot().actors[id].at;
    let (mut spot, mut since, mut woke, mut stands) = (was, 0, false, vec![]);
    let plan = |p: Vec2| house().site.to_plan(p) / CELL;
    while ticks < LONGEST * 60 {
        let pads = bots.pads(s.snapshot());
        let wants: Vec<bool> = mine
            .iter()
            .map(|&i| pads[i].movement.length() > 0.3)
            .collect();
        s.play_step(&pads);
        score.count(&s, start);
        ticks += 1;
        let now = s.snapshot();
        let play = now.play.as_ref().unwrap();
        for &i in &mine {
            let (p, f) = (&now.actors[i], &play.fighters[i]);
            let free = p.hp > 0. && f.doll.is_none() && !f.ails.has(Ail::Hold) && wants[i];
            if !free || p.at.distance(stood[i].0) > 0.5 {
                stood[i] = (p.at, ticks);
            } else if ticks - stood[i].1 == STUCK * 60 {
                stuck.push((i, ticks / 60, plan(p.at)));
            }
        }
        let him = &now.actors[id];
        if him.hp <= 0. || mine.iter().all(|&i| now.actors[i].hp <= 0.) {
            break;
        }
        let act = play.fighters[id].beast.as_ref().unwrap().act.as_ref();
        let number = act.and_then(|a| a.number);
        if let Some(n) = number.filter(|_| number != last) {
            *moves.entry(Beast::Dracula.row().moves[n].name).or_default() += 1;
        }
        last = number;
        let near = (mine.iter().map(|&i| &now.actors[i]).filter(|a| a.hp > 0.))
            .map(|a| a.at.distance(him.at))
            .fold(f32::MAX, f32::min);
        still = if act.is_none() && near > 3. && him.at.distance(was) < 0.003 {
            still + 1
        } else {
            0
        };
        idle = idle.max(still);
        // He sleeps until they come.
        woke |= number.is_some();
        if !woke || act.is_some() || him.at.distance(spot) > 0.5 {
            (spot, since) = (him.at, ticks);
        } else if ticks - since == STANDS * 60 {
            stands.push((since / 60, plan(him.at), him.lift, STANDS, near));
        } else if ticks - since > STANDS * 60 {
            let last: &mut (_, _, _, usize, f32) = stands.last_mut().unwrap();
            (last.3, last.4) = ((ticks - since) / 60, last.4.min(near));
        }
        was = him.at;
        let p = plan(him.at);
        if him.lift > 1. {
            if up == 0 || was_low {
                let by = number.map_or("walk", |n| Beast::Dracula.row().moves[n].name);
                left_at.push((ticks / 60, p, by));
            }
            up += 1;
        }
        was_low = him.lift <= 1.;
        hall += usize::from(p.x > 4. && p.x < 15. && p.y > 4. && p.y < 13.);
        home += usize::from(house().inside(him.at, 0));
    }
    let left = s.snapshot().actors[id].hp.max(0.) / whole;
    Seen {
        out: score.end(&s, start),
        left,
        moves,
        stuck,
        idle: idle as f32 / 60.,
        hall: hall as f32 / ticks as f32,
        home: home as f32 / ticks as f32,
        up: up as f32 / 60.,
        left_at,
        stands,
    }
}

#[test]
#[ignore = "sixteen whole fights take some minutes"]
fn a_party_of_his_level_beats_him_in_his_hall() {
    numbers();
    way::prepare();
    let seeds: Vec<u32> = (701..717).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let all = std::sync::Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| {
                while let Some(&seed) =
                    seeds.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    let seen = fight(seed);
                    all.lock().unwrap().insert(seed, seen);
                }
            });
        }
    });
    let all = all.into_inner().unwrap();
    let mut moves: BTreeMap<&str, usize> = BTreeMap::new();
    for (seed, s) in &all {
        let people = &s.out.people[..PARTY.len()];
        let falls = s.out.deaths.iter().filter(|d| d.who < PARTY.len()).count();
        let sum = |f: &dyn Fn(&bellward_effects::bots::arena::Tally) -> f32| -> f32 {
            people.iter().map(f).sum()
        };
        println!(
            "FIGHT {seed}: {:.0} s, his health {:.2}, {} of 5 stand, {falls} falls, damage {:.0}, healed {:.0}, \
             idle {:.1} s, hall {:.2}, house {:.2}, up {:.1} s {:?}, stands {:?}, stuck {:?}, {:?}",
            s.out.seconds,
            s.left,
            people.iter().filter(|p| p.health > 0.).count(),
            sum(&|p| p.damage),
            sum(&|p| p.healed + p.own),
            s.idle,
            s.hall,
            s.home,
            s.up,
            s.left_at,
            s.stands,
            s.stuck,
            s.moves
        );
        for (name, n) in &s.moves {
            *moves.entry(name).or_default() += n;
        }
    }
    let mut won: Vec<f32> = (all.values().filter(|s| s.left == 0.))
        .map(|s| s.out.seconds)
        .collect();
    won.sort_by(f32::total_cmp);
    println!("WON {} of {}, seconds {won:.0?}", won.len(), all.len());
    println!("MOVES {moves:?}");
    let never: Vec<_> = (Beast::Dracula.row().moves.iter())
        .filter(|m| !moves.contains_key(m.name))
        .map(|m| m.name)
        .collect();
    assert!(never.is_empty(), "he never used {never:?}");
    assert!(all.values().all(|s| s.stuck.is_empty()), "somebody stuck");
    let caught: Vec<_> = all.iter().filter(|(_, s)| s.caught()).collect();
    assert!(caught.is_empty(), "he is caught: {caught:?}");
}

/// Blows push whoever stands still to drink, a little each time, up the stairs beside his hall. He
/// comes down by himself, from there and from the floor above, and fights on.
#[test]
fn he_comes_down_from_his_stairs() {
    numbers();
    let foot = vec2(-555.9, -210.2);
    // Where a party left him standing, and the gallery.
    let places = [
        (foot, 0.1, true, 6),
        (vec2(-557.8, -212.), 2.2, false, 6),
        (vec2(-560.58, -221.37), 3.1, false, 20),
    ];
    let mut wrong = vec![];
    for (at, lift, pushed, seconds) in places {
        for foe in [vec2(-552., -222.), vec2(-553.4, -213.)] {
            let e = Entrant::named("fighter@45", 1).unwrap();
            let mut s = Server::river(&[Part {
                name: "Ash".into(),
                at: vec2(-552., -222.),
                dir: Vec2::NEG_Y,
                human: 0,
                kit: e.kit.clone(),
                runes: 0,
                skills: e.skills,
            }]);
            let id = s.snapshot().actors.iter().position(master).unwrap();
            let fights = |s: &Server| {
                let f = &s.snapshot().play.as_ref().unwrap().fighters[id];
                f.beast.as_ref().unwrap().doing == Doing::Fighting
            };
            for t in 0..60 * 20 {
                if t % 6 == 0 {
                    s.stage().0[0].hp = 122.;
                }
                if fights(&s) {
                    break;
                }
                let way = s.snapshot().actors[id].at - s.snapshot().actors[0].at;
                s.play_step([Pad {
                    movement: way.normalize_or_zero(),
                    ..Pad::default()
                }]);
            }
            assert!(fights(&s), "he sleeps");
            let (actors, _) = s.stage();
            (actors[id].at, actors[id].lift) = (at, WORLD.stand(at, lift));
            (actors[0].at, actors[0].lift) = (foe, WORLD.stand(foe, 0.));
            // Somebody tired stands before him, so he drinks, and the others hit him meanwhile.
            let mut t = 0;
            while pushed && s.snapshot().actors[id].lift < 1.9 {
                t += 1;
                assert!(t < 60 * 60, "he does not get up there");
                let f = &s.snapshot().play.as_ref().unwrap().fighters[id];
                let now = f.beast.as_ref().unwrap().current();
                let drinks = now.is_some_and(|m| m.name == "drink");
                let (actors, play) = s.stage();
                actors[0].hp = 122.;
                if drinks && t % 8 == 0 {
                    actors[id].velocity = if actors[id].lift < 0.9 {
                        vec2(-3.4, 0.)
                    } else {
                        vec2(-2., -2.8)
                    };
                } else if !drinks {
                    (actors[id].at, actors[id].lift) = (at, WORLD.stand(at, lift));
                    (actors[0].at, play.fighters[0].stamina) = (at + vec2(0.9, 1.3), 0.);
                }
                s.play_step([Pad::default()]);
            }
            s.stage().0[0].at = foe;
            let up = s.snapshot().actors[id].lift;
            let (mut down, mut hurt) = (None, None);
            for t in 0..60 * (seconds + 20) {
                if t % 6 == 0 {
                    let a = &mut s.stage().0[0];
                    hurt = hurt.or((a.hp < 122. && down.is_some()).then_some(t));
                    a.hp = 122.;
                }
                s.play_step([Pad::default()]);
                if s.snapshot().actors[id].lift < 0.5 {
                    down = down.or(Some(t));
                }
            }
            println!("from {at} {up:.1} m up, foe {foe}: down {down:?}, hurts {hurt:?}");
            assert!(up > 0.9);
            if down.is_none_or(|t| t > 60 * seconds) || hurt.is_none() {
                wrong.push((at, foe, down, hurt));
            }
        }
    }
    assert!(wrong.is_empty(), "he stays up there: {wrong:?}");
}

#[test]
fn he_comes_back_into_his_hall() {
    numbers();
    let mut s = Server::river(&[Part {
        name: "Ash".into(),
        at: cell(13.6, 11.8),
        dir: Vec2::NEG_Y,
        human: 0,
        kit: vec![],
        runes: 0,
        skills: Default::default(),
    }]);
    let id = s.snapshot().actors.iter().position(master).unwrap();
    s.stage().0[id].hp = 0.;
    let home = HERDS.iter().find(|h| h.kind == Beast::Dracula).unwrap();
    let mut gone = false;
    let back = (0..60 * 60 * 5).find(|_| {
        // Whoever waits in his hall must not die of him.
        s.stage().0[0].hp = 100.;
        s.play_step([Pad::default()]);
        let a = &s.snapshot().actors[id];
        gone |= a.kind == Body::Gone;
        gone && master(a) && a.hp > 0.
    });
    let a = &s.snapshot().actors[id];
    println!("back after {back:?} ticks at {}", a.at);
    assert!(back.is_some_and(|t| t > 60 * 45), "{back:?}");
    assert!(
        house().inside(a.at, 0) && a.lift < 0.5,
        "{} {}",
        a.at,
        a.lift
    );
    assert!(a.at.distance(home.at) < 15.);
    assert!(foot::walkable(a.at) && WORLD.room(a.at, a.lift));
}

/// Where scripts turned on the spot in the fights: a person who walks one way gets off there.
#[test]
fn nobody_is_caught_where_the_scripts_turned() {
    let spots = [
        (4.62, 15.12, 1.57),
        (7.60, 4.14, 0.1),
        (4.66, 15.10, 1.60),
        (5.30, 12.70, 0.1),
        (11.84, 10.55, 0.1),
        (12.12, 5.54, 0.1),
        (4.49, 15.09, 1.62),
    ];
    for (x, z, lift) in spots {
        let mut open = 0;
        let mut far = vec![];
        for k in 0..16 {
            let way = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 16.);
            let mut s = Server::river(&[Part {
                name: "Ash".into(),
                at: cell(6., 12.4),
                dir: way,
                human: 0,
                kit: vec![],
                runes: 0,
                skills: Default::default(),
            }]);
            let id = s.snapshot().actors.iter().position(master).unwrap();
            s.stage().0[id].at = cell(-60., 9.);
            let from = cell(x, z);
            s.stage().0[0].at = from;
            s.stage().0[0].lift = WORLD.stand(from, lift);
            for _ in 0..60 {
                s.play_step([Pad {
                    movement: way,
                    aim: from + way * 9.,
                    ..Pad::default()
                }]);
            }
            let d = s.snapshot().actors[0].at.distance(from);
            open += usize::from(d > 1.5);
            far.push(d);
        }
        println!("OFF {x},{z}: {open} of 16 ways, metres in a second {far:.1?}");
        assert!(open >= 5, "{x},{z}: {far:.1?}");
    }
}
