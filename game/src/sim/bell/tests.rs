use super::*;
use crate::{
    sim::{
        Action, Beast, Pad, Part, Server, WORLD, ails::Ail, foot, items::Pick, land::depth_at,
        start::START,
    },
    terrain::{Site, TERRAIN},
};
use std::collections::{HashSet, VecDeque};

const GATE: Vec2 = vec2(240., -25.);

fn part(at: Vec2) -> Part {
    Part {
        name: format!("At {at}"),
        at,
        dir: Vec2::Y,
        human: 0,
        kit: vec!["A01", "H01"],
        runes: 100,
        skills: Default::default(),
    }
}
/// A pupil by the pond, and somebody else in the village.
fn pair() -> Server {
    let mut s = Server::river_with(&[part(WAKE), part(START)], |_| false);
    s.stage().1.fighters[0].pupil = Some(Pupil::new(true));
    s
}
fn rest(s: &mut Server) {
    s.play_step([Pad::default(), Pad::default()]);
}
fn put(s: &mut Server, id: usize, at: Vec2) {
    let (actors, play) = s.stage();
    actors[id].at = at;
    play.fighters[id].previous_at = at;
}
fn learnt(pupil: &mut Pupil) {
    Step::ALL.into_iter().for_each(|s| pupil.note(s));
}
fn told(s: &Server, id: usize) -> Vec<Event> {
    s.snapshot().play.as_ref().unwrap().fighters[id]
        .events
        .to_vec()
}

#[test]
fn the_wall_stands_on_the_border() {
    let walls: Vec<_> = (TERRAIN.landmarks.iter())
        .filter(|l| matches!(l.site, Site::Local(i, _) if TERRAIN.models[i].name == "bell-wall"))
        .map(|l| l.at)
        .collect();
    assert!(walls.len() > 20);
    let lines = || BORDER[..10].windows(2).map(|w| (w[0], w[1]));
    for at in &walls {
        let off = lines().map(|(a, b)| {
            let t = ((at - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
            at.distance(a + (b - a) * t)
        });
        assert!(off.fold(f32::MAX, f32::min) < 0.8, "{at}");
    }
    assert!(inside(WAKE) && inside(BELL) && inside(GATE - Vec2::Y));
    assert!(!inside(GATE + Vec2::Y) && !inside(START));
}

/// From the pond over dry ground and shallow water, a step at a time.
#[test]
fn the_gate_is_the_only_way_out_on_foot() {
    const PACE: f32 = 0.5;
    let key = |p: Vec2| (p / PACE).floor().as_ivec2();
    let mut seen = HashSet::from([key(WAKE)]);
    let mut next = VecDeque::from([(WAKE, WORLD.stand(WAKE, 0.))]);
    let (mut out, mut gate) = (vec![], false);
    while let Some((from, lift)) = next.pop_front() {
        for way in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
            let cell = key(from) + way.as_ivec2();
            let to = WORLD.slide(from, (cell.as_vec2() + 0.5) * PACE, lift).0;
            if key(to) != cell || seen.contains(&cell) {
                continue;
            }
            let ground = WORLD.stand(to, lift);
            if (ground - lift).abs() > 0.7 || depth_at(to, ground) > 0.5 {
                continue;
            }
            seen.insert(cell);
            if inside(to) {
                next.push_back((to, ground));
            } else if to.distance(GATE) < 4. {
                gate = true;
            } else {
                out.push(to);
            }
        }
    }
    assert!(seen.len() > 5000, "{}", seen.len());
    assert!(gate, "nobody gets out of the gate");
    assert!(out.is_empty(), "{out:?}");
}

#[test]
fn the_border_holds_both_ways_and_lets_out_whoever_has_finished() {
    let mut s = pair();
    put(&mut s, 0, GATE - Vec2::Y * 0.02);
    put(&mut s, 1, GATE + vec2(0.9, 0.02));
    let walk = |movement| Pad {
        movement,
        ..Pad::default()
    };
    for _ in 0..60 {
        s.play_step([walk(Vec2::Y), walk(-Vec2::Y)]);
    }
    let at = |s: &Server, i: usize| s.snapshot().actors[i].at;
    assert!(
        inside(at(&s, 0)) && !inside(at(&s, 1)),
        "{} {}",
        at(&s, 0),
        at(&s, 1)
    );
    // Far away in one tick, as after a blink or through a circle.
    let (actors, play) = s.stage();
    let was = play.whereabouts(actors);
    (actors[0].at, actors[1].at) = (START, WAKE);
    play.school(&was, actors);
    assert!(inside(at(&s, 0)) && !inside(at(&s, 1)));

    s.stage().1.fighters[0].pupil = None;
    put(&mut s, 0, GATE - Vec2::Y);
    for _ in 0..90 {
        s.play_step([walk(Vec2::Y), Pad::default()]);
    }
    assert!(!inside(at(&s, 0)));
    for _ in 0..180 {
        s.play_step([walk(-Vec2::Y), Pad::default()]);
    }
    assert!(!inside(at(&s, 0)), "nobody comes back");
}

#[test]
fn nobody_is_hurt_inside_but_whoever_a_warden_finds_in_the_gate() {
    let mut s = pair();
    let play = s.stage().1;
    assert_eq!(play.hostile(1, 0, 100., 10.), 0.);
    assert_eq!(play.hostile(0, 1, 100., 10.), 0., "a pupil hurts nobody");
    play.fighters[0].pupil = None;
    assert_eq!(play.hostile(1, 0, 100., 10.), 0., "it is still inside");
    play.fighters[0].previous_at = GATE + Vec2::Y;
    assert_eq!(play.hostile(1, 0, 100., 10.), 10.);
    play.fighters[1].keeper = true;
    assert_eq!(play.hostile(1, 0, 100., 10.), 10. * WARDEN);
    assert_eq!(play.hostile(0, 1, 100., 10.), 0.);
    play.fighters[0].pupil = Some(Pupil::new(false));
    assert_eq!(play.hostile(1, 0, 100., 10.), 0.);
    let pupil = |p: &Play| p.fighters[0].pupil.unwrap();
    assert!(!pupil(play).has(Step::Hit));
    assert_eq!(play.hostile(0, 1, 100., 10.), 0.);
    assert!(pupil(play).has(Step::Hit));
    // Only the blow outside was one.
    assert_eq!([0, 1].map(|i| play.fighters[i].reputation), [0, -1]);
}

#[test]
fn a_blow_at_a_pupil_leaves_it_whole_and_a_block_counts() {
    let mut s = pair();
    put(&mut s, 1, WAKE + Vec2::X * 1.4);
    s.stage().1.fighters[1].keeper = true;
    let swing = |on: bool| Pad {
        action: on.then_some(Action::Sword),
        aim: WAKE,
        ..Pad::default()
    };
    for block in [false, true] {
        for tick in 0..90 {
            let guard = Pad {
                action: block.then_some(Action::Block),
                aim: WAKE + Vec2::X * 4.,
                ..Pad::default()
            };
            s.play_step([guard, swing((20..24).contains(&tick))]);
        }
        let play = s.snapshot().play.as_ref().unwrap();
        let has = play.fighters[0].pupil.unwrap().has(Step::Block);
        assert_eq!((s.snapshot().actors[0].hp, has), (100., block));
        assert!(!play.fighters[0].ails.has(Ail::Poison));
    }
}

#[test]
fn a_lesson_is_told_once() {
    let mut s = pair();
    s.stage().1.learnt(0, Step::Cast);
    rest(&mut s);
    assert!(told(&s, 0).contains(&Event::Lesson(Step::Cast)));
    rest(&mut s);
    assert!(!told(&s, 0).contains(&Event::Lesson(Step::Cast)));
    let old = Pupil::resumed(true, [Step::Cast]);
    assert_eq!(old.left().count(), 8);
    s.stage().1.fighters[0].pupil = Some(old);
    rest(&mut s);
    assert!(told(&s, 0).is_empty());
    for step in Step::ALL {
        assert_eq!(Step::named(step.word()), Some(step));
    }
}

#[test]
fn the_bell_rings_once_after_every_lesson() {
    let ring = Pad {
        pick: Some(Pick::Bell),
        ..Pad::default()
    };
    let pull = |s: &mut Server| {
        s.play_step([ring, Pad::default()]);
        told(s, 0)
    };
    let soul = items::index(SOUL).unwrap();
    for first in [true, false] {
        let mut s = pair();
        s.stage().1.fighters[0].pupil = Some(Pupil::new(first));
        let no = |why| Event::Refused(Refusal::Bell(why));
        assert!(pull(&mut s).contains(&no(Why::Far)));
        let at = foot::nearest(BELL + Vec2::Y * 2., |p| at_bell(p, 0.))
            .unwrap()
            .0;
        put(&mut s, 0, at);
        assert!(pull(&mut s).contains(&no(Why::Lessons)));
        learnt(s.stage().1.fighters[0].pupil.as_mut().unwrap());
        rest(&mut s);
        let souls = if first { SOULS } else { 0 };
        assert!(pull(&mut s).contains(&Event::Rang { souls }));
        let f = &s.stage().1.fighters[0];
        assert_eq!((f.pupil, f.gear.owned(soul)), (None, souls));
        assert!(pull(&mut s).contains(&no(Why::Rung)));
        assert_eq!(s.stage().1.fighters[0].gear.owned(soul), souls);
    }
}

#[test]
fn animals_know_no_border() {
    let mut s = Server::river_with(&[part(WAKE)], |b| b == Beast::Horse);
    s.stage().1.fighters[0].pupil = Some(Pupil::new(true));
    let horse = (s.snapshot().play.as_ref().unwrap().fighters.iter())
        .position(|f| f.beast.is_some())
        .unwrap();
    let play = s.stage().1;
    assert_eq!(play.hostile(horse, 0, 100., 10.), 10.);
    assert_eq!(play.hostile(0, horse, 100., 10.), 10.);
}

#[test]
fn everybody_dies_and_lands_on_their_own_side_of_the_wall() {
    // At the shore on both sides, and by the gate.
    for at in [vec2(234., -124.), vec2(236., -112.), vec2(276., -24.), GATE] {
        let s = pair();
        let play = s.snapshot().play.as_ref().unwrap();
        for learns in [false, true] {
            let actors = &s.snapshot().actors;
            let to = super::super::ghost::grave_place(at, Vec2::Y, actors, &[], &play.land, learns);
            assert_eq!(inside(to), learns, "from {at} to {to}");
            assert!(to.distance(at) < 40., "from {at} to {to}");
        }
    }
}

#[test]
fn a_pupil_can_skip_the_school_and_gets_no_soul_runes() {
    let skip = Pad {
        pick: Some(Pick::SkipSchool),
        ..Pad::default()
    };
    let soul = items::index(SOUL).unwrap();
    let mut s = pair();
    // Nobody else goes anywhere by it, nor somebody who is dead.
    s.play_step([Pad::default(), skip]);
    assert!(s.snapshot().actors[1].at.distance(START) < 0.5);
    assert!(told(&s, 1).is_empty());
    s.stage().0[0].hp = 0.;
    s.play_step([skip, Pad::default()]);
    assert!(s.stage().1.fighters[0].pupil.is_some());

    let mut s = pair();
    rest(&mut s);
    s.play_step([skip, Pad::default()]);
    for _ in 0..120 {
        rest(&mut s);
    }
    let at = s.snapshot().actors[0].at;
    assert!(at.distance(START) < 50. && !inside(at), "{at}");
    let f = &s.stage().1.fighters[0];
    assert_eq!((f.pupil, f.gear.owned(soul)), (None, 0));
    // The gate is shut for good.
    let (actors, play) = s.stage();
    let was = play.whereabouts(actors);
    actors[0].at = WAKE;
    play.school(&was, actors);
    assert!(!inside(s.snapshot().actors[0].at));
}
