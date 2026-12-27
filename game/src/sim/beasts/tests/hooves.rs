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
