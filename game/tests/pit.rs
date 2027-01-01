//! The dragon pit: two ways down and out, a drop from anywhere, and no place that keeps anybody.
mod fixed;
use bellward_effects::{
    bots::{Bots, Brain, Dice, Fault, Orders, Temper, View},
    link::moment::Moment,
    sim::{
        Beast, Body, Pad, Part, Server, Spell, WORLD, foot,
        items::{Loose, Thing},
        play::Action,
        start::START,
    },
    terrain::{CRATER, PIECES, Pit, TERRAIN},
};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

/// On the arena, away from the hoard and the lava.
const FLOOR: Vec2 = vec2(-223., -143.);
/// Where the trails to the pit begin: by the adit, at Ember Fort and in the east.
const FROM: [Vec2; 3] = [vec2(-218., -81.), vec2(-290., -150.5), vec2(-171., -153.)];

fn pit() -> &'static Pit {
    TERRAIN.pit.as_ref().unwrap()
}
fn put(s: &mut Server, at: Vec2) {
    let a = &mut s.stage().0[0];
    (a.at, a.lift) = (at, WORLD.stand(at, 0.));
}

/// The search for ways looks every half metre only, so an edge may lie between two of its places.
fn leaves(p: Vec2, lift: f32) -> bool {
    let near = (0..8).map(|i| p + Vec2::from_angle(i as f32 * TAU / 8.) * 0.6);
    near.chain([p]).any(|q| {
        let there = WORLD.stand(q, lift);
        foot::walkable(q) && (there - lift).abs() < 0.45 && WORLD.room(q, there)
    })
}

struct Act<F>(F);
impl<F: FnMut(&View, &mut Orders) + Send + Sync> Brain for Act<F> {
    fn think(&mut self, view: &View, orders: &mut Orders, _: &mut Dice) -> Result<(), Fault> {
        (self.0)(view, orders);
        Ok(())
    }
}
/// Walks there without a fight. Gives the places on the way, or where it ended.
fn walk(from: Vec2, to: Vec2) -> Result<Vec<Vec2>, Vec2> {
    fixed::numbers();
    let mut s = Server::village();
    put(&mut s, from);
    let mut bots = Bots::default();
    let mut told = false;
    let brain = Act(move |_: &View, o: &mut Orders| {
        if !told {
            o.go(to, 0.5, false);
            told = true;
        }
    });
    bots.add(0, Temper::default(), 1, Box::new(brain));
    let mut way = vec![];
    for _ in 0..90 * 60 {
        let pads = bots.pads(s.snapshot());
        s.play_step(pads);
        let a = &s.snapshot().actors[0];
        way.push(a.at);
        if a.at.distance(to) < 0.8 {
            return Ok(way);
        }
    }
    Err(*way.last().unwrap())
}

#[test]
fn every_trail_leads_down_and_out_again() {
    for from in FROM {
        for (a, b) in [(from, FLOOR), (FLOOR, from)] {
            let way = walk(a, b).unwrap_or_else(|at| panic!("{a} to {b} ended at {at}"));
            let long = way.len() as f32 / 60.;
            println!("{a} to {b}: {long:.0} s");
        }
    }
}

/// Up the ramp in the west, and level through the breach in the east.
#[test]
fn the_two_ways_out_are_not_the_same() {
    let highest = |to: Vec2| {
        let way = walk(FLOOR, to).unwrap();
        way.iter().map(|p| TERRAIN.hill(*p)).fold(0., f32::max)
    };
    assert!(highest(FROM[2]) < 1.);
    assert!(highest(FROM[1]) > 4.);
}

#[test]
fn nobody_climbs_the_walls_but_anybody_may_drop() {
    fixed::numbers();
    let mut dropped = 0;
    for i in 0..48 {
        let angle = i as f32 * TAU / 48.;
        let (s, out) = (pit().spoke(angle), Vec2::from_angle(angle));
        // At the lower end of the ramp one slides along the wall and walks up.
        if s.shelf < 2. || s.top - s.shelf < 2. {
            continue;
        }
        let edge = CRATER + out * (s.rim() + 1.);
        let below = CRATER + out * (s.foot - 1.2);
        // The tall groups on the rim keep one from the edge.
        let crowned = (-2..=2).any(|d| {
            let piece = (angle + d as f32 * 0.03).rem_euclid(TAU) / TAU * PIECES as f32;
            Pit::crown(1, piece as usize) > 0.
        });
        for (from, way) in [(edge, -out), (below, out)] {
            if crowned && way != out {
                continue;
            }
            if !WORLD.room(from, WORLD.stand(from, 0.)) {
                continue;
            }
            let mut world = Server::village();
            put(&mut world, from);
            let start = world.snapshot().actors[0].lift;
            for _ in 0..6 * 60 {
                let pad = Pad {
                    movement: way,
                    aim: from + way * 40.,
                    ..Pad::default()
                };
                world.play_step([pad]);
            }
            let a = world.snapshot().actors[0];
            if way == out {
                assert!(a.lift < start + 0.6, "climbed {angle}: {} {}", a.at, a.lift);
            } else {
                dropped += 1;
                assert!(a.lift < start - 1., "held {angle}: {} {}", a.at, a.lift);
                assert!(foot::walkable(a.at), "caught {angle}: {} {}", a.at, a.lift);
            }
        }
    }
    assert!(dropped > 10, "only {dropped} edges are open");
}

/// Wherever there is room to stand, one also gets away.
#[test]
fn no_place_in_it_keeps_anybody() {
    let mut caught = vec![];
    for z in -90..=90 {
        for x in -90..=90 {
            let p = CRATER + vec2(x as f32, z as f32) * 0.5;
            let lift = WORLD.stand(p, 0.);
            // With elbow room, for the search looks only every half metre.
            let free = (0..8).all(|i| {
                let q = p + Vec2::from_angle(i as f32 * TAU / 8.) * 0.45;
                WORLD.room(q, WORLD.stand(q, lift))
            });
            if free && WORLD.room(p, lift) && !foot::walkable(p) {
                caught.push(p);
            }
        }
    }
    assert!(caught.is_empty(), "{} places: {caught:?}", caught.len());
}

#[test]
fn whoever_was_saved_where_a_wall_is_now_wakes_beside_it() {
    fixed::numbers();
    let ash = Part {
        name: "Ash".into(),
        at: START,
        dir: Vec2::X,
        human: 0,
        kit: vec![],
        runes: 0,
        skills: Default::default(),
    };
    for i in 0..24 {
        let angle = i as f32 * TAU / 24.;
        let s = pit().spoke(angle);
        for far in [s.foot + 1.4, s.back() + 1.4, s.rim() + 6.] {
            let at = CRATER + Vec2::from_angle(angle) * far;
            let mut world = Server::river(std::slice::from_ref(&ash));
            // The old ground was level.
            let a = &mut world.stage().0[0];
            (a.at, a.lift) = (at, 0.);
            let save = Moment::of(world.snapshot(), &Default::default(), &Default::default());
            let mut again = save.wake(vec![ash.clone()], 1).0;
            (0..30).for_each(|_| again.play_step([Pad::default()]));
            let a = again.snapshot().actors[0];
            assert!(WORLD.room(a.at, a.lift), "{at}: {} {}", a.at, a.lift);
            assert!(leaves(a.at, a.lift), "{at}: {} {}", a.at, a.lift);
            assert!(a.at.distance(at) < 6., "{at}: {}", a.at);
            assert!(
                (a.lift - WORLD.stand(a.at, a.lift)).abs() < 0.1,
                "{at}: {} {}",
                a.at,
                a.lift
            );
        }
    }
}

#[test]
fn what_lay_there_before_can_still_be_reached() {
    fixed::numbers();
    for i in 0..24 {
        let angle = i as f32 * TAU / 24.;
        let s = pit().spoke(angle);
        for far in [s.foot + 1.4, s.back() + 1.4, s.rim() + 6.] {
            let at = CRATER + Vec2::from_angle(angle) * far;
            let mut world = Server::village();
            let play = world.stage().1;
            play.items.clear();
            play.items.push(Loose {
                thing: Thing::new(0),
                at,
                lift: 0.,
            });
            let save = Moment::of(world.snapshot(), &Default::default(), &Default::default());
            let again = save.wake(vec![], 1).0;
            let l = &again.snapshot().play.as_ref().unwrap().items[0];
            assert!(leaves(l.at, l.lift), "{at}: {} {}", l.at, l.lift);
            assert!(l.at.distance(at) < 6., "{at}: {}", l.at);
        }
    }
}

const LONG: usize = 90 * 60;
/// One who stands still and shoots at the dragon until she hurts them: what she lost in all and in
/// the second half, when she answered, and how near she came.
fn shoots(
    at: Vec2,
    action: Action,
    kit: Vec<&'static str>,
    held: usize,
) -> (f32, f32, Option<f32>, f32) {
    let mut s = Server::river(&[Part {
        name: "Ash".into(),
        at,
        dir: Vec2::X,
        human: 0,
        kit,
        runes: 0,
        skills: Default::default(),
    }]);
    s.endless(0, true);
    put(&mut s, at);
    let actors = &s.snapshot().actors;
    let dragon = Body::Beast(Beast::Dragon);
    let id = actors.iter().position(|a| a.kind == dragon).unwrap();
    let (me, whole) = (actors[0].hp, actors[id].hp);
    let (mut half, mut near) = (whole, f32::MAX);
    for t in 0..LONG {
        let (to, old) = (s.snapshot().actors[id].at, s.snapshot().actors[id].hp);
        s.play_step([Pad {
            aim: to,
            ground: to,
            power: 1,
            action: (t % 100 < held).then_some(action),
            ..Default::default()
        }]);
        let a = &s.snapshot().actors;
        if a[id].hp < old {
            near = near.min(a[id].at.distance(a[0].at));
        }
        if t == LONG / 2 {
            half = a[id].hp;
        }
        if a[0].hp < me - 0.01 {
            return (whole - a[id].hp, 0., Some(t as f32 / 60.), near);
        }
    }
    let end = s.snapshot().actors[id].hp;
    (whole - end, half - end, None, near)
}
/// High on the rim her mouth does not reach anybody. She has to take off. Two are low
/// ledges, where she first tries from the ground.
#[test]
fn the_dragon_answers_whoever_shoots_from_the_rim() {
    fixed::numbers();
    let places = [
        vec2(-223., -183.),
        vec2(-243., -179.),
        vec2(-215., -179.),
        vec2(-255., -171.),
        vec2(-203., -131.),
        vec2(-251., -127.),
        vec2(-239., -127.),
        vec2(-211., -127.),
        vec2(-227., -123.),
        vec2(-223., -123.),
        vec2(-239., -171.),
        vec2(-207., -135.),
        // Over a strip of rock.
        vec2(-203., -123.),
    ];
    let mut bad = vec![];
    std::thread::scope(|scope| {
        let parts: Vec<_> = (places.chunks(7))
            .map(|some| {
                scope.spawn(move || {
                    let one = |&p: &Vec2| (p, shoots(p, Action::Bow, vec!["C01", "D01"], 80));
                    some.iter().map(one).collect::<Vec<_>>()
                })
            })
            .collect();
        for (p, f) in parts.into_iter().flat_map(|p| p.join().unwrap()) {
            println!("{p}: {f:?}");
            if f.0 > 0. && f.2.is_none() {
                bad.push(p);
            }
        }
    });
    assert!(bad.is_empty(), "she cannot answer at {bad:?}");
}

/// Somebody who stands still in the pit or on its edge and shoots at the dragon, for 90 s.
#[test]
#[ignore = "takes many minutes"]
fn no_place_in_sight_of_the_dragon_is_safe() {
    fixed::numbers();
    let places = (-11..=11).flat_map(|z| (-11..=11).map(move |x| vec2(x as f32, z as f32) * 4.));
    let places = places.filter(|d| d.length() < 44.).map(|d| FLOOR + d);
    let stands = |p: &Vec2| foot::walkable(*p) && WORLD.room(*p, WORLD.stand(*p, 0.));
    let places: Vec<Vec2> = places.filter(stands).collect();
    let caster = ["A03", "G02", "X01", "X02", "X06"];
    for (action, kit, held) in [
        (Action::Bow, vec!["C01", "D01"], 80),
        (Action::Cast(Spell::Orb), caster.to_vec(), 60),
        (Action::Cast(Spell::Spark), caster.to_vec(), 60),
        (Action::Cast(Spell::Lance), caster.to_vec(), 60),
    ] {
        let (mut safe, mut hit, mut slow) = (0, 0, 0f32);
        std::thread::scope(|scope| {
            let parts: Vec<_> = (places.chunks(places.len().div_ceil(2)))
                .map(|some| {
                    let kit = &kit;
                    scope.spawn(move || {
                        let fights = some
                            .iter()
                            .map(|&p| (p, shoots(p, action, kit.clone(), held)));
                        fights.collect::<Vec<_>>()
                    })
                })
                .collect();
            for (p, f) in parts.into_iter().flat_map(|p| p.join().unwrap()) {
                let (hurt, late, answered, near) = f;
                let cheated = answered.is_none() && hurt > 0. && late > 0.;
                safe += usize::from(cheated);
                hit += usize::from(hurt > 0.);
                slow = slow.max(answered.unwrap_or(0.));
                if cheated {
                    println!(
                        "SAFE Dragon {action:?} {p}: hurt {hurt}, late {late}, near {near:.1}"
                    );
                }
            }
        });
        let all = places.len();
        println!(
            "SUM Dragon {action:?}: {safe} safe of {all}, hurt from {hit}, slowest {slow:.1} s"
        );
    }
}
