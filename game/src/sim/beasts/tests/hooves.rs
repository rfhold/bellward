use super::*;
use crate::sim::beasts::tests::keys::Led;

#[test]
fn an_ibex_bounds_onto_a_ledge_too_high_to_walk_up() {
    let mut t = Led::outside(Beast::Ibex);
    for building in TOWN.iter().filter(|b| b.is_building()) {
        for i in -12..=12 {
            for j in -12..=12 {
                let from = building.middle() + vec2(i as f32, j as f32) * 0.6;
                let base = WORLD.stand(from, 0.);
                if !WORLD.room(from, base) || land::depth(from) > 0. {
                    continue;
                }
                for way in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                    let to = from + way * 2.;
                    let high = WORLD.floor(to, base + 1.5);
                    if high < base + 0.7
                        || !WORLD.room(to, high)
                        || WORLD.slide(from, to, base).0.distance(to) < 0.4
                        || (0..=10).any(|k| !WORLD.room(from + way * (k as f32 * 0.2), base + 1.5))
                    {
                        continue;
                    }
                    t.seat(0, from, base);
                    t.s.stage().0[0].dir = way;
                    t.aim = to;
                    t.tap(Button::Space);
                    t.wait(145);
                    if t.me().at.distance(to) < 0.4 && (t.me().lift - high).abs() < 0.05 {
                        return;
                    }
                }
            }
        }
    }
    panic!("no ledge reached");
}

#[test]
fn a_wall_stops_the_flash_and_the_charge() {
    let pairs = crate::sim::beasts::tests::places::walls(2., 2., 1.);
    for kind in [Beast::Unicorn, Beast::Bull] {
        let mut t = Led::outside(kind);
        let &(from, target) = pairs
            .iter()
            .find(|(p, q)| {
                if !WORLD.room(*q, 0.) || p.distance(*q) > 6. {
                    return false;
                }
                t.stand(*p);
                t.seat(1, *q, 0.);
                t.tick();
                t.me().at.distance(*p) < 0.1 && t.other().at.distance(*q) < 0.1
            })
            .unwrap();
        t.aim = target;
        t.s.stage().0[0].dir = (target - from).normalize();
        t.tap(Button::Right);
        assert!(t.body().act.is_some());
        for _ in 0..170 {
            t.tick();
            assert!(!t.play().fighters[1].ails.has(Ail::Blind));
            assert_eq!(t.other().hp, 100.);
            assert!(t.me().at.distance(target) > 1.5);
        }
    }
}

#[test]
fn cattle_answer_a_hit_and_a_bull_runs_down_the_attacker() {
    let at = vec2(-8., 10.);
    for (kind, d, name) in [(Beast::Cow, 1.8, "butt"), (Beast::Bull, 7., "charge")] {
        let mut w = Wild::new(&[at + Vec2::X * d], kind, &[at]);
        w.wait(40);
        assert!(!w.fights(1));
        w.hurt(0, 1);
        assert!(w.until(45, |w| w.act(1) == Some(name)));
        assert!(w.until(180, |w| w.blow(1, 0).is_some()));
    }
}

#[test]
fn a_bull_stomps_at_somebody_behind_it() {
    let at = vec2(-8., 10.);
    let mut w = Wild::new(&[at - Vec2::X * 1.5], Beast::Bull, &[at]);
    w.hurt(0, 1);
    assert!(w.until(15, |w| w.act(1) == Some("stomp")));
    assert!(w.until(90, |w| w.blow(1, 0) == Some(Action::Natural(Natural::Slam))));
}

#[test]
fn a_goat_waits_for_a_turned_back() {
    let at = vec2(-8., 10.);
    let mut w = Wild::new(&[at + Vec2::X * 4.], Beast::Goat, &[at]);
    w.pads[0].aim = at;
    w.stage().0[0].dir = -Vec2::X;
    w.wait(60);
    assert!(!w.fights(1));
    w.pads[0].aim = at + Vec2::X * 9.;
    assert!(w.until(260, |w| w.blow(1, 0)
        == Some(Action::Natural(Natural::Butt))));
}

#[test]
fn shy_hooves_escape_and_answer_a_close_hit() {
    let at = vec2(-8., 10.);
    for (kind, name) in [(Beast::Horse, "burst"), (Beast::Ibex, "leap")] {
        let mut w = Wild::new(&[at - Vec2::X * 4.], kind, &[at]);
        assert!(w.until(60, |w| w.act(1) == Some(name)), "{kind:?}");
    }
    for (kind, side, name) in [
        (Beast::Ibex, 1., "butt"),
        (Beast::Horse, 1., "rear"),
        (Beast::Horse, -1., "kick"),
    ] {
        let mut w = Wild::new(&[at + Vec2::X * side], kind, &[at]);
        w.hurt(0, 1);
        assert!(w.until(45, |w| w.act(1) == Some(name)), "{name}");
    }
}

#[test]
fn a_unicorn_attacks_without_provocation_and_heals_its_wounds() {
    let at = vec2(-8., 10.);
    let mut w = Wild::new(&[at + Vec2::X * 5.], Beast::Unicorn, &[at]);
    assert!(w.until(200, |w| w.play().fighters[0].ails.has(Ail::Blind)));
    assert!(w.until(500, |w| w.blow(1, 0).is_some()));
    w.stage().0[1].hp = 400.;
    assert!(w.until(700, |w| w.s.snapshot().actors[1].hp > 410.));
}

#[test]
fn a_unicorn_kick_throws_a_character_off_their_feet() {
    let mut t = Led::possessed(Beast::Unicorn, &[]);
    let at = t.me().at - Vec2::X * 1.5;
    t.put(at);
    t.aim = at;
    t.tap(Button::One);
    assert!(t.until(70, |t| t.play().fighters[1].doll.is_some()));
    t.wait(40);
    assert!(t.other().at.distance(at) > 0.8);
}

/// How long a bull runs, in ticks, while its foe stands at `aside`.
fn gallops(w: &mut Wild, aside: Vec2) -> usize {
    let runs = |w: &Wild| w.mob(1).playing(Clip::Charge).is_some();
    assert!(w.until(400, runs), "it never charges");
    let mut ticks = 1;
    while w.mob(1).playing(Clip::Charge).is_some() {
        // Whoever stood there is out of its way by now.
        w.seat(0, aside);
        w.tick();
        ticks += 1;
    }
    ticks
}
#[test]
fn a_wild_bull_runs_as_far_as_its_foe_is_away() {
    let mut all = vec![];
    for far in [4., 14.] {
        let at = vec2(-14., 12.);
        let mut w = Wild::new(&[at + Vec2::X * far], Beast::Bull, &[at]);
        w.hurt(0, 1);
        all.push(gallops(&mut w, vec2(0., -19.)));
    }
    assert!(all[1] > all[0] + 30, "{all:?} ticks");
    // One that somebody leads always runs two strides.
    let mut t = Led::new(Beast::Bull, &[]);
    t.seat(1, vec2(-18., -18.), 0.);
    t.aim = t.me().at + Vec2::X * 14.;
    t.tap(Button::Right);
    let mut ticks = 0;
    for _ in 0..300 {
        t.tick();
        ticks += usize::from(t.body().playing(Clip::Charge).is_some());
    }
    assert!((60..=68).contains(&ticks), "{ticks} ticks");
}
/// A bull that has just run into a tree, its foe behind that, and the place of the tree.
fn rammed() -> (Wild, Vec2) {
    let mut s = Server::crowd(5, &[part("One", AT, &[]), part("Two", AT, &[])]);
    let mut trees = s.snapshot().actors.iter().filter(|a| a.kind == Body::Post);
    let fits = |a: &&Actor| a.hp > 0. && (1.0..14.).contains(&a.at.y) && a.at.x.abs() < 14.;
    let tree = trees.find(fits).expect("no tree").at;
    bare(&mut s, Some(tree));
    let side = Vec2::X * if tree.x > 0. { -1. } else { 1. };
    let (actors, play) = s.stage();
    for (id, at) in [(0, tree + side * 1.6), (1, tree + side * 9.)] {
        actors[id].at = at;
        play.fighters[id].previous_at = at;
    }
    let mut w = Wild::of(s, 1, Beast::Bull, 1);
    w.hurt(0, 1);
    // Its foe has gone behind the tree.
    gallops(&mut w, tree - side * 3.);
    (w, tree)
}
#[test]
fn a_bull_that_runs_into_a_tree_stands_dazed() {
    let (mut w, tree) = rammed();
    let dazed = w.play().fighters[1].stagger;
    assert!(w.at(1).distance(tree) < 2.5, "it never got to the tree");
    assert!(dazed > 90, "dazed for {dazed} ticks");
    // It does nothing while it is.
    for _ in 0..90 {
        w.tick();
        assert_eq!(w.act(1), None);
    }
}
#[test]
fn a_dazed_bull_neither_walks_nor_turns_for_two_seconds_and_can_be_hit() {
    let (mut w, _) = rammed();
    let bull = |w: &Wild| w.s.snapshot().actors[1];
    let start = bull(&w);
    let mut ticks = 0;
    loop {
        if ticks == 60 {
            assert!(bull(&w).hp == start.hp && bull(&w).at.distance(start.at) < 0.06);
            let mob = w.mob(1);
            let shown = mob.playing(Clip::Dazed).is_some();
            assert_eq!(shown, mob.model().has(Clip::Dazed));
            // Its foe comes round to its flank and strikes.
            w.arm(0, &["A01"]);
            w.seat(0, start.at + start.dir.perp() * (start.radius() + 1.));
            w.pads[0] = Pad {
                aim: start.at,
                action: Some(Action::Sword),
                ..Default::default()
            };
        }
        w.tick();
        ticks += 1;
        // In the tick in which it comes to it may strike again.
        if w.play().fighters[1].stagger == 0 {
            break;
        }
        assert_eq!((w.act(1), bull(&w).dir), (None, start.dir), "tick {ticks}");
    }
    assert_eq!(ticks, 120);
    assert!(bull(&w).hp < start.hp);
    assert!(w.until(90, |w| w.act(1).is_some()), "it never strikes back");
}
#[test]
fn a_unicorn_blinds_its_foe_and_then_runs_at_them() {
    let at = vec2(-10., 12.);
    let mut w = Wild::new(&[at + Vec2::X * 6.], Beast::Unicorn, &[at]);
    let (mut moves, mut before) = (vec![], None);
    for _ in 0..1500 {
        w.tick();
        let now = w.act(1);
        if now != before {
            moves.extend(now);
        }
        before = now;
    }
    let after = |m: &[&str]| m[0] == "flash" && m[1] == "lance";
    assert!(moves.windows(2).any(after), "{moves:?}");
}
#[test]
fn a_hit_ends_the_healing_of_a_wild_unicorn() {
    let at = vec2(-10., 12.);
    let mut w = Wild::new(&[at + Vec2::X * 9.], Beast::Unicorn, &[at]);
    let most = whole(Beast::Unicorn);
    w.stage().0[1].hp = most * 0.4;
    let heals = |w: &Wild| w.act(1) == Some("heal");
    let mut healed = false;
    for _ in 0..3000 {
        // They keep off.
        let away = w.at(0) - w.at(1);
        let near = away.length() < 8.;
        w.pads[0].movement = if near {
            Vec2::from_angle(0.8).rotate(away).normalize_or(Vec2::X)
        } else {
            Vec2::ZERO
        };
        w.tick();
        healed = heals(&w);
        if healed {
            break;
        }
    }
    assert!(healed, "it never heals");
    let (actors, play) = w.stage();
    let (me, n) = (actors[1], play.balance.clone());
    play.fighters[1].jolt(&me, most * 0.02, 10_000, &n);
    w.tick();
    assert!(heals(&w), "a scratch stops it");
    let (_, play) = w.stage();
    play.fighters[1].jolt(&me, most * 0.05, 10_001, &n);
    w.tick();
    assert!(!heals(&w), "it heals on");
}
