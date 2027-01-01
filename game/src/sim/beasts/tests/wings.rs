use super::{keys::Led, *};
use crate::bots::{Bots, NO_WORDS, To};
use crate::sim::ails::Ail;

#[test]
fn wings_each_control_works_in_a_possessed_body() {
    for kind in [
        Beast::Pigeon,
        Beast::Parrot,
        Beast::Owl,
        Beast::Bear,
        Beast::Crab,
    ] {
        for i in 0..kind.row().moves.len() {
            super::keys::try_it(kind, i);
        }
    }
}

pub(super) fn exercise(mut t: Led, which: Wing, key: Button) {
    let from = t.me().at;
    match which {
        Wing::Guard => {
            let kind = t.me().kind.beast().unwrap();
            let loss = |guard: bool, side: f32| {
                let mut t = Led::possessed(kind, &["A01"]);
                if kind == Beast::Skeleton {
                    super::keys::arm(&mut t.s, &["A01", "H01"]);
                }
                t.put(from + Vec2::X * 1.25 * side);
                t.key = guard.then_some(key);
                t.wait(25);
                assert_eq!(t.play().fighters[0].blocking(), guard);
                t.them = Pad {
                    aim: from,
                    ground: from,
                    action: Some(Action::Sword),
                    ..Default::default()
                };
                t.wait(40);
                whole(kind) - t.me().hp
            };
            assert!(loss(false, 1.) > 5.);
            assert_eq!(loss(true, 1.), 0.);
            assert!(loss(true, -1.) > 5.);
        }
        Wing::Step => {
            for side in [-1., 1.] {
                let mut t = Led::possessed(Beast::Crab, &[]);
                t.go = Vec2::Y * side;
                t.tap(key);
                t.go = Vec2::ZERO;
                assert_eq!(t.body().act.unwrap().clip, Clip::Dash);
                assert!(t.until(100, |t| t.is_at(Place::Ground)));
                let travel = t.me().at - from;
                assert!(travel.x.abs() < 0.05 && travel.y * side > 1.5, "{travel}");
                t.tap(key);
                assert!(t.body().act.is_none());
            }
        }
        Wing::Roar => {
            let mut far = Led::possessed(Beast::Bear, &[]);
            far.put(from + Vec2::X * 5.2);
            far.tap(key);
            assert!(!far.until(160, |t| t.play().fighters[1].ails.has(Ail::Falter)));
            t.put(from + Vec2::X * 3.);
            t.key = Some(key);
            let hit = Beast::Bear.model().hits(Clip::Roar)[0];
            t.wait((hit / DT) as usize - 1);
            assert!(!t.play().fighters[1].ails.has(Ail::Falter));
            assert!(t.until(2, |t| t.play().fighters[1].ails.has(Ail::Falter)));
            assert_eq!(t.play().fighters[1].ails.get(Ail::Falter).unwrap().by, 0);
            t.them.action = Some(Action::Punch);
            t.wait(20);
            assert!(t.play().fighters[1].gesture.action.is_none());
            assert!(t.until(90, |t| t.play().fighters[1].gesture.action
                == Some(Action::Punch)));
            assert!(!t.play().fighters[1].ails.has(Ail::Falter));
        }
        Wing::Repeat => {
            let mut bots = Bots::default();
            t.put(from + Vec2::X * 2.);
            let s = t.s.snapshot();
            assert_eq!(bots.speak(s, 0, "arbitrary", To::Near), Err(NO_WORDS));
            bots.speak(s, 1, "  Hello\nthere ", To::Near).unwrap();
            bots.bonds
                .parties
                .gather(vec!["Two".into(), "Three".into()]);
            bots.speak(s, 1, "secret", To::Party(None)).unwrap();
            assert_eq!(bots.spoken.len(), 2);
            t.tap(key);
            assert_eq!(t.body().act.unwrap().clip, Clip::Talk);
            bots.pads(t.s.snapshot());
            let echo = bots.spoken.back().unwrap();
            assert_eq!((echo.by, echo.text.as_str()), (0, "Hello there"));
            assert!(!echo.party && !echo.signal && echo.place.is_none());
            assert_eq!(echo.heard, [1]);
            assert_eq!(echo.leader, Some(2));
            assert!(t.until(250, |t| t.is_at(Place::Ground)));
            t.wait(30);
            t.tap(key);
            bots.pads(t.s.snapshot());
            assert_eq!(bots.spoken.len(), 3);
        }
    }
}

#[test]
fn wings_only_the_hearing_parrot_repeats_once_in_the_wild() {
    let mut t = Led::new(Beast::Parrot, &[]);
    let at = t.me().at;
    t.put(at + Vec2::X * 6.);
    t.seat(2, at - Vec2::X * 6., 0.);
    t.s.loose(Beast::Parrot, &[0, 2]);
    let mut bots = Bots::default();
    bots.speak(t.s.snapshot(), 1, "Good morning", To::Near)
        .unwrap();
    for _ in 0..300 {
        let pads = bots.pads(t.s.snapshot());
        t.s.play_step(pads);
    }
    assert_eq!(bots.spoken.len(), 2);
    let echo = bots.spoken.back().unwrap();
    assert_eq!((echo.by, echo.text.as_str()), (0, "Good morning"));
    assert!(echo.heard.contains(&1));
}

#[test]
fn wings_an_expired_or_previous_lifes_line_is_forgotten() {
    for expired in [false, true] {
        let mut t = Led::possessed(Beast::Parrot, &[]);
        let mut bots = Bots::default();
        t.put(t.me().at + Vec2::X * 2.);
        bots.speak(t.s.snapshot(), 1, "Old", To::Near).unwrap();
        if expired {
            t.wait(750);
        } else {
            t.s.stage().1.fighters[0].life += 1;
        }
        t.tap(Button::Right);
        assert_eq!(t.body().act.unwrap().clip, Clip::Talk);
        bots.pads(t.s.snapshot());
        assert_eq!(bots.spoken.len(), 1);
    }
}

#[test]
fn the_possessed_owl_comes_down_silently_and_hits_with_its_talons() {
    let mut t = Led::possessed(Beast::Owl, &[]);
    t.bring(Place::Air);
    let from = t.me().at;
    t.aim = from + Vec2::X * 3.5;
    t.put(t.aim);
    t.tap(Button::Left);
    assert!(t.until(140, |t| t.body().act.is_some_and(|a| a.clip == Clip::Dive)));
    let hit = Beast::Owl.model().hits(Clip::Dive)[0];
    while t.body().act.unwrap().time < hit - DT * 1.5 {
        assert!(t.body().silent() && t.play().cries.is_empty());
        let scene = mind::Scene::of(t.s.snapshot());
        assert_eq!(scene.people.iter().find(|p| p.id == 0).unwrap().speed, 0.);
        assert_eq!(t.other().hp, 100.);
        t.tick();
    }
    assert!(t.until(2, |t| t.other().hp < 100.));
    assert!(t.me().at.x > from.x + 2.);
    assert!(
        t.play()
            .touches
            .iter()
            .any(|h| h.by == 0 && h.id == 1 && h.with == Action::Natural(Talons))
    );
    assert!(t.until(100, |t| t.is_at(Place::Ground)));
}
