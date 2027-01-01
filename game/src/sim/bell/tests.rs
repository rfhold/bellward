use super::*;
use crate::{
    sim::{
        Action, Beast, Body, Pad, Part, Server, WORLD,
        foe::FIGHTS,
        foot,
        items::{ItemIndex, Pick},
        start::START,
        teleport,
        trade::{CHESTS, Command, Op},
    },
    terrain::{Site, TERRAIN},
};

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
/// A pupil in the cradle, and somebody else in the village.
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
fn has(s: &Server, id: usize, step: Step) -> bool {
    s.snapshot().play.as_ref().unwrap().fighters[id]
        .pupil
        .is_some_and(|p| p.has(step))
}
fn me(s: &Server) -> Actor {
    s.snapshot().actors[0]
}

#[test]
fn the_wall_of_the_old_bell_is_open_at_its_gate() {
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
    assert!(inside(GATE - Vec2::Y) && !inside(GATE + Vec2::Y));
    assert!(!inside(START) && !inside(WAKE) && !inside(BELL));
    // Everybody goes in and out, a pupil from below as well.
    for learns in [false, true] {
        let mut s = pair();
        s.stage().1.fighters[1].pupil = learns.then(|| Pupil::new(false));
        put(&mut s, 1, GATE + Vec2::Y * 2.);
        for way in [-Vec2::Y, Vec2::Y] {
            for _ in 0..90 {
                let walk = Pad {
                    movement: way,
                    ..Pad::default()
                };
                s.play_step([Pad::default(), walk]);
            }
            assert_eq!(inside(s.snapshot().actors[1].at), way.y < 0.);
        }
    }
}

#[test]
fn people_cannot_hurt_each_other_on_the_island_and_in_the_old_bell() {
    let mut s = pair();
    let play = s.stage().1;
    // A second pupil beside the first.
    play.fighters[1].pupil = Some(Pupil::new(false));
    play.fighters[1].previous_at = WAKE + Vec2::X;
    assert_eq!(play.hostile(1, 0, 100., 10.), 0.);
    assert_eq!(play.hostile(0, 1, 100., 10.), 0.);
    // Below the sky a pupil is like anybody else.
    for f in &mut play.fighters[..2] {
        f.previous_at = START;
    }
    assert_eq!(play.hostile(1, 0, 100., 10.), 10.);
    // One foot behind the wall is enough.
    play.fighters[0].pupil = None;
    play.fighters[0].previous_at = GATE - Vec2::Y;
    assert_eq!(play.hostile(1, 0, 100., 10.), 0.);
    assert_eq!(play.hostile(0, 1, 100., 10.), 0.);
    play.fighters[0].previous_at = GATE + Vec2::Y;
    assert_eq!(play.hostile(1, 0, 100., 10.), 10.);
    // Teachers are out of reach everywhere.
    play.fighters[0].keeper = true;
    assert_eq!(play.hostile(1, 0, 100., 10.), 0.);
}

#[test]
fn animals_know_no_peace() {
    let mut s = Server::river_with(&[part(GATE - Vec2::Y * 3.)], |b| b == Beast::Horse);
    let horse = (s.snapshot().play.as_ref().unwrap().fighters.iter())
        .position(|f| f.beast.is_some())
        .unwrap();
    let play = s.stage().1;
    assert_eq!(play.hostile(horse, 0, 100., 10.), 10.);
    assert_eq!(play.hostile(0, horse, 100., 10.), 10.);
}

#[test]
fn nobody_dies_on_the_island() {
    let mut s = pair();
    let play = s.stage().1;
    // Its own fire and spells, with much and with little health.
    assert_eq!(play.hostile(0, 0, 100., 10.), 10.);
    assert_eq!(play.hostile(0, 0, 100., 500.), 75.);
    assert_eq!(play.hostile(0, 0, 20., 10.), 0.);
    s.stage().0[0].hp = 3.;
    rest(&mut s);
    assert_eq!(me(&s).hp, LEAST);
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
        assert_eq!((me(&s).hp, has(&s, 0, Step::Block)), (100., block));
    }
}

#[test]
fn gifts_come_once_and_fill_up_what_a_lesson_needs() {
    let mut s = pair();
    let count = |s: &Server, id: &str| {
        let f = &s.snapshot().play.as_ref().unwrap().fighters[0];
        f.gear.owned(items::index(id).unwrap())
    };
    for (place, id, n) in [("garden", "Z39", 3), ("works", "Z02", 2)] {
        assert_eq!(count(&s, id), 0);
        put(&mut s, 0, TERRAIN.piece(place).unwrap());
        rest(&mut s);
        assert_eq!(count(&s, id), n, "{id}");
        // It uses one up. The rest comes only after a while.
        let item = items::index(id).unwrap();
        let pack = &mut s.stage().1.fighters[0].gear.pack;
        pack.iter_mut().find(|t| t.item == item).unwrap().count -= 1;
        rest(&mut s);
        assert_eq!(count(&s, id), n - 1);
        for _ in 0..AGAIN {
            rest(&mut s);
        }
        assert_eq!(count(&s, id), n, "{id}");
    }
    // It wears a buckler already.
    let ring = TERRAIN.piece("ring").unwrap();
    put(&mut s, 0, ring);
    rest(&mut s);
    assert_eq!(count(&s, "H01"), 1);
    s.stage().1.fighters[0].gear.worn[items::OFF] = None;
    assert_eq!(count(&s, "H01"), 0);
    for _ in 0..AGAIN + 10 {
        rest(&mut s);
    }
    assert_eq!(count(&s, "H01"), 1);
}

#[test]
fn the_tablet_goes_into_no_chest_and_whoever_has_nothing_else_gets_something() {
    let mut s = pair();
    let [tablet, bread, hemp, rope, fire] =
        [items::ISLAND, "T40", "Z02", "U01", "R02"].map(|i| items::index(i).unwrap());
    let has = |s: &Server| -> Vec<_> {
        let f = &s.snapshot().play.as_ref().unwrap().fighters[0];
        f.gear.pack.iter().map(|t| (t.item, t.count)).collect()
    };
    let store = |s: &mut Server, slot| {
        let f = &s.snapshot().play.as_ref().unwrap().fighters[0];
        let revision = f.trade.revision;
        let op = Op::Deposit { slot, count: 1 };
        let trade = Some(Command { revision, op });
        let pad = Pad {
            trade,
            ..Pad::default()
        };
        s.play_step([pad, Pad::default()]);
        let f = &s.snapshot().play.as_ref().unwrap().fighters[0];
        (f.trade.note.clone(), f.pupil.unwrap().has(Step::Store))
    };
    let chest = *CHESTS.iter().find(|c| TERRAIN.sky(**c)).unwrap();
    let near = chest + vec2(1., 1.);
    let begin = |s: &mut Server, pack: &[ItemIndex], open: &[Step]| {
        put(s, 0, near);
        let done = Step::ALL.into_iter().filter(|s| !open.contains(s));
        let f = &mut s.stage().1.fighters[0];
        f.pupil = Some(Pupil::resumed(true, done));
        f.gear.pack = pack.iter().map(|i| Thing::new(*i)).collect();
        // A gift, and a tick later the desk knows the new pack.
        rest(s);
        rest(s);
    };
    // It is told why, keeps the tablet, and puts in the other thing.
    begin(&mut s, &[tablet, bread], &[Step::Store]);
    assert_eq!(has(&s), [(tablet, 1), (bread, 1)]);
    assert_eq!(store(&mut s, 0), ("Bound to you".into(), false));
    assert_eq!(has(&s), [(tablet, 1), (bread, 1)]);
    assert_eq!(store(&mut s, 1), ("Transferred".into(), true));
    assert_eq!(has(&s), [(tablet, 1)]);
    // With the tablet alone it gets some hemp. Marit takes that too.
    begin(&mut s, &[tablet], &[Step::Store]);
    assert_eq!(has(&s), [(tablet, 1), (hemp, 1)]);
    assert_eq!(store(&mut s, 1), ("Transferred".into(), true));
    begin(&mut s, &[tablet, bread], &[Step::Trade]);
    assert_eq!(has(&s).last(), Some(&(hemp, 1)));
    for pack in [[tablet, rope], [tablet, hemp]] {
        begin(&mut s, &pack, &[Step::Trade]);
        assert_eq!(has(&s).len(), 2);
    }
    // A tool that a lesson needs, unless it has one of that kind.
    let tools = [
        ("garden", Step::Gather, 2, "I11", "I13"),
        ("works", Step::Craft, 5, "I21", "I23"),
    ];
    for (place, step, belt, new, own) in tools {
        let [new, own] = [new, own].map(|i| items::index(i).unwrap());
        for had in [None, Some(own)] {
            s.stage().1.fighters[0].gear.belt[belt] = had;
            begin(&mut s, &[tablet], &[step]);
            put(&mut s, 0, TERRAIN.piece(place).unwrap());
            rest(&mut s);
            let gear = &s.snapshot().play.as_ref().unwrap().fighters[0].gear;
            assert_eq!(gear.belt[belt], had.or(Some(new)));
            assert_eq!(gear.owned(new), u16::from(had.is_none()));
        }
    }
    // Runes for the bowls only if it has none.
    let runes = TERRAIN.piece("runes").unwrap();
    begin(&mut s, &[tablet], &[Step::Cast]);
    put(&mut s, 0, runes);
    rest(&mut s);
    assert_eq!(has(&s), [(tablet, 1), (fire, 10)]);
    rest(&mut s);
    assert_eq!(has(&s), [(tablet, 1), (fire, 10)]);
}

#[test]
fn both_bowls_have_to_burn() {
    let mut s = pair();
    let all: Vec<_> = braziers().collect();
    assert_eq!(all.len(), 2);
    let play = s.stage().1;
    let from = all[0].midpoint(all[1]) + Vec2::Y * 5.;
    // Past them, then at the first, then through the second to something behind it.
    play.kindle(0, from, from + Vec2::Y * 6.);
    assert_eq!(play.fighters[0].pupil.unwrap().lit, 0);
    play.kindle(0, from, all[0]);
    assert_eq!(play.fighters[0].pupil.unwrap().lit, 1);
    assert!(!play.fighters[0].pupil.unwrap().has(Step::Cast));
    play.kindle(0, from, from + (all[1] - from) * 2.);
    assert!(play.fighters[0].pupil.unwrap().has(Step::Cast));
    // Below the sky any spell counts.
    play.fighters[0].pupil = Some(Pupil::new(true));
    play.kindle(0, START, START + Vec2::X);
    assert!(play.fighters[0].pupil.unwrap().has(Step::Cast));
}

#[test]
fn the_bell_rings_once_and_brings_a_pupil_down_on_its_feet() {
    let ring = Pad {
        pick: Some(Pick::Bell),
        ..Pad::default()
    };
    let pull = |s: &mut Server| {
        s.play_step([ring, Pad::default()]);
        told(s, 0)
    };
    let [soul, tablet] = [SOUL, items::ISLAND].map(|i| items::index(i).unwrap());
    for first in [true, false] {
        let mut s = pair();
        let f = &mut s.stage().1.fighters[0];
        f.pupil = Some(Pupil::new(first));
        f.gear.pack.push(Thing::new(tablet));
        let no = |why| Event::Refused(Refusal::Bell(why));
        assert!(pull(&mut s).contains(&no(Why::Far)));
        let at = foot::nearest(BELL + Vec2::Y, |p| at_bell(p, 0.)).unwrap().0;
        put(&mut s, 0, at);
        assert!(pull(&mut s).contains(&no(Why::Lessons)));
        learnt(s.stage().1.fighters[0].pupil.as_mut().unwrap());
        rest(&mut s);
        let souls = if first { SOULS } else { 0 };
        assert!(pull(&mut s).contains(&Event::Rang { souls }));
        let f = &s.stage().1.fighters[0];
        assert_eq!((f.pupil, f.gear.owned(soul)), (None, souls));
        assert_eq!(f.gear.count(tablet), 0, "nothing leads back");
        let mut ticks = 0;
        while s.stage().1.fighters[0].leap.is_some() {
            assert_eq!(me(&s).hp, 100.);
            ticks += 1;
            assert!(ticks < 600);
            rest(&mut s);
        }
        assert!((240..=360).contains(&ticks), "{ticks} ticks");
        let p = me(&s);
        assert!(!TERRAIN.sky(p.at) && p.at.distance(START) < 60., "{}", p.at);
        assert_eq!(p.lift, WORLD.stand(p.at, p.lift));
        for _ in 0..60 {
            rest(&mut s);
        }
        assert!(pull(&mut s).contains(&no(Why::Far)));
        let f = &s.stage().1.fighters[0];
        assert_eq!((f.gear.owned(soul), f.gear.count(tablet)), (souls, 0));
    }
}

/// Uses the tablet in the first pack for so many ticks. Gives why it broke, if it did.
fn travel(s: &mut Server, ticks: u32) -> Option<Event> {
    let tablet = items::index(items::ISLAND).unwrap();
    let item = Some(Pick::Travel {
        tablet,
        party: false,
    });
    for t in 0..ticks {
        let pad = Pad {
            pick: item.filter(|_| t == 0),
            ..Pad::default()
        };
        s.play_step([pad, Pad::default()]);
        let broke = |e: &Event| matches!(e, Event::TeleportBroke(..) | Event::Refused(_));
        if let Some(e) = told(s, 0).into_iter().find(broke) {
            return Some(e);
        }
    }
    None
}
#[test]
fn a_tablet_leads_back_and_the_next_jump_ends_where_it_was_used() {
    let mut s = pair();
    let away = foot::nearest(vec2(60., 20.), |_| true).unwrap();
    put(&mut s, 0, away.0);
    s.stage().0[0].lift = away.1;
    rest(&mut s);
    let tablet = items::index(items::ISLAND).unwrap();
    let count = |s: &mut Server| s.stage().1.fighters[0].gear.count(tablet);
    assert_eq!(count(&mut s), 1, "a pupil below gets it");
    rest(&mut s);
    assert_eq!(count(&mut s), 1, "and only one");
    s.stage().1.learnt(0, Step::Cast);
    let cast = s.stage().1.balance.teleport.island;
    assert_eq!(cast, 30 * 60);
    assert_eq!(travel(&mut s, cast - 60), None);
    assert!(!TERRAIN.sky(me(&s).at), "too soon");
    for _ in 0..180 {
        rest(&mut s);
    }
    assert!(TERRAIN.sky(me(&s).at) && me(&s).at.distance(WAKE) < 4.);
    assert_eq!(count(&mut s), 1, "it is not used up");
    assert!(has(&s, 0, Step::Cast), "the lessons stay");
    // Over the edge of the garden.
    put(&mut s, 0, TERRAIN.piece("garden").unwrap());
    let way = Vec2::from_angle(0.3);
    let mut t = 0;
    while TERRAIN.sky(me(&s).at) || s.stage().1.fighters[0].leap.is_some() {
        let run = Pad {
            movement: if TERRAIN.sky(me(&s).at) {
                way
            } else {
                Vec2::ZERO
            },
            sprint: true,
            ..Pad::default()
        };
        s.play_step([run, Pad::default()]);
        t += 1;
        assert!(t < 1500, "{}", me(&s).at);
    }
    assert!(me(&s).at.distance(away.0) < 1.5, "{} {}", me(&s).at, away.0);
    assert!(s.stage().1.fighters[0].back.is_none());
}

#[test]
fn the_tablet_breaks_when_its_owner_moves_and_is_dark_for_everybody_else() {
    let mut s = pair();
    put(&mut s, 0, START);
    rest(&mut s);
    assert_eq!(travel(&mut s, 300), None);
    let walk = Pad {
        movement: Vec2::X,
        ..Pad::default()
    };
    s.play_step([walk, Pad::default()]);
    let to = teleport::island();
    let why = teleport::Why::Moved;
    assert!(told(&s, 0).contains(&Event::TeleportBroke(to, why)));
    // Whoever has learnt it all has no use for it, and nobody dies with it in the grave.
    s.stage().1.fighters[0].pupil = None;
    for _ in 0..30 {
        rest(&mut s);
    }
    assert!(travel(&mut s, 5).is_some());
}

#[test]
fn the_skeleton_fights_its_own_pupil_and_nobody_else() {
    let mut s = Server::open_to(&[part(WAKE), part(START)], 8);
    s.stage().1.fighters[0].pupil = Some(Pupil::new(true));
    let ring = TERRAIN.piece("ring").unwrap();
    put(&mut s, 0, ring + vec2(3., 1.));
    put(&mut s, 1, ring + vec2(3., -2.));
    // The second has beaten its own before.
    s.stage().1.fighters[1].pupil = Some(Pupil::resumed(false, [Step::Hit]));
    rest(&mut s);
    let foe = |s: &Server| {
        let f = &s.snapshot().play.as_ref().unwrap().fighters;
        f.iter().position(|f| f.trial.is_some())
    };
    for _ in 0..300 {
        rest(&mut s);
    }
    assert_eq!(foe(&s), None, "not before block and roll");
    let play = s.stage().1;
    play.learnt(0, Step::Block);
    play.learnt(0, Step::Roll);
    for _ in 0..200 {
        rest(&mut s);
    }
    let id = foe(&s).expect("nobody came");
    assert_eq!(s.snapshot().actors[id].kind, Body::Beast(Beast::Skeleton));
    // It strikes, but never takes the last quarter, however long the pupil stands there.
    let mut least = 100f32;
    for _ in 0..3600 {
        rest(&mut s);
        least = least.min(me(&s).hp);
    }
    println!("least {least}");
    assert!((LEAST..95.).contains(&least), "{least}");
    assert_eq!(s.snapshot().actors[1].hp, 100.);
    // Its blows push nobody over the edge.
    assert!(me(&s).at.distance(ring) < FIGHTS + 1., "{}", me(&s).at);
    let play = s.stage().1;
    assert_eq!(play.hostile(1, id, 45., 10.), 0., "only its own pupil");
    assert_eq!(play.hostile(id, 1, 100., 10.), 0.);
    let own = play.hostile(0, id, 45., 10.);
    assert!(own > 0.);
    // It falls, that was the lesson, and its place in the list is free again.
    s.stage().0[id].hp = 0.;
    rest(&mut s);
    assert!(has(&s, 0, Step::Hit));
    for _ in 0..600 {
        rest(&mut s);
    }
    assert_eq!(foe(&s), None);
    assert!(s.stage().1.items.is_empty() || s.stage().1.items.iter().all(|i| !TERRAIN.sky(i.at)));
}

#[test]
fn whoever_dies_keeps_the_tablet_and_lies_on_their_own_side_of_the_sky() {
    let s = pair();
    let play = s.snapshot().play.as_ref().unwrap();
    for at in [GATE, vec2(234., -124.), START, WAKE] {
        let actors = &s.snapshot().actors;
        let to = super::super::ghost::grave_place(at, Vec2::Y, actors, &[], &play.land);
        assert_eq!(TERRAIN.sky(to), TERRAIN.sky(at), "from {at} to {to}");
        assert!(to.distance(at) < 40., "from {at} to {to}");
    }
    let mut s = pair();
    put(&mut s, 0, START + Vec2::X * 6.);
    rest(&mut s);
    let tablet = items::index(items::ISLAND).unwrap();
    s.stage().0[0].hp = 0.;
    for _ in 0..30 {
        rest(&mut s);
    }
    let play = s.stage().1;
    assert!(play.graves.iter().all(|g| g.gear.count(tablet) == 0));
    assert!(play.items.iter().all(|i| i.thing.item != tablet));
}

fn shipped() -> crate::sim::Numbers {
    let text = include_str!("../../../assets/balance.txt");
    crate::sim::Balance::read(text).unwrap().into()
}
/// A pupil tries to make goods of what is lent to it: by dropping, storing, trading, making something
/// else and going down, round after round. Only its own piece of hemp ever leaves its hands.
#[test]
fn nobody_gains_by_what_the_lessons_lend() {
    let index = |id| items::index(id).unwrap();
    let goods = ["Z39", "Z02", "U01", "H01", "I11", "I21", "R02"].map(index);
    let [_, hemp, rope, ..] = goods;
    const OWN: [u16; 7] = [0, 1, 0, 0, 0, 0, 0];
    let chest = *CHESTS.iter().find(|c| TERRAIN.sky(**c)).unwrap() + vec2(1., 1.);
    let fighter = |s: &Server, id: usize| s.snapshot().play.as_ref().unwrap().fighters[id].clone();
    let say = |s: &mut Server, id: usize, op: Op| {
        let revision = fighter(s, id).trade.revision;
        let mut pads = [Pad::default(), Pad::default()];
        pads[id].trade = Some(Command { revision, op });
        s.play_step(pads);
        fighter(s, id).trade.note
    };
    let holds = |s: &Server| goods.map(|i| fighter(s, 0).gear.owned(i));
    // On the ground, in chests and with the other one.
    let away = |s: &Server| {
        let play = s.snapshot().play.as_ref().unwrap();
        let chests = play.fighters.iter().flat_map(|f| &f.trade.chest);
        let all: Vec<_> = (play.items.iter().map(|l| &l.thing))
            .chain(chests)
            .collect();
        goods.map(|i| {
            let there = all.iter().filter(|t| t.item == i);
            there.map(|t| t.count).sum::<u16>() + fighter(s, 1).gear.owned(i)
        })
    };
    let sum = |a: [u16; 7], b: [u16; 7]| std::array::from_fn(|i| a[i] + b[i]);
    let mut s = pair();
    let (_, play) = s.stage();
    for f in &mut play.fighters {
        f.gear = Gear::default();
    }
    play.items.clear();
    play.balance = shipped();
    play.fighters[0].pupil = Some(Pupil::new(true));
    play.fighters[0].gear.pack.push(Thing::new(hemp));
    for round in 0..6 {
        if round == 3 {
            // From now on hemp is lent for trading and no longer for the rope.
            s.stage().1.learnt(0, Step::Craft);
        }
        if round >= 3 {
            // Whoever has some of their own is lent none for that, so it gets its own only later.
            s.stage().1.fighters[0].gear.pack.clear();
        }
        for yard in ["garden", "works", "ring", "runes"] {
            put(&mut s, 0, TERRAIN.piece(yard).unwrap());
            rest(&mut s);
            rest(&mut s);
        }
        if round >= 3 {
            (s.stage().1.fighters[0].gear.pack).push(Thing::new(hemp));
        }
        let all = holds(&s);
        let of_hemp = if round < 3 { 3 } else { 2 };
        let needle = u16::from(round < 3);
        assert_eq!(all, [3, of_hemp, 0, 1, 1, needle, 10], "round {round}");
        // To the ground, from every place.
        let mut picks = vec![
            Pick::DropRunes(1),
            Pick::DropSomeRunes {
                element: 1,
                count: 1,
            },
        ];
        picks.extend(
            (0..8)
                .rev()
                .flat_map(|i| [Pick::DropPack(i), Pick::DropStack(i)]),
        );
        picks.extend((0..items::BELT.len()).map(Pick::DropBelt));
        picks.extend((0..12).map(Pick::DropWorn));
        for pick in picks {
            for drop in [false, true] {
                let pad = Pad {
                    pick: Some(pick),
                    drop,
                    ..Pad::default()
                };
                s.play_step([pad, Pad::default()]);
            }
        }
        assert_eq!(away(&s), OWN, "on the ground");
        assert_eq!(sum(holds(&s), away(&s)), all);
        // It takes its own piece back.
        let (_, play) = s.stage();
        play.items.clear();
        play.fighters[0].gear.pack.push(Thing::new(hemp));
        // To another pupil.
        put(&mut s, 0, chest);
        put(&mut s, 1, chest + vec2(1.2, 0.));
        rest(&mut s);
        rest(&mut s);
        let life = fighter(&s, 1).life;
        say(&mut s, 0, Op::Invite { who: 1, life });
        say(&mut s, 1, Op::Accept);
        let pack = fighter(&s, 0).gear.pack;
        let notes: Vec<_> = (pack.iter().enumerate())
            .map(|(slot, t)| {
                let count = t.count;
                say(&mut s, 0, Op::Offer { slot, count })
            })
            .collect();
        let deal = fighter(&s, 0).trade.deal.unwrap();
        assert!(deal.active);
        let offer: Vec<_> = (deal.mine.offer.iter())
            .map(|(_, t)| (t.item, t.count))
            .collect();
        assert_eq!(offer, [(hemp, 1)], "{notes:?}");
        assert!(notes.iter().any(|n| n == "Lent to you for a lesson"));
        say(&mut s, 0, Op::Cancel);
        put(&mut s, 1, START);
        // Into the chest.
        for (slot, t) in pack.iter().enumerate().rev() {
            let count = t.count;
            say(&mut s, 0, Op::Deposit { slot, count });
        }
        assert_eq!(away(&s), OWN, "in the chest");
        assert_eq!(sum(holds(&s), away(&s)), all);
        say(&mut s, 0, Op::Withdraw { slot: 0, count: 1 });
        // Hemp that is lent for trading is none for a rope.
        let play = s.snapshot().play.as_ref().unwrap();
        let recipe = play.balance.recipe(rope).unwrap();
        assert_eq!(play.fighters[0].missing(recipe).is_none(), round < 3);
        // Down over the edge, or by some other way.
        if round % 2 == 0 {
            put(&mut s, 0, vec2(306., -440.));
            rest(&mut s);
            assert!(fighter(&s, 0).leap.is_some());
            while fighter(&s, 0).leap.is_some() {
                rest(&mut s);
            }
        } else {
            put(&mut s, 0, START);
            rest(&mut s);
        }
        assert!(!TERRAIN.sky(me(&s).at));
        assert_eq!((holds(&s), away(&s)), (OWN, [0; 7]), "round {round}");
    }
    // Whoever finishes the lesson keeps what was lent for it, once.
    for _ in 0..3 {
        put(&mut s, 0, TERRAIN.piece("runes").unwrap());
        rest(&mut s);
        s.stage().1.learnt(0, Step::Cast);
        put(&mut s, 0, START);
        rest(&mut s);
        assert_eq!(holds(&s), [0, 1, 0, 0, 0, 0, 10]);
    }
}
