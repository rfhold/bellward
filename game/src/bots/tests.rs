use super::{
    arena::{Entrant, fight, stage},
    brains::Fighter,
    spots::Circle,
    *,
};
use crate::sim::{
    Action, Kind, Part, Server,
    Spell::{self, *},
    items,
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
fn part(at: Vec2, kit: &[&'static str]) -> Part {
    Part {
        name: String::new(),
        at,
        dir: Vec2::X,
        human: 0,
        kit: kit.to_vec(),
        runes: 50,
        skills: Default::default(),
    }
}
/// Two characters on open grass, the first one with these orders.
fn pair(gap: f32, kit: &[&'static str], first: Orders) -> (Server, Bots) {
    let at = vec2(-4., 9.);
    let server = Server::crowd(1, &[part(at, kit), part(at + Vec2::X * gap, &[])]);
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
fn trade_is_delivered_once() {
    use crate::sim::trade::{Command, Op};
    let trade = Some(Command {
        revision: 3,
        op: Op::Confirm,
    });
    let mut o = Orders::default();
    o.change(Change {
        trade,
        ..Change::default()
    });
    o.change(Change::default());
    let (server, mut bots) = pair(4., &[], o);
    bots.spread();
    let (pads, rows) = bots.pads_traced(server.snapshot(), &[0]);
    assert_eq!(pads[0].trade, trade);
    assert!(rows[0].redacted && rows[0].pad.trade.is_none());
    assert!(bots.orders(0).unwrap().trade.is_none());
    assert!(bots.pads(server.snapshot())[0].trade.is_none());
}

fn scene() -> View {
    let (s, mut bots) = pair(5., &["A01", "H01"], Orders::default());
    bots.pads(s.snapshot());
    let mut view = bots.view(0, s.snapshot()).unwrap();
    view.solids.clear();
    view
}

#[test]
fn approach_brakes_holds_the_band_and_resumes_after_crossing() {
    let mut view = scene();
    let mut spacing = tactics::Spacing::default();
    let pull = |s: &mut tactics::Spacing, v: &View, gap| s.pull(v, 1, 2., 3., Vec2::X * gap);
    assert_eq!(pull(&mut spacing, &view, 4.), 1.);
    view.me.speed = Vec2::X * 4.3;
    assert_eq!(pull(&mut spacing, &view, 3.08), 0.);
    view.me.speed = Vec2::ZERO;
    for gap in [3.05, 3., 3.02, 2.9] {
        assert_eq!(pull(&mut spacing, &view, gap), 0.);
    }
    assert_eq!(pull(&mut spacing, &view, 3.3), 1.);
    view.me.id = 2;
    let goal = view.me.at + 3. * Vec2::X;
    view.others[0].at = view.me.at + vec2(0.7, -0.6);
    view.others[0].speed = 4. * Vec2::Y;
    assert!(spacing.yield_to(&view, goal));
    view.time += 0.2;
    assert!(!spacing.yield_to(&view, goal));
    assert!(tactics::spread(&view, 3, goal - view.me.at) > 0.);
}

#[test]
fn spacing_finishes_a_run_and_stays_put() {
    let goal = AT + 5. * Vec2::Y;
    let (mut s, mut bots) = pair(6., &[], orders(|o| o.go(goal, 0.25, true)));
    assert!(bots.set_tactics(
        0,
        Tactics {
            spacing: true,
            ..Default::default()
        }
    ));
    run(&mut s, &mut bots, 120, |_| {});
    let end = place(&s);
    assert!(end.distance(goal) <= 0.25, "{end}");
    run(&mut s, &mut bots, 30, |_| {});
    assert_eq!(end, place(&s));
}

fn arrow(at: Vec2, meets: Option<f32>) -> Flying {
    Flying {
        at,
        owner: 1,
        what: Action::Bow,
        speed: Vec2::X * 10.,
        size: 0.1,
        shape: Shape::Ball { left: 10. },
        height: 0.,
        age: 0.,
        meets,
    }
}

#[test]
fn defense_uses_the_clear_flank_and_holds_when_pinned() {
    let mut v = scene();
    let mut brain = brains::Careful::default();
    brain.tactics(Tactics {
        defense: true,
        ..Default::default()
    });
    let mut choose = |v: &View| {
        let mut o = Orders::default();
        brain.think(v, &mut o, &mut Dice::new(1)).unwrap();
        o
    };
    let me = v.me.at;
    v.spells.push(arrow(me - 4. * Vec2::X, None));
    assert_eq!(choose(&v).response, None);
    v.spells[0].meets = Some(0.4);
    let up = Solid {
        at: me + Vec2::Y * 0.85,
        radius: 0.25,
        who: None,
    };
    v.solids.push(up);
    let o = choose(&v);
    assert_eq!(o.response, Some(Response::Step));
    assert!(matches!(o.walk, Walk::To { at, .. } if at.y < me.y));
    assert!(o.once.is_empty());
    v.solids.push(Solid {
        at: me - Vec2::Y * 0.85,
        ..up
    });
    v.me.weapons.off = Some(Action::Block);
    let o = choose(&v);
    assert!(matches!(o.hands, Hands::Block { .. }));
    assert_eq!(o.response, Some(Response::Guard));
    v.me.stamina = 10.;
    assert_eq!(choose(&v).response, Some(Response::Pinned));
    v.spells[0].meets = Some(0.);
    assert_eq!(choose(&v).response, Some(Response::TooLate));
}

#[test]
fn a_crossing_projectile_or_ally_closes_a_landing() {
    let mut v = scene();
    let end = v.me.at + Vec2::Y * 1.5;
    let open = |v: &View| tactics::clear(v, None, Vec2::Y, 1.5, 0.2);
    assert!(open(&v));
    v.spells.push(arrow(end - Vec2::X * 2., None));
    assert!(!open(&v));
    v.spells.clear();
    v.others[0].at = end;
    assert!(!open(&v));
}

#[test]
fn strikes_wait_for_recovery_reach_and_a_clear_line() {
    let mut v = scene();
    let mut foe = v.others.pop().unwrap();
    foe.at = v.me.at + Vec2::X * 1.5;
    let assess = |v: &View, p: &Person| {
        let mut o = Orders::default();
        let hit = tactics::strike(v, p, &mut o, &[0, 2]);
        assert_eq!(hit, matches!(o.hands, Hands::Strike { .. }));
        o.response.unwrap()
    };
    assert_eq!(assess(&v, &foe), Response::Strike);
    foe.speed = Vec2::X * 6.;
    assert_eq!(assess(&v, &foe), Response::OutOfReach);
    foe.speed = Vec2::ZERO;
    v.me.rolling = true;
    assert_eq!(assess(&v, &foe), Response::Recover);
    v.me.rolling = false;
    let mut ally = foe.clone();
    ally.id = 2;
    ally.at = v.me.at + vec2(0.8, -0.8);
    ally.speed = 5. * Vec2::Y;
    v.others.push(ally);
    assert_eq!(assess(&v, &foe), Response::LineBlocked);
    v.others.clear();
    v.solids.push(Solid {
        at: v.me.at + 0.8 * Vec2::X,
        radius: 0.15,
        who: None,
    });
    assert_eq!(assess(&v, &foe), Response::LineBlocked);
}

#[test]
fn swordsman_commits_and_recovers_between_blows() {
    let mut server = Server::crowd(
        3,
        &[part(AT, &["A01", "H01"]), part(AT + Vec2::X * 1.5, &[])],
    );
    let mut bots = Bots::default();
    let mut brain = brains::Swordsman::default();
    brain.sides(&[0], &[1]);
    bots.add(0, Temper::default(), 3, Box::new(brain));
    bots.set_tactics(
        0,
        Tactics {
            attacks: true,
            ..Default::default()
        },
    );
    let mut started = vec![];
    let mut held = false;
    let hp = server.snapshot().actors[1].hp;
    for tick in 0..90 {
        let pads = bots.pads(server.snapshot());
        let pressed = pads[0].action == Some(Action::Sword);
        if pressed && !held {
            started.push(tick);
        }
        held = pressed;
        server.play_step(pads);
    }
    assert!(server.snapshot().actors[1].hp < hp);
    assert!(started.len() >= 2, "{started:?}");
    assert!(
        started.windows(2).all(|pair| pair[1] - pair[0] >= 20),
        "{started:?}"
    );
}

#[cfg(feature = "minds")]
#[test]
fn decisions_observe_without_changing_the_fight() {
    let start = || {
        let mut entrants = vec![
            Entrant::named("fighter", 1).unwrap(),
            Entrant::named("fighter", 2).unwrap(),
        ];
        entrants[0].brain = Some(Box::new(Faulty));
        stage(3, entrants)
    };
    let (mut a, mut plain) = start();
    let (mut b, mut traced) = start();
    let mut faults = 0;
    for tick in 0..180 {
        let original = plain.pads(a.snapshot());
        let (pads, rows) = traced.pads_traced(b.snapshot(), &[0]);
        assert_eq!(
            serde_json::to_value(&original).unwrap(),
            serde_json::to_value(&pads).unwrap()
        );
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!((row.tick, row.who), (tick, 0));
        assert_eq!(row.observation_tick, tick.saturating_sub(ticks(0.2)));
        assert_eq!(row.life, Some(fighter(&b, 0).life));
        assert_eq!(row.pad.movement, pads[0].movement);
        faults += usize::from(row.fault);
        assert_eq!(row.fallback, faults > 0);
        let text = serde_json::to_string(row).unwrap();
        for private in ["is it early?", "lost my mind", "\"pack\"", "\"belt\""] {
            assert!(!text.contains(private));
        }
        serde_json::from_str::<Decision>(&text).unwrap();
        a.play_step(original);
        b.play_step(pads);
        for id in 0..2 {
            let (p, q) = (&a.snapshot().actors[id], &b.snapshot().actors[id]);
            assert_eq!((p.at, p.hp, p.dir), (q.at, q.hp, q.dir));
        }
    }
    assert_eq!(faults, 1);
}

#[test]
fn six_characters_cast_at_once() {
    let people: Vec<_> = (0..6)
        .map(|i| part(vec2(-6. + 2.4 * i as f32, 9.), &[]))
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
        .map(|i| part(vec2(-8. + 1.4 * i as f32, 9.), &[]))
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
    let mut server = Server::crowd(1, &[part(vec2(-4., 9.), &[]), part(vec2(0., 9.), &[])]);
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
        let mut server = Server::crowd(1, &[part(vec2(-4., 9.), &[]), part(vec2(1., 9.), &[])]);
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
fn delayed_items_keep_their_places_and_order_after_pickup() {
    let mut server = Server::crowd(1, &[part(Vec2::ZERO, &[])]);
    let (actors, play) = server.stage();
    let at = actors[0].at;
    let mut item = play.items[0].clone();
    play.items.clear();
    for x in [8., 12., -8., 1.] {
        item.at = at + Vec2::X * x;
        play.items.push(item.clone());
    }
    let then = view::Frame::of(server.snapshot(), &[0]);
    let (_, play) = server.stage();
    play.items.remove(0);
    item.at = at + Vec2::X * 3.;
    play.items.push(item);
    let now = view::Frame::of(server.snapshot(), &[0]);
    let seen = |frame| {
        let view = View::of(0, frame, server.snapshot(), &brains::Careful::default());
        view.items.iter().map(|l| l.at.x - at.x).collect::<Vec<_>>()
    };
    assert_eq!(seen(&now), [-8., 1., 3.]);
    assert_eq!(seen(&then), [8., -8., 1.]);
}

#[test]
fn a_view_ends_with_the_picture() {
    let me = vec2(-4., 9.);
    let places = [vec2(9., 0.), vec2(10., 0.), vec2(0., -7.5), vec2(0., -8.5)];
    let mut people = vec![part(me, &[])];
    people.extend(places.map(|p| part(me + p, &[])));
    let server = Server::crowd(1, &people);
    let frame = view::Frame::of(server.snapshot(), &[0]);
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
/// More threads change nothing, neither what the bots do nor what they tell.
#[test]
fn bots_think_side_by_side_as_they_do_one_by_one() {
    let course = |hands: usize| {
        let people: Vec<_> = (0..40)
            .map(|i| {
                let at = Vec2::from_angle(i as f32 * 2.4) * (0.9 * (i as f32).sqrt());
                part(vec2(-2., 7.) + at, &["E01", "G04"])
            })
            .collect();
        let mut server = Server::crowd(3, &people);
        let mut bots = Bots {
            hands,
            ..Bots::default()
        };
        for id in 0..people.len() {
            let mut brain: Box<dyn Brain> = match id % 8 {
                7 => Box::new(Act(move |view: &View, orders: &mut Orders| {
                    orders.ask = (view.time > 1.).then(|| format!("{id} at {}", view.time));
                    orders.say.push(Word::Help(view.me.at));
                })),
                _ => Box::new(Fighter::default()),
            };
            let (mine, others): (Vec<_>, Vec<_>) = (0..people.len()).partition(|i| i % 2 == id % 2);
            brain.sides(&mine, &others);
            bots.add(id, Temper::default(), 5, brain);
        }
        bots.spread();
        let mut all = vec![];
        for _ in 0..400 {
            let pads = bots.pads(server.snapshot());
            all.push(format!("{pads:?}"));
            server.play_step(pads);
        }
        let told = bots.reports.iter().map(|r| (r.bot, r.message.clone()));
        (all, told.collect::<Vec<_>>())
    };
    let (one, told) = course(1);
    assert!(told.len() > 20 && one.iter().any(|pads| pads.contains("Cast")));
    for hands in [2, 5] {
        let many = course(hands);
        let first = one.iter().zip(&many.0).position(|(a, b)| a != b);
        assert_eq!(first, None, "{hands} hands");
        assert_eq!(told, many.1);
    }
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

fn side(names: &[&str], side: u8) -> Vec<Entrant> {
    (names.iter())
        .map(|n| Entrant::named(n, side).unwrap())
        .collect()
}
fn bout(seed: u32, left: &[&str], right: &[&str]) -> arena::Outcome {
    let mut both = side(left, 1);
    both.extend(side(right, 2));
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
        &[part(me, &[]), part(me + Vec2::X * 6., &["G02", "X05"])],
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
fn one_order_to_revive_raises_who_lies_there() {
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
    let mut server = Server::crowd(1, &[part(AT, &["T01"]), part(AT + Vec2::X * 9., &[])]);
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
/// Somebody who walks to a shield five metres off, and is told something else on the way.
fn on_the_way(
    kit: &[&'static str],
    then: impl Fn(&mut Orders) + Send + Sync + 'static,
) -> (Server, Bots) {
    let mut server = Server::crowd(1, &[part(AT, kit), part(AT + Vec2::X * 9., &[])]);
    let shield = items::index("H01").unwrap();
    let play = server.stage().1;
    play.items.truncate(1);
    play.items[0].thing = items::Thing::new(shield);
    play.items[0].at = AT + Vec2::Y * 5.;
    let (mut bots, mut step) = (Bots::default(), 0);
    let brain = Act(move |view: &View, o: &mut Orders| {
        if step == 0 {
            o.once.push(Once::PickUp(ItemId(shield)));
            step = 1;
        } else if step == 1 && view.me.at.distance(AT) > 1. {
            then(o);
            step = 2;
        }
    });
    bots.add(0, Temper::default(), 1, Box::new(brain));
    (server, bots)
}
fn owned(s: &Server, id: &str) -> u16 {
    fighter(s, 0).gear.owned(items::index(id).unwrap())
}
#[test]
fn the_hands_are_free_on_the_way_to_a_thing() {
    // A drink goes before the rest of the way, and the shield is still fetched.
    let potion = ItemId(items::index("T01").unwrap());
    let (mut s, mut bots) = on_the_way(&["T01", "T01"], move |o| {
        o.once.push(Once::DrinkThis(potion));
    });
    s.stage().0[0].hp = 30.;
    let mut drunk = None;
    run(&mut s, &mut bots, 240, |s| {
        if owned(s, "T01") == 1 && drunk.is_none() {
            drunk = Some(owned(s, "H01"));
        }
    });
    assert_eq!(drunk, Some(0), "before the shield was reached");
    assert_eq!((owned(&s, "T01"), owned(&s, "H01")), (1, 1));
    // So does a spell.
    let (mut s, mut bots) = on_the_way(&[], |o| o.cast(Spark, 1, Target::Who(1)));
    let mut cast = None;
    run(&mut s, &mut bots, 240, |s| {
        if fighter(s, 0).gear.runes()[Spark.element()] < 50 && cast.is_none() {
            cast = Some(owned(s, "H01"));
        }
    });
    assert_eq!((cast, owned(&s, "H01")), (Some(0), 1));
}
#[test]
fn a_roll_ends_the_way_to_a_thing_at_once() {
    let (mut s, mut bots) = on_the_way(&[], |o| o.roll(Vec2::X));
    let mut rolled = None;
    run(&mut s, &mut bots, 240, |s| {
        if fighter(s, 0).roll > 0 && rolled.is_none() {
            rolled = Some(place(s));
        }
    });
    let from = rolled.expect("a roll");
    assert!((from.y - AT.y) < 2.5, "{from}");
    assert!(place(&s).x > AT.x + 1.5 && owned(&s, "H01") == 0);
}
#[test]
fn things_go_from_body_and_pack_and_back() {
    let id = |id: &str| ItemId(items::index(id).unwrap());
    // One potion of three.
    let kit = ["T01", "T01", "T01"];
    let (mut s, mut bots) = pair(
        9.,
        &kit,
        orders(|o| o.once.push(Once::DrinkThis(id("T01")))),
    );
    s.stage().0[0].hp = 10.;
    run(&mut s, &mut bots, 120, |_| {});
    assert_eq!(owned(&s, "T01"), 2);
    // Gear and a tool into the pack.
    let off = orders(|o| {
        o.once
            .extend([Once::TakeOff(id("A03")), Once::TakeOff(id("I02"))]);
    });
    let (mut s, mut bots) = pair(9., &["A03"], off);
    let axe = id("I02").0;
    let hook = items::BELT
        .iter()
        .position(|b| b.1 == items::ITEMS[usize::from(axe)].kind);
    s.stage().1.fighters[0].gear.belt[hook.unwrap()] = Some(axe);
    run(&mut s, &mut bots, 60, |_| {});
    let gear = &fighter(&s, 0).gear;
    assert!(
        gear.belt.iter().chain(&gear.worn).all(Option::is_none),
        "{gear:?}"
    );
    assert_eq!((owned(&s, "A03"), owned(&s, "I02")), (1, 1));
    // A page into the book in the hand, as long as there is room.
    let page = orders(|o| o.once.extend([Once::PutPage(id("X04")); 9]));
    let (mut s, mut bots) = pair(9., &["G02"], page);
    let room = fighter(&s, 0).gear.held_limit();
    s.stage().1.fighters[0].gear.book.clear();
    for _ in 0..room + 1 {
        let gear = &mut s.stage().1.fighters[0].gear;
        gear.pack.push(items::Thing::new(id("X04").0));
    }
    let mut full = 0;
    run(&mut s, &mut bots, 60, |s| {
        let events = &fighter(s, 0).events;
        let why = crate::sim::Event::Refused(crate::sim::Refusal::BookFull);
        full += events.iter().filter(|e| **e == why).count();
    });
    let gear = &fighter(&s, 0).gear;
    assert_eq!((gear.book.len(), full > 0), (room, true));
    assert_eq!(
        gear.pack.iter().filter(|t| t.item == id("X04").0).count(),
        1
    );
}
#[test]
fn everybody_near_hears_a_short_call() {
    let mut server = Server::crowd(1, &[1., 2., 3.].map(|n| part(AT + Vec2::X * 2. * n, &[])));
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
    let mut heard = heard.lock().unwrap();
    heard.sort_unstable();
    assert_eq!(*heard, [1, 2]);
}
#[test]
fn a_text_reaches_whoever_can_see_the_speaker() {
    // The third one is out of sight.
    let people = [0., 5., -11.].map(|x| part(AT + Vec2::X * x, &[]));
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
    // It came from a brain and not from an author.
    assert!(bots.spoken.iter().all(|w| w.signal));
}
/// Everybody with a name, and these in one party.
fn named(names: &[(&str, Vec2)], party: &[&str]) -> (Server, Bots) {
    let people = names.iter().map(|(name, at)| Part {
        name: name.to_string(),
        ..part(*at, &["A03"])
    });
    let mut bots = Bots::default();
    let party = party.iter().map(|n| n.to_string()).collect();
    bots.bonds.parties.gather(party);
    (Server::river(&people.collect::<Vec<_>>()), bots)
}
#[test]
fn wings_signals_and_party_words_do_not_teach_a_parrot() {
    let at = vec2(37.4, -5.6);
    let (mut server, mut bots) = named(
        &[("Ash", at), ("Birk", at + Vec2::X), ("Cole", at - Vec2::X)],
        &["Ash", "Cole"],
    );
    server.loose(crate::sim::beasts::Beast::Parrot, &[1]);
    let s = server.snapshot();
    bots.say(s, 0, "signal", To::Near, Voice::Signal).unwrap();
    bots.speak(s, 0, "private", To::Party(Some(at))).unwrap();
    assert!(bots.parrots.is_empty());
    bots.speak(s, 0, "public", To::Near).unwrap();
    assert!(bots.parrots.contains_key(&1));
}
#[test]
fn a_party_hears_its_own_across_the_whole_world_and_nobody_else_does() {
    // Ash in the village with a stranger beside her, Birk in the mine, Cole in the lighthouse.
    let at = [
        ("Ash", vec2(37.4, -5.6)),
        ("Wren", vec2(38.6, -5.6)),
        ("Birk", vec2(-123., -4.)),
        ("Cole", vec2(97., 61.)),
        ("player", vec2(0., 98.)),
    ];
    let (mut server, mut bots) = named(&at, &["Ash", "Birk", "Cole", "player"]);
    let s = server.snapshot();
    let there = Some(vec2(1., 2.));
    assert_eq!(
        bots.speak(s, 0, "Come", To::Party(there)),
        Ok(vec![2, 3, 4])
    );
    assert_eq!(bots.speak(s, 0, "Good day", To::Near), Ok(vec![1]));
    assert_eq!(bots.speak(s, 1, "Come", To::Party(None)), Err(NO_PARTY));
    let last = |bots: &Bots, i: usize| bots.spoken[i].clone();
    assert!(last(&bots, 0).party && last(&bots, 0).place == there && !last(&bots, 1).party);
    // The dead call for help, and hear the living.
    server.stage().0[2].hp = 0.;
    for _ in 0..5 {
        server.play_step(vec![Pad::default(); 5]);
    }
    assert!(fighter(&server, 2).ghost.is_some());
    let s = server.snapshot();
    assert_eq!(bots.speak(s, 2, "Help", To::Party(None)), Ok(vec![0, 3, 4]));
    assert_eq!(bots.speak(s, 3, "Soon", To::Party(None)), Ok(vec![0, 2, 4]));
    // Near by the dead and the living hear each other, but the living do not meet a ghost.
    server.stage().0[1].hp = 0.;
    for _ in 0..5 {
        server.play_step(vec![Pad::default(); 5]);
    }
    assert!(fighter(&server, 1).ghost.is_some());
    let s = server.snapshot();
    assert_eq!(bots.speak(s, 1, "Why", To::Near), Ok(vec![0]));
    assert!(super::meets(s, 1, 0) && !super::meets(s, 0, 1));
    // Both kinds share one limit.
    assert_eq!(bots.speak(s, 0, "three", To::Near), Ok(vec![1]));
    assert!(bots.speak(s, 0, "four", To::Party(None)).is_ok());
    for to in [To::Near, To::Party(None)] {
        assert_eq!(bots.speak(s, 0, "five", to), Err(TOO_MUCH));
    }
}
#[test]
fn a_walker_goes_round_a_tree_and_the_pond() {
    // The pond lies between these two places.
    let (from, to) = (vec2(-7., -6.), vec2(9., -6.));
    let mut server = Server::crowd(1, &[part(from, &[])]);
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
        o.once.extend([
            Once::DrinkThis(item),
            Once::PutPage(item),
            Once::TakeOff(item),
        ]);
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
        Event::OtherDown { id: 1 },
        Event::OutOfRunes {
            element: Element::Arcane,
        },
        Event::StaminaEmpty,
        Event::Broken { what: Action::Bow },
        Event::Said {
            by: 2,
            word: Word::Help(Vec2::ONE),
        },
        Event::NewCircle { circle: Circle(1) },
        Event::TeleportBroke {
            to: Circle(0),
            why: "you moved".into(),
        },
        Event::Teleported {
            to: Circle(4),
            by: Some(3),
        },
    ];
    let text = serde_json::to_string(&events).unwrap();
    assert!(text.starts_with(r#"[{"kind":"hurt","by":1,"with":"bolt","amount":17.0}"#));
    for told in [
        r#"{"kind":"new_circle","circle":"Bridge"}"#,
        r#"{"kind":"teleport_broke","to":"Castle","why":"you moved"}"#,
        r#"{"kind":"teleported","to":"Abbey","by":3}"#,
    ] {
        assert!(text.contains(told), "{told} in {text}");
    }
    assert_eq!(serde_json::from_str::<[Event; 9]>(&text).unwrap(), events);
    // A circle goes by its name in any letters, and a wrong name says what there is.
    let way = r#"{"teleport":{"to":"lighthouse"}}"#;
    let hands = serde_json::from_str::<Hands>(way).unwrap();
    let (to, party) = (Circle(2), false);
    assert_eq!(hands, Hands::Teleport { to, party });
    let text = serde_json::to_string(&hands).unwrap();
    assert_eq!(text, r#"{"teleport":{"to":"Lighthouse","party":false}}"#);
    let wrong = r#"{"teleport":{"to":"Nowhere"}}"#;
    assert!(serde_json::from_str::<Hands>(wrong).is_err());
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
/// Brains that note what they see, one for each place.
fn noting(places: &[Vec2], seen: &Arc<Mutex<Vec<(usize, View)>>>) -> (Server, Bots) {
    let people: Vec<_> = (places.iter().enumerate())
        .map(|(i, at)| Part {
            name: format!("Ash{i}"),
            ..part(*at, &["G02", "X04"])
        })
        .collect();
    let mut bots = Bots::default();
    for id in 0..places.len() {
        let seen = seen.clone();
        let brain = Act(move |view: &View, _: &mut Orders| {
            seen.lock().unwrap().push((id, view.clone()));
        });
        bots.add(id, Temper::default(), 1, Box::new(brain));
    }
    (Server::crowd(1, &people), bots)
}
#[test]
fn an_invitation_needs_sight_and_comes_as_an_event() {
    let seen = Arc::default();
    let (mut server, mut bots) = noting(&[AT, AT + Vec2::X * 4., AT + Vec2::X * 13.], &seen);
    run(&mut server, &mut bots, 30, |_| {});
    let s = server.snapshot().clone();
    let to = |n: usize| Bond::Invite(format!("Ash{n}"));
    assert_eq!(bots.bond(&s, 0, to(2)), Err("not in sight"));
    assert_eq!(bots.bond(&s, 0, to(7)), Err("not in sight"));
    assert_eq!(bots.bond(&s, 0, to(1)), Ok(()));
    assert_eq!(bots.bond(&s, 0, to(1)), Err("already invited"));
    assert_eq!(
        bots.bond(&s, 0, Bond::Befriend("Ash0".into())),
        Err("that is you")
    );
    bots.bond(&s, 0, Bond::Befriend("Ash2".into())).unwrap();
    assert_eq!(bots.invitations, [(0, 1)]);
    seen.lock().unwrap().clear();
    run(&mut server, &mut bots, 30, |_| {});
    let told: Vec<_> = (seen.lock().unwrap().iter())
        .flat_map(|(id, v)| v.events.iter().map(|e| (*id, e.clone())))
        .collect();
    assert_eq!(told, [(1, Event::Invited { by: 0 })]);
    {
        let seen = seen.lock().unwrap();
        let last = |id| &seen.iter().rfind(|s| s.0 == id).unwrap().1;
        assert_eq!(
            (&last(1).invited_by[..], &last(0).invited[..]),
            (&["Ash0".into()][..], &["Ash1".into()][..])
        );
        assert_eq!(last(0).friends, ["Ash2"]);
        assert!(last(2).friends.is_empty(), "it is one-sided");
        assert!(last(0).others.iter().all(|p| !p.party && !p.friend));
    }
    bots.bond(&s, 1, Bond::Join("Ash0".into())).unwrap();
    run(&mut server, &mut bots, 12, |_| {});
    let seen = seen.lock().unwrap();
    for (id, other) in [(0, "Ash1"), (1, "Ash0")] {
        let v = &seen.iter().rfind(|s| s.0 == id).unwrap().1;
        assert_eq!(v.party, [other]);
        let p = v.others.iter().find(|p| p.name == other).unwrap();
        assert!(p.party && !p.friend);
    }
}
#[test]
fn blows_against_others_are_told_once_a_look() {
    // Twelve in a ring, and everybody hits somebody all the time.
    let place = |i: usize| AT + Vec2::from_angle(i as f32 * 0.5236) * 3.5;
    let seen = Arc::default();
    let (mut server, mut bots) = noting(&Vec::from_iter((0..12).map(place)), &seen);
    let cast = |i: usize| Pad {
        aim: AT,
        ground: AT,
        action: Some(Action::Cast(if i % 2 == 0 { Chain } else { Fire })),
        ..Pad::default()
    };
    for _ in 0..240 {
        bots.pads(server.snapshot());
        server.play_step((0..12).map(cast).collect::<Vec<_>>());
    }
    let seen = seen.lock().unwrap();
    let hurts = |v: &View| {
        let mine = |e: &&Event| matches!(e, Event::OtherHurt { .. });
        v.events.iter().filter(mine).count()
    };
    let most = seen.iter().map(|(_, v)| hurts(v)).max().unwrap();
    let sum: usize = seen.iter().map(|(_, v)| hurts(v)).sum();
    println!(
        "other_hurt in a look: at most {most}, {:.1} in the mean",
        sum as f32 / seen.len() as f32
    );
    assert!((4..=22).contains(&most), "{most}");
    for (id, v) in seen.iter() {
        for e in &v.events {
            if let Event::OtherHurt { id: hurt, by } = e {
                assert!(hurt != by && hurt != id);
            }
        }
    }
    assert!(seen.iter().any(|(_, v)| {
        v.events
            .iter()
            .any(|e| matches!(e, Event::OtherDown { .. }))
    }));
}
/// What a spell does to somebody next to it, tick by tick, depending on what they are to each other.
#[test]
fn friends_and_party_change_no_number() {
    let kit = ["G02", "X01", "X02", "X03", "X04", "X05", "X06"];
    let run = |spell: Spell, bond: usize, scene: usize| {
        let people = [("Ash", 0.), ("Wren", 3.), ("Tarn", 7.)].map(|(name, x)| Part {
            name: name.into(),
            ..part(AT + Vec2::X * x, &kit)
        });
        let mut server = Server::crowd(1, &people);
        let mut bots = Bots::default();
        for (id, first) in [
            orders(|o| o.hold(spell, 1, Target::Who(1), 1.5)),
            orders(|o| {
                if scene == 1 {
                    o.hold(Shield, 1, Target::Who(0), 9.)
                }
            }),
            orders(|o| {
                if scene == 2 {
                    o.hold(Spark, 1, Target::Who(1), 1.)
                }
            }),
        ]
        .into_iter()
        .enumerate()
        {
            let mut first = Some(first);
            let brain = Act(move |_: &View, o: &mut Orders| {
                if let Some(first) = first.take() {
                    *o = first;
                }
            });
            bots.add(id, Temper::default(), 1, Box::new(brain));
        }
        let names = || vec!["Ash".to_string(), "Wren".into(), "Tarn".into()];
        if bond & 1 > 0 {
            for name in names() {
                let friends = bots.bonds.friends.entry(name).or_default();
                names().iter().for_each(|n| friends.add(n));
            }
        }
        if bond & 2 > 0 {
            bots.bonds.parties.gather(names());
        }
        server.stage().0[1].hp = if spell == Revive { 0. } else { 60. };
        let mut course = vec![];
        for _ in 0..150 {
            let pads = bots.pads(server.snapshot());
            server.play_step(pads);
            let s = server.snapshot();
            course.push(Vec::from_iter(s.actors[..3].iter().map(|a| (a.hp, a.at))));
        }
        course
    };
    let all = BOOK_AND_PAGES;
    for (scene, spells) in [(0, &all[..]), (1, &[Beam, Spark, Fire]), (2, &[Dome, Wall])] {
        for &spell in spells {
            let nobody = run(spell, 0, scene);
            for bond in 1..4 {
                assert_eq!(nobody, run(spell, bond, scene), "{spell:?} {bond} {scene}");
            }
            let left = nobody.last().unwrap()[1].0;
            match (scene, spell) {
                (_, Mend | Link | Revive) => assert!(left > 60. || spell == Revive && left > 0.),
                (0, Beam | Nova | Fire | Chain | Burst | Strike | Lance) => {
                    assert!(left < 60., "{spell:?} {left}")
                }
                _ => {}
            }
        }
    }
}
const BOOK_AND_PAGES: [Spell; 18] = [
    Beam, Orb, Nova, Fire, Spark, Inferno, Chain, Burst, Strike, Dome, Mend, Link, Revive, Push,
    Gust, Ice, Lance, Vortex,
];
#[test]
fn careful_attacks_nobody_and_backs_off_from_who_hurt_it() {
    let (mut server, mut bots) = noting(&[AT, AT + Vec2::X * 5.], &Arc::default());
    bots.bots.remove(0);
    bots.add(
        0,
        Temper::default(),
        1,
        Box::new(brains::Careful::default()),
    );
    let mut attacked = false;
    let mut far: f32 = 0.;
    for t in 0..400 {
        let mut pads = bots.pads(server.snapshot());
        let at = server.snapshot().actors[0].at;
        (pads[1].aim, pads[1].ground) = (at, at);
        pads[1].action = (t < 60).then_some(Action::Cast(Beam));
        server.play_step(pads);
        let me = fighter(&server, 0).gesture.action;
        attacked |= me.is_some_and(|a| !matches!(a, Action::Cast(Shield) | Action::Block));
        let s = server.snapshot();
        far = far.max(s.actors[0].at.distance(s.actors[1].at));
    }
    assert!(!attacked && far > 8., "{attacked} {far}");
}
/// Whoever leaves gives their number away.
#[test]
fn nobody_goes_after_a_number_given_away() {
    let at = Target::Who(1);
    let all = [
        orders(|o| o.circle(1, 2., 4., 1.)),
        orders(|o| o.face = at),
        orders(|o| o.hold(Beam, 1, at, 60.)),
        orders(|o| o.strike(at, false)),
        orders(|o| o.hands = Hands::Block { at }),
        orders(|o| o.say = vec![Word::Attack(1), Word::Coming(1)]),
    ];
    for given in all {
        let mut other = given.clone();
        other.forget(2);
        assert_eq!(other, given);
        other.forget(1);
        assert_eq!(other, Orders::default(), "{given:?}");
    }
    // Nor does whoever was hurt by the one before keep away from the next.
    let (mut server, mut bots) = noting(&[AT, AT + Vec2::X * 3.], &Arc::default());
    bots.bots.remove(0);
    let careful = Box::new(brains::Careful::default());
    bots.add(0, Temper::default(), 1, careful);
    let walk = |bots: &Bots| bots.bots.last().unwrap().orders.walk;
    let away = |bots: &Bots| matches!(walk(bots), Walk::Around { who: 1, .. });
    for _ in 0..120 {
        let mut pads = bots.pads(server.snapshot());
        if away(&bots) {
            break;
        }
        let at = server.snapshot().actors[0].at;
        (pads[1].aim, pads[1].ground) = (at, at);
        pads[1].action = Some(Action::Cast(Beam));
        server.play_step(pads);
    }
    run(&mut server, &mut bots, 20, |_| {});
    assert!(away(&bots), "{:?}", walk(&bots));
    bots.forget(1);
    run(&mut server, &mut bots, 12, |_| {});
    assert_eq!(walk(&bots), Walk::Stay);
}

/// The last view of a bot, for the test to look at.
fn watching(bots: &mut Bots, id: usize, first: Orders) -> Arc<Mutex<Vec<View>>> {
    let seen = Arc::new(Mutex::new(vec![]));
    let (into, mut first) = (seen.clone(), Some(first));
    let brain = Act(move |view: &View, orders: &mut Orders| {
        into.lock().unwrap().push(view.clone());
        if let Some(first) = first.take() {
            *orders = first;
        }
    });
    bots.add(id, Temper::default(), 1, Box::new(brain));
    seen
}
#[test]
fn animals_are_no_persons_in_the_view_and_verbs_reach_them() {
    use crate::sim::{Beast, Body, beasts::HERDS};
    let herd = HERDS.iter().find(|h| h.kind == Beast::Sheep).unwrap();
    let mut server = Server::river(&[part(herd.at, &["A03"])]);
    let near = (1..server.snapshot().play.as_ref().unwrap().fighters.len())
        .find(|&i| server.snapshot().actors[i].kind == Body::Beast(Beast::Sheep))
        .unwrap();
    // One that cannot run away.
    let at = server.snapshot().actors[0].at + Vec2::X * 1.1;
    server.stage().0[near].at = at;
    let mut bots = Bots::default();
    let blow = orders(|o| o.strike(Target::Who(near), false));
    let seen = watching(&mut bots, 0, blow);
    run(&mut server, &mut bots, 90, |_| {});
    let views = seen.lock().unwrap();
    assert!(views.iter().all(|v| v.others.is_empty()));
    let all = views.iter().flat_map(|v| &v.animals);
    let first = all.clone().find(|a| a.id == near).unwrap();
    assert_eq!(
        (first.kind.as_str(), first.health, first.down),
        ("sheep", 1., false)
    );
    assert!((first.distance - 1.1).abs() < 0.6, "{first:?}");
    assert!(
        all.clone().any(|a| a.id == near && a.health < 1.),
        "no blow"
    );
    assert!(all.clone().any(|a| a.doing == "fleeing" || a.down));
    #[cfg(feature = "minds")]
    {
        let text = serde_json::to_value(&views[views.len() - 1]).unwrap();
        assert!(text["animals"].is_array() && text["bodies"].is_null());
    }
    // Nobody is told that a sheep was hurt.
    let told = views.iter().flat_map(|v| &v.events);
    let about = |e: &&Event| matches!(e, Event::OtherHurt { .. } | Event::OtherDown { .. });
    assert_eq!(told.filter(about).count(), 0);
}
#[test]
fn the_view_shows_a_move_before_it_hits_and_fire_only_as_it_leaves_the_mouth() {
    use crate::sim::{Beast, Button};
    let from = vec2(-8., 11.);
    let target = from + Vec2::X * 9.;
    let mut server = Server::crowd(1, &[part(from, &[]), part(target, &[])]);
    server.become_beast(Beast::Dragon);
    let (actors, play) = server.stage();
    for a in actors.iter_mut().skip(play.fighters.len()) {
        if a.kind.rooted() {
            a.hp = 0.;
        }
    }
    let (mut early, mut burning, mut late) = (0, 0, 0);
    let mut stages = vec![];
    for tick in 0..230 {
        let pad = Pad {
            aim: target,
            press: (tick < 90).then_some(Button::Right),
            ..Default::default()
        };
        server.play_step([pad, Pad::default()]);
        let s = server.snapshot();
        let frame = view::Frame::of(s, &[1]);
        let view = View::of(1, &frame, s, &brains::Careful::default());
        let dragon = view.animals.iter().find(|a| a.id == 0).unwrap();
        let fire: Vec<_> = view
            .spells
            .iter()
            .filter(|v| v.what == Action::Cast(Fire))
            .collect();
        let breath = s
            .fire_history
            .iter()
            .find(|f| f.ray.owner == 0 && f.ray.born == s.tick);
        assert_eq!(fire.len(), usize::from(breath.is_some()), "tick {tick}");
        if let Some(breath) = breath {
            burning += 1;
            assert_eq!((fire[0].owner, fire[0].at), (0, breath.ray.a));
            assert!(fire[0].at.distance(s.actors[0].at) > 1.);
            assert!(
                matches!(fire[0].shape, view::Shape::Stream { to } if to.distance(fire[0].at) > 1.)
            );
        } else if burning == 0 && dragon.motion.is_some() {
            early += 1;
        } else if burning > 0 {
            late += 1;
        }
        if let Some(m) = &dragon.motion {
            assert_eq!(m, "breath");
            let progress = dragon.progress.unwrap();
            assert!((0. ..=1.).contains(&progress));
            stages.push(progress);
            #[cfg(feature = "minds")]
            {
                let json = serde_json::to_value(dragon).unwrap();
                assert_eq!(json["move"], "breath");
                assert!(json["progress"].is_number());
                assert!(json.get("ridden").is_none() && json.get("player").is_none());
            }
        } else {
            assert_eq!(dragon.progress, None);
        }
    }
    assert!(
        early > 5 && burning > 5 && late > 5,
        "{early}, {burning}, {late}"
    );
    assert!(stages.iter().any(|&p| p < 0.15) && stages.iter().any(|&p| p > 0.85));
}

#[test]
fn whoever_is_butted_is_told_by_what() {
    use crate::sim::{Beast, Button, Natural};
    let at = vec2(-4., 9.);
    let gap = Beast::Stag.model().reach[1] + 1.5;
    let mut server = Server::crowd(1, &[part(at, &[]), part(at + Vec2::X * gap, &[])]);
    server.become_beast(Beast::Stag);
    let mut bots = Bots::default();
    let seen = watching(&mut bots, 1, Orders::default());
    for t in 0..120 {
        let mut pads = bots.pads(server.snapshot());
        pads[0] = Pad {
            aim: server.snapshot().actors[1].at,
            press: (t > 40).then_some(Button::Left),
            ..Pad::default()
        };
        server.play_step(pads);
    }
    let views = seen.lock().unwrap();
    let hurt = views.iter().flat_map(|v| &v.events).find_map(|e| match e {
        Event::Hurt { by, with, amount } => Some((*by, *with, *amount)),
        _ => None,
    });
    let (by, with, amount) = hurt.expect("nobody was hurt");
    assert_eq!((by, with), (0, Action::Natural(Natural::Butt)));
    assert!(
        (amount - server.snapshot().balance().animal(Beast::Stag).moves[0].damage).abs() < 0.01
    );
    // It stands in front of them, so its kind is in the list.
    assert!(
        views
            .iter()
            .any(|v| v.animals.iter().any(|a| a.id == 0 && a.kind == "stag"))
    );
}

/// Two in one party on a meadow of the world. The first has the tablets of the Castle and the Bridge
/// and has stood in the first of them. Gives what it saw.
fn travels(
    tell: impl Fn(u32, &mut Orders) + Send + Sync + 'static,
    ticks: u32,
) -> (Server, Vec<View>) {
    let at = vec2(37.4, -5.6);
    let kit: &[&str] = &["S01", "S02"];
    let mut server = Server::river(&[part(at, kit), part(at + vec2(1.5, 0.), &[])]);
    for f in &mut server.stage().1.fighters[..2] {
        (f.circles, f.party) = (1, 1);
    }
    let seen = Arc::new(Mutex::new(vec![]));
    let (mine, mut looks) = (seen.clone(), 0);
    let brain = Act(move |view: &View, orders: &mut Orders| {
        mine.lock().unwrap().push(view.clone());
        tell(looks, orders);
        looks += 1;
    });
    let mut bots = Bots::default();
    bots.add(0, Temper::default(), 1, Box::new(brain));
    run(&mut server, &mut bots, ticks, |_| ());
    let seen = std::mem::take(&mut *seen.lock().unwrap());
    (server, seen)
}
fn teleport(to: usize, party: bool) -> Hands {
    let to = Circle(to);
    Hands::Teleport { to, party }
}
#[test]
fn a_teleport_is_a_work_of_the_hands() {
    let castle = crate::sim::teleport::CIRCLES[0].at;
    for party in [false, true] {
        let begin = move |look: u32, o: &mut Orders| {
            if look == 0 {
                o.hands = teleport(0, party);
            }
        };
        let (s, seen) = travels(begin, 220);
        let near = |id: usize| s.snapshot().actors[id].at.distance(castle) < 2.9;
        assert_eq!([near(0), near(1)], [true, party]);
        let shares: Vec<_> = seen.iter().filter_map(|v| v.me.teleporting).collect();
        assert!(shares.len() > 10 && shares.windows(2).all(|w| w[0].share < w[1].share));
        assert!(shares.iter().all(|t| (t.to, t.party) == (Circle(0), party)));
        assert_eq!(seen[0].me.circles, [Circle(0)]);
        let events: Vec<_> = seen.iter().flat_map(|v| v.events.clone()).collect();
        let to = Circle(0);
        assert_eq!(events, [Event::Teleported { to, by: None }]);
    }
}
#[test]
fn hands_that_cannot_teleport_say_why_and_are_free() {
    let wrong = [
        (
            teleport(1, false),
            "you have never stood in the Bridge circle",
        ),
        (teleport(2, false), "needs a Lighthouse teleport tablet"),
    ];
    for (hands, why) in wrong {
        let begin = move |look: u32, o: &mut Orders| {
            if look == 0 {
                o.hands = hands;
            } else if look > 15 {
                assert_eq!(o.hands, Hands::Free);
            }
        };
        let (_, seen) = travels(begin, 130);
        assert!(seen.len() > 18);
        let events: Vec<_> = seen.iter().flat_map(|v| v.events.clone()).collect();
        assert!(
            matches!(&events[..], [Event::Refused { why: Some(w), .. }] if w == why),
            "{events:?}"
        );
    }
    // Each of these ends it, and the character stays where it is.
    type Tell = fn(&mut Orders);
    let ends: [(Tell, &str); 5] = [
        (|o| o.go(vec2(30., -5.), 0.5, false), "you moved"),
        (|o| o.once.push(Once::Roll(Vec2::X)), "you moved"),
        (|o| o.hands = Hands::Free, "you did something else"),
        (|o| o.block(Target::Who(1)), "you did something else"),
        (|o| o.once.push(Once::Drink), "you did something else"),
    ];
    for (tell, why) in ends {
        let act = move |look: u32, o: &mut Orders| match look {
            0 => o.hands = teleport(0, false),
            8 => tell(o),
            _ => {}
        };
        let (s, seen) = travels(act, 260);
        let events: Vec<_> = seen.iter().flat_map(|v| v.events.clone()).collect();
        let broke = |e: &&Event| matches!(e, Event::TeleportBroke { why: w, .. } if w == why);
        assert_eq!(events.iter().filter(broke).count(), 1, "{why}: {events:?}");
        assert!(s.snapshot().actors[0].at.distance(vec2(37.4, -5.6)) < 12.);
        assert_eq!(fighter(&s, 0).gear.runes(), [50; 7]);
    }
}
/// Whoever stands near sees the cast and how far it is, and can step out in time.
#[test]
fn others_see_a_teleport_coming() {
    let at = vec2(37.4, -5.6);
    let mut server = Server::river(&[part(at, &["S01"]), part(at + vec2(1.5, 0.), &[])]);
    for f in &mut server.stage().1.fighters[..2] {
        (f.circles, f.party) = (1, 1);
    }
    let mut bots = Bots::default();
    bots.add(
        0,
        Temper::default(),
        1,
        Box::new(Act(|_: &View, o: &mut Orders| o.hands = teleport(0, true))),
    );
    let brain = Act(move |view: &View, o: &mut Orders| {
        let coming = view
            .others
            .iter()
            .find(|p| p.id == 0)
            .and_then(|p| p.teleporting);
        if coming.is_some_and(|t| t.party && t.share > 0.3) {
            o.go(at + vec2(7., 0.), 0.3, false);
        }
    });
    bots.add(1, Temper::default(), 2, Box::new(brain));
    run(&mut server, &mut bots, 200, |_| ());
    let castle = crate::sim::teleport::CIRCLES[0].at;
    let far = |id: usize| server.snapshot().actors[id].at.distance(castle);
    assert!(far(0) < 1. && far(1) > 20., "{} {}", far(0), far(1));
}
