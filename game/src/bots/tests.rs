use super::{
    arena::{Entrant, fight, stage},
    brains::Fighter,
    *,
};
use crate::sim::{
    Action, Kind, Part, Server,
    Spell::{self, *},
};
use glam::{Vec2, vec2};
use std::sync::{Arc, Mutex};

/// A brain made of one function.
struct Act<F>(F);
impl<F: FnMut(&View, &mut Orders) + Send + Sync> Brain for Act<F> {
    fn think(&mut self, view: &View, orders: &mut Orders, _: &mut Dice) -> Result<(), Fault> {
        (self.0)(view, orders);
        Ok(())
    }
}
fn part(at: Vec2, team: u8, kit: &[&'static str]) -> Part {
    Part {
        name: String::new(),
        at,
        dir: Vec2::X,
        team,
        human: 0,
        kit: kit.to_vec(),
        runes: 50,
    }
}
/// Two characters on open grass, the first one with these orders.
fn pair(gap: f32, kit: &[&'static str], first: Orders) -> (Server, Bots) {
    let at = vec2(-4., 9.);
    let server = Server::crowd(1, &[part(at, 1, kit), part(at + Vec2::X * gap, 2, &[])]);
    let mut bots = Bots::default();
    let mut first = Some(first);
    let brain = Act(move |_: &View, orders: &mut Orders| {
        if let Some(first) = first.take() {
            *orders = first;
        }
    });
    bots.add(0, Temper::default(), 1, Box::new(brain));
    (server, bots)
}
fn run(server: &mut Server, bots: &mut Bots, ticks: u32, mut see: impl FnMut(&Server)) {
    for _ in 0..ticks {
        let pads = bots.pads(server.snapshot());
        server.play_step(pads);
        see(server);
    }
}
fn orders(change: impl FnOnce(&mut Orders)) -> Orders {
    let mut orders = Orders::default();
    change(&mut orders);
    orders
}
fn fighter(s: &Server, id: usize) -> &crate::sim::Fighter {
    &s.snapshot().play.as_ref().unwrap().fighters[id]
}

#[test]
fn six_characters_cast_at_once() {
    let people: Vec<_> = (0..6)
        .map(|i| part(vec2(-6. + 2.4 * i as f32, 9.), i + 1, &[]))
        .collect();
    let mut server = Server::crowd(1, &people);
    let spells = [Beam, Fire, Ice, Chain, Orb, Shield];
    let mut seen = [false; 6];
    for _ in 0..90 {
        let pads: Vec<_> = (0..6)
            .map(|i| Pad {
                aim: people[i].at + Vec2::Y * 6.,
                ground: people[i].at + Vec2::Y * 6.,
                action: Some(Action::Cast(spells[i])),
                ..Pad::default()
            })
            .collect();
        server.play_step(&pads);
        for v in &server.snapshot().effects {
            seen[v.owner] = true;
        }
    }
    for (i, spell) in spells.into_iter().enumerate() {
        let hand = fighter(&server, i).gesture;
        assert_eq!(hand.action, Some(Action::Cast(spell)), "{i}");
        assert!(
            fighter(&server, i).gear.runes()[spell.element()] < 50,
            "{i}"
        );
    }
    assert!(seen.iter().filter(|s| **s).count() >= 5, "{seen:?}");
}
#[test]
fn the_twelfth_character_can_fall() {
    let people: Vec<_> = (0..12)
        .map(|i| part(vec2(-8. + 1.4 * i as f32, 9.), 1, &[]))
        .collect();
    let mut server = Server::crowd(1, &people);
    server.stage().0[11].hp = 0.;
    for _ in 0..30 {
        server.play_step([Pad::default(); 12]);
    }
    assert!(fighter(&server, 11).doll.is_some());
}
#[test]
fn a_missing_pad_stands_still() {
    let mut server = Server::crowd(
        1,
        &[part(vec2(-4., 9.), 1, &[]), part(vec2(0., 9.), 2, &[])],
    );
    let walk = Pad {
        movement: Vec2::Y,
        aim: vec2(0., 20.),
        ..Pad::default()
    };
    for _ in 0..40 {
        server.play_step([walk, walk]);
    }
    let was = server.snapshot().actors[1].at;
    for _ in 0..60 {
        server.play_step([walk]);
    }
    let actors = &server.snapshot().actors;
    assert!(actors[1].at.distance(was) < 0.8);
    assert!(actors[1].velocity.length() < 0.05);
    assert!(actors[0].at.y > 13.);
}

#[test]
fn senses_are_late() {
    for reaction in [0.1, 0.2, 0.4] {
        let mut server = Server::crowd(
            1,
            &[part(vec2(-4., 9.), 1, &[]), part(vec2(1., 9.), 2, &[])],
        );
        let noticed = Arc::new(Mutex::new((None, None)));
        let note = noticed.clone();
        let brain = Act(move |view: &View, _: &mut Orders| {
            let mut note = note.lock().unwrap();
            if view.others[0].doing.is_some() {
                note.0.get_or_insert(view.time);
            }
            if view
                .events
                .iter()
                .any(|e| matches!(e, Event::CastAtMe { by: 1, .. }))
            {
                note.1.get_or_insert(view.time);
            }
        });
        let mut bots = Bots::default();
        let temper = Temper {
            reaction,
            think: 0.,
            ..Temper::default()
        };
        bots.add(0, temper, 1, Box::new(brain));
        let mut began = None;
        for t in 0..90 {
            let s = server.snapshot();
            if fighter(&server, 1).gesture.action.is_some() {
                began.get_or_insert(s.tick as f32 * DT);
            }
            let mut pads = bots.pads(s);
            pads[1].aim = vec2(-4., 9.);
            pads[1].action = (t >= 30).then_some(Action::Cast(Beam));
            server.play_step(pads);
        }
        let (doing, event) = *noticed.lock().unwrap();
        for seen in [doing.unwrap(), event.unwrap()] {
            let late = seen - began.unwrap();
            assert!((late - reaction).abs() < 0.001, "{late} for {reaction}");
        }
    }
}
#[test]
fn nobody_reacts_faster_than_a_tenth_of_a_second() {
    let mut bots = Bots::default();
    let temper = Temper {
        reaction: 0.,
        ..Temper::default()
    };
    bots.add(0, temper, 1, Box::new(Fighter::default()));
    assert_eq!(bots.bots[0].temper.reaction, QUICKEST);
}
#[test]
fn a_view_ends_with_the_picture() {
    let me = vec2(-4., 9.);
    let places = [vec2(9., 0.), vec2(10., 0.), vec2(0., -7.5), vec2(0., -8.5)];
    let mut people = vec![part(me, 1, &[])];
    people.extend(places.map(|p| part(me + p, 2, &[])));
    let server = Server::crowd(1, &people);
    let frame = view::Frame::of(server.snapshot());
    let view = View::of(0, &frame, server.snapshot(), &brains::Careful::default());
    let seen: Vec<_> = view.others.iter().map(|p| p.id).collect();
    assert_eq!(seen, [1, 3]);
    assert!(view.items.iter().all(|l| shown(me, l.at)));
    assert!(view.solids.iter().all(|s| shown(me, s.at)));
}

/// The angle between the aim and the target over ten seconds, once the hand is there.
fn aim_errors(error: f32) -> Vec<f32> {
    let first = orders(|o| o.face = Target::Who(1));
    let (mut server, mut bots) = pair(6., &[], first);
    bots.bots[0].temper.error = error;
    let mut all = vec![];
    for t in 0..600 {
        let pads = bots.pads(server.snapshot());
        let actors = &server.snapshot().actors;
        let (aim, to) = (pads[0].aim - actors[0].at, actors[1].at - actors[0].at);
        if t > 60 {
            all.push(aim.angle_to(to).abs());
        }
        server.play_step(pads);
    }
    all
}
#[test]
fn the_aim_errs_as_much_as_the_temper_says() {
    let most = |all: Vec<f32>| all.into_iter().fold(0., f32::max);
    assert!(most(aim_errors(0.)) < 0.001);
    let (small, large) = (most(aim_errors(0.05)), most(aim_errors(0.2)));
    assert!(small > 0.02 && small <= 0.051, "{small}");
    assert!(large > 0.08 && large <= 0.201, "{large}");
}
#[test]
fn the_aim_turns_no_faster_than_the_temper_says() {
    let first = orders(|o| o.face = Target::Place(vec2(-14., 9.)));
    let (mut server, mut bots) = pair(6., &[], first);
    bots.bots[0].temper = Temper {
        error: 0.,
        turn: 3.,
        ..Temper::default()
    };
    let mut last = Vec2::X;
    let mut ticks = 0;
    for t in 0..120 {
        let pads = bots.pads(server.snapshot());
        let aim = (pads[0].aim - server.snapshot().actors[0].at).normalize();
        assert!(last.angle_to(aim).abs() <= 3. * DT + 0.001);
        if aim.dot(-Vec2::X) < 0.999 {
            ticks = t;
        }
        last = aim;
        server.play_step(pads);
    }
    // Half a turn at 3 radians a second takes about 63 ticks.
    assert!((55..75).contains(&ticks), "{ticks}");
}

struct Faulty;
impl Brain for Faulty {
    fn think(&mut self, view: &View, orders: &mut Orders, _: &mut Dice) -> Result<(), Fault> {
        orders.ask = (view.time < 0.6).then(|| "is it early?".into());
        orders.go(vec2(0., 9.), 0.1, false);
        if view.time > 1. {
            return Err(Fault::new("I lost my mind"));
        }
        Ok(())
    }
}
#[test]
fn a_failing_brain_stops_alone_and_leaves_a_report() {
    let entrants = ["fighter", "fighter"].map(|n| Entrant::named(n, 1).unwrap());
    let mut entrants: Vec<_> = entrants.into();
    entrants.push(Entrant::named("fighter", 2).unwrap());
    entrants[0].brain = Some(Box::new(Faulty));
    let (mut server, mut bots) = stage(3, entrants);
    run(&mut server, &mut bots, 600, |_| {});
    let failed: Vec<_> = (bots.reports.iter())
        .filter(|r| r.reason == Reason::Failed)
        .collect();
    assert_eq!(failed.len(), 1);
    let r = failed[0];
    assert_eq!((r.bot, r.message.as_str()), (0, "I lost my mind"));
    assert!(r.line > 0 && r.time > 1. && r.view.me.id == 0);
    assert!(matches!(r.orders.walk, Walk::To { .. }));
    let asked = bots.reports.iter().find(|r| r.reason == Reason::Asked);
    assert_eq!(asked.unwrap().message, "is it early?");
    assert!(bots.reports.len() <= REPORTS);
    // The others fought on.
    let spent = |id| fighter(&server, id).gear.runes().iter().sum::<u16>() < 7 * arena::RUNES;
    assert!(spent(1) && spent(2));
}
#[test]
fn an_idle_brain_does_nothing() {
    let (mut server, mut bots) = pair(6., &[], Orders::default());
    let at = server.snapshot().actors[0].at;
    run(&mut server, &mut bots, 300, |s| {
        assert!(fighter(s, 0).gesture.action.is_none());
    });
    assert!(server.snapshot().actors[0].at.distance(at) < 0.01);
    assert!(bots.reports.is_empty());
}
#[test]
fn nonsense_from_a_script_does_no_harm() {
    let bad = Vec2::splat(f32::NAN);
    let first = orders(|o| {
        o.go(bad, 0., true);
        o.cast(Beam, 200, Target::Place(bad));
        o.roll(bad);
        o.once.push(Once::PutOn(ItemId(3)));
        o.say(Word::Attack(999));
    });
    let (mut server, mut bots) = pair(6., &[], first);
    run(&mut server, &mut bots, 120, |s| {
        let a = &s.snapshot().actors[0];
        assert!(a.at.is_finite() && a.dir.is_finite());
    });
}

fn team(names: &[&str], team: u8) -> Vec<Entrant> {
    (names.iter())
        .map(|n| Entrant::named(n, team).unwrap())
        .collect()
}
fn bout(seed: u32, left: &[&str], right: &[&str]) -> arena::Outcome {
    let mut both = team(left, 1);
    both.extend(team(right, 2));
    fight(seed, 120., both)
}
#[test]
fn the_same_seed_gives_the_same_fight() {
    let sides: [&[&str]; 2] = [&["fighter", "healer"], &["fighter", "healer"]];
    let first = bout(7, sides[0], sides[1]);
    assert_eq!(first, bout(7, sides[0], sides[1]));
    assert_ne!(first, bout(8, sides[0], sides[1]));
}
#[test]
fn a_fighter_beats_a_beam_holder() {
    let won = |seed: &u32| bout(*seed, &["fighter"], &["beam_holder"]).winner == Some(1);
    let wins = (1..=20).filter(won).count();
    assert!(wins >= 18, "{wins} of 20");
}
#[test]
fn a_fighter_wastes_nothing_out_of_reach() {
    let all: Vec<_> = (1..=10)
        .map(|s| bout(s, &["fighter"], &["fighter"]))
        .collect();
    let casts: u32 = all
        .iter()
        .flat_map(|o| &o.people)
        .flat_map(|p| p.casts.values())
        .sum();
    let wasted: u32 = all.iter().flat_map(|o| &o.people).map(|p| p.wasted).sum();
    assert!(wasted * 50 <= casts, "{wasted} of {casts}");
}
#[test]
fn a_fighter_leaves_a_vortex() {
    let me = vec2(0., 9.);
    let mut server = Server::crowd(
        1,
        &[
            part(me, 1, &[]),
            part(me + Vec2::X * 6., 2, &["G02", "X05"]),
        ],
    );
    let mut bots = Bots::default();
    bots.add(
        0,
        Temper::default(),
        1,
        Box::new(brains::Careful::default()),
    );
    let mut inside = 0;
    for t in 0..150 {
        let mut pads = bots.pads(server.snapshot());
        (pads[1].aim, pads[1].ground) = (me, me);
        pads[1].action = (t < 30).then_some(Action::Cast(Vortex));
        server.play_step(pads);
        let s = server.snapshot();
        let whirl = |v: &&crate::sim::Effect| v.kind == Kind::Wave(Vortex);
        let close = |v: &crate::sim::Effect| v.a.distance(s.actors[0].at) < 2.;
        inside += u32::from(s.effects.iter().find(whirl).is_some_and(close));
    }
    assert!((1..45).contains(&inside), "{inside} ticks inside");
}

#[test]
fn one_order_to_revive_raises_a_friend() {
    let raise = orders(|o| o.cast(Revive, 1, Target::Ahead));
    let (mut server, mut bots) = pair(2., &["G02", "X04"], raise);
    server.stage().0[1].hp = 0.;
    run(&mut server, &mut bots, 90, |_| ());
    assert!(server.snapshot().actors[1].hp > 0.);
    // One rune to begin and none for a second try.
    let left = fighter(&server, 0).gear.runes()[Element::Life as usize];
    assert!(left >= 48, "{left} runes left of 50");
}
#[test]
fn a_healer_heals_and_raises_its_friend() {
    let (mut healed, mut raised) = (0., 0);
    for seed in 1..=12 {
        let o = bout(
            seed,
            &["fighter", "healer"],
            &["quiet_fighter", "quiet_fighter"],
        );
        healed += o.people[1].healed;
        let revive = Action::Cast(Revive);
        raised += o.people[1].casts.get(&revive).copied().unwrap_or(0);
    }
    assert!(
        healed > 200. && raised > 0,
        "{healed} healed, {raised} raised"
    );
}

/// Runs orders and returns the world after them.
fn did(gap: f32, kit: &[&'static str], ticks: u32, first: Orders) -> Server {
    let (mut server, mut bots) = pair(gap, kit, first);
    run(&mut server, &mut bots, ticks, |_| {});
    server
}
const AT: Vec2 = vec2(-4., 9.);
fn place(s: &Server) -> Vec2 {
    s.snapshot().actors[0].at
}
#[test]
fn walking_verbs() {
    let s = did(
        12.,
        &[],
        120,
        orders(|o| o.go(AT + Vec2::Y * 4., 0.4, false)),
    );
    assert!(place(&s).distance(AT + Vec2::Y * 4.) < 0.6);
    let slow = did(12., &[], 60, orders(|o| o.way(Vec2::Y, false)));
    let fast = did(12., &[], 60, orders(|o| o.way(Vec2::Y, true)));
    assert!(place(&fast).y > place(&slow).y + 1.);
    let s = did(2., &[], 240, orders(|o| o.keep(1, 5., 7.)));
    let gap = s.snapshot().actors[1].at.distance(place(&s));
    assert!((4.6..7.4).contains(&gap), "{gap}");
    let s = did(5., &[], 120, orders(|o| o.circle(1, 4., 6., 1.)));
    let foe = s.snapshot().actors[1].at;
    assert!((3.6..6.4).contains(&foe.distance(place(&s))));
    assert!((AT - foe).angle_to(place(&s) - foe).abs() > 0.8);
    let s = did(
        5.,
        &[],
        60,
        orders(|o| o.face = Target::Place(AT + Vec2::Y * 9.)),
    );
    assert!(s.snapshot().actors[0].dir.dot(Vec2::Y) > 0.98);
    let s = did(12., &[], 40, orders(|o| o.roll(Vec2::Y)));
    assert!((2.5..3.8).contains(&(place(&s) - AT).y), "{}", place(&s));
    let s = did(12., &[], 40, orders(|o| o.dash(Vec2::Y)));
    assert!((1.0..2.2).contains(&(place(&s) - AT).y), "{}", place(&s));
}
#[test]
fn hand_verbs() {
    let who = Target::Who(1);
    let hp = |s: &Server| s.snapshot().actors[1].hp;
    for spell in [Orb, Spark, Inferno, Lance, Strike, Beam, Fire] {
        let s = did(
            5.,
            &["G02", "X01", "X02", "X06"],
            150,
            orders(|o| o.hold(spell, 1, who, 0.5)),
        );
        assert!(hp(&s) < 100., "{spell:?}");
        assert!(
            fighter(&s, 0)
                .gesture
                .action
                .is_none_or(|_| fighter(&s, 0).gesture.release > 0)
        );
    }
    let runes = |power| {
        let s = did(5., &[], 100, orders(|o| o.cast(Spark, power, who)));
        50 - fighter(&s, 0).gear.runes()[1]
    };
    assert_eq!([runes(1), runes(2), runes(3)], [1, 3, 7]);
    let s = did(1.4, &["A03"], 40, orders(|o| o.strike(who, false)));
    assert!(hp(&s) < 100.);
    let s = did(5., &["C01", "D03"], 110, orders(|o| o.strike(who, false)));
    assert!(hp(&s) < 100.);
    let s = did(5., &["A03", "H03"], 60, orders(|o| o.block(who)));
    assert!(fighter(&s, 0).blocking());
    let forever = orders(|o| o.hold(Shield, 1, who, f32::INFINITY));
    let s = did(5., &[], 200, forever);
    assert_eq!(fighter(&s, 0).gesture.action, Some(Action::Cast(Shield)));
}
#[test]
fn item_verbs_and_own_casts() {
    let mut server = Server::crowd(1, &[part(AT, 1, &["T01"]), part(AT + Vec2::X * 9., 2, &[])]);
    let lying = server.snapshot().play.as_ref().unwrap().items[0].item;
    let to = server.snapshot().play.as_ref().unwrap().items[0].at;
    server.stage().0[0].at = to + Vec2::Y * 2.;
    server.stage().0[0].hp = 30.;
    let mut bots = Bots::default();
    let mut told = false;
    let brain = Act(move |_: &View, o: &mut Orders| {
        if !told {
            o.once.extend([Once::Drink, Once::PickUp(ItemId(lying))]);
            told = true;
        }
    });
    bots.add(0, Temper::default(), 1, Box::new(brain));
    let has = |s: &Server| {
        let gear = &fighter(s, 0).gear;
        gear.worn.contains(&Some(lying)) || gear.pack.iter().any(|t| t.item == lying)
    };
    assert!(!has(&server));
    run(&mut server, &mut bots, 240, |_| {});
    assert!(has(&server));
    assert!(server.snapshot().actors[0].hp > 60.);
    let heal = orders(|o| o.own(Element::Life, 1));
    let (mut server, mut bots) = pair(9., &[], heal);
    server.stage().0[0].hp = 30.;
    run(&mut server, &mut bots, 60, |_| {});
    assert!(server.snapshot().actors[0].hp >= 38.);
}
#[test]
fn friends_hear_each_other_and_foes_do_not() {
    let mut server = Server::crowd(
        1,
        &[1, 1, 2].map(|t| part(AT + Vec2::X * 2. * t as f32, t, &[])),
    );
    let heard: Arc<Mutex<Vec<usize>>> = Arc::default();
    let mut bots = Bots::default();
    for id in 0..3 {
        let heard = heard.clone();
        let mut told = id != 0;
        let brain = Act(move |view: &View, o: &mut Orders| {
            if !std::mem::replace(&mut told, true) {
                o.say(Word::Attack(2));
            }
            let word = Event::Said {
                by: 0,
                word: Word::Attack(2),
            };
            if view.events.contains(&word) {
                heard.lock().unwrap().push(view.me.id);
            }
        });
        bots.add(id, Temper::default(), 1, Box::new(brain));
    }
    run(&mut server, &mut bots, 60, |_| {});
    assert_eq!(*heard.lock().unwrap(), [1]);
}
#[test]
fn a_text_reaches_whoever_can_see_the_speaker() {
    // A foe near by, a friend out of sight.
    let people = [(0., 1), (5., 2), (-11., 1)].map(|(x, t)| part(AT + Vec2::X * x, t, &[]));
    let mut server = Server::crowd(1, &people);
    let heard: Arc<Mutex<Vec<(usize, Event)>>> = Arc::default();
    let mut bots = Bots::default();
    for id in 0..3 {
        let heard = heard.clone();
        let brain = Act(move |view: &View, o: &mut Orders| {
            if id == 0 {
                o.say(Word::Text("one\ntwo".into()));
            }
            let mut heard = heard.lock().unwrap();
            heard.extend(view.events.iter().map(|e| (id, e.clone())));
        });
        bots.add(id, Temper::default(), 1, Box::new(brain));
    }
    run(&mut server, &mut bots, 120, |_| {});
    let word = Word::Text("one two".into());
    let said = (1, Event::Said { by: 0, word });
    // Not more than a few in as many seconds.
    assert_eq!(*heard.lock().unwrap(), vec![said; TEXTS.0]);
    assert_eq!(bots.spoken.len(), TEXTS.0);
    assert_eq!(bots.spoken[0].heard, [1]);
}
#[test]
fn a_walker_goes_round_a_tree_and_the_pond() {
    // The pond lies between these two places.
    let (from, to) = (vec2(-7., -6.), vec2(9., -6.));
    let mut server = Server::crowd(1, &[part(from, 1, &[])]);
    let mut bots = Bots::default();
    let brain = Act(move |_: &View, o: &mut Orders| o.go(to, 0.5, false));
    bots.add(0, Temper::default(), 1, Box::new(brain));
    run(&mut server, &mut bots, 900, |s| {
        assert!(crate::sim::land::depth(place(s)) <= 0.05, "{}", place(s));
    });
    assert!(place(&server).distance(to) < 1., "{}", place(&server));
}

#[cfg(feature = "minds")]
#[test]
fn a_view_and_orders_survive_json() {
    let entrants = ["fighter", "healer", "fighter", "healer"];
    let all = (entrants.iter().enumerate())
        .map(|(i, n)| Entrant::named(n, 1 + i as u8 / 2).unwrap())
        .collect();
    let (mut server, mut bots) = stage(5, all);
    let mut richest: Option<(View, Orders)> = None;
    let weight = |v: &View| v.events.len() * 3 + v.spells.len() * 2 + v.wards.len() * 4;
    for _ in 0..900 {
        let events = bots.bots[0].events.clone();
        let pads = bots.pads(server.snapshot());
        let then = &bots.frames[bots.frames.len().saturating_sub(13)];
        let view = View {
            events,
            ..View::of(0, then, server.snapshot(), &brains::Careful::default())
        };
        let orders = bots.orders(0).unwrap().clone();
        let text = serde_json::to_string(&view).unwrap();
        assert_eq!(serde_json::from_str::<View>(&text).unwrap(), view);
        let text = serde_json::to_string(&orders).unwrap();
        assert_eq!(serde_json::from_str::<Orders>(&text).unwrap(), orders);
        let better = richest
            .as_ref()
            .is_none_or(|r| weight(&r.0) < weight(&view));
        if better && orders.hands != Hands::Free {
            richest = Some((view, orders));
        }
        server.play_step(pads);
    }
    let (view, orders) = richest.unwrap();
    if let Ok(dir) = std::env::var("BOTS_EXAMPLES") {
        let write = |name: &str, text: String| {
            std::fs::write(std::path::Path::new(&dir).join(name), text + "\n").unwrap();
        };
        write("view.json", serde_json::to_string_pretty(&view).unwrap());
        write(
            "orders.json",
            serde_json::to_string_pretty(&orders).unwrap(),
        );
    }
}
#[cfg(feature = "minds")]
#[test]
fn every_word_of_the_data_survives_json() {
    let all = orders(|o| {
        o.circle(3, 4., 7., -1.);
        o.face = Target::Place(vec2(1., 2.));
        o.hold(Shield, 2, Target::Who(1), 1.5);
        o.roll(Vec2::X);
        o.dash(Vec2::Y);
        o.own(Element::Life, 2);
        let item = ItemId::try_from("A03".to_string()).unwrap();
        o.once
            .extend([Once::PickUp(item), Once::PutOn(item), Once::Drink]);
        o.say
            .extend([Word::Attack(1), Word::Help(Vec2::ONE), Word::Coming(2)]);
        o.say(Word::Text("hello".into()));
        o.raw = Some(Buttons {
            action: Some(Action::Cast(Flash)),
            ..Buttons::default()
        });
        o.ask = Some("why".into());
    });
    let text = serde_json::to_string(&all).unwrap();
    assert_eq!(serde_json::from_str::<Orders>(&text).unwrap(), all);
    for word in ["\"guard\"", "\"frost\"", "\"A03\"", "\"life\"", "\"x\""] {
        assert!(text.contains(word), "{word} in {text}");
    }
    let events = [
        Event::Hurt {
            by: 1,
            with: Action::Cast(Spark),
            amount: 17.,
        },
        Event::AllyDown { id: 1 },
        Event::OutOfRunes {
            element: Element::Arcane,
        },
        Event::StaminaEmpty,
        Event::Broken { what: Action::Bow },
        Event::Said {
            by: 2,
            word: Word::Help(Vec2::ONE),
        },
    ];
    let text = serde_json::to_string(&events).unwrap();
    assert!(text.starts_with(r#"[{"kind":"hurt","by":1,"with":"bolt","amount":17.0}"#));
    assert_eq!(serde_json::from_str::<[Event; 6]>(&text).unwrap(), events);
    assert_eq!(serde_json::from_str::<Spell>("\"heal\"").unwrap(), Link);
}
#[cfg(feature = "minds")]
#[test]
fn what_a_change_leaves_out_stays_as_it_was() {
    let mut o = orders(|o| {
        o.keep(2, 4., 7.);
        o.face = Target::Who(2);
    });
    let change = |text| serde_json::from_str::<Change>(text).unwrap();
    o.change(change(
        r#"{"hands": {"cast": {"spell": "bolt", "at": {"who": 2}}}}"#,
    ));
    assert_eq!(o.casting(), Some(Spark));
    assert!(matches!(o.walk, Walk::Around { who: 2, .. }));
    o.change(change(
        r#"{"hands": "free", "once": [{"roll": {"x": 1, "y": 0}}]}"#,
    ));
    assert_eq!((o.hands, o.face), (Hands::Free, Target::Who(2)));
    assert_eq!(o.once, [Once::Roll(Vec2::X)]);
    assert!(serde_json::from_str::<Change>(r#"{"wlak": "stay"}"#).is_err());
}
