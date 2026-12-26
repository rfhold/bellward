#![cfg(feature = "minds")]

use bellward_effects::{
    link::moment::Moment,
    sim::{
        Beast, Body, Button, Loose, Pad, Part, Server, WORLD,
        beasts::Clip,
        foot,
        items::{self, Page, Pick, Thing},
        start::START,
    },
};
use glam::Vec2;

fn book() -> Thing {
    let mut book = Thing::new(items::index("G02").unwrap());
    book.pages = vec![Page::new("X06"), Page::new("X06")];
    book.pages[0].uses = 3;
    book.rest = 321;
    book
}

fn in_flight() -> (Server, Thing) {
    let part = |at| Part {
        name: "One".into(),
        at,
        dir: Vec2::X,
        human: 0,
        kit: vec![],
        runes: 0,
        skills: Default::default(),
    };
    let mut s = Server::river(&[part(START - Vec2::X * 3.), part(START)]);
    s.loose(Beast::Raven, &[1]);
    let (actors, play) = s.stage();
    assert!(play.mark(0, true));
    let at = actors[1].at + Vec2::X * Beast::Raven.model().tip(Clip::Snatch).unwrap();
    play.items = vec![Loose {
        at,
        lift: actors[1].lift,
        thing: book(),
    }]
    .into();
    let mut pad = Pad {
        aim: at,
        pick: Some(Pick::Possess(Some(1))),
        ..Default::default()
    };
    s.play_step([pad]);
    assert_eq!(s.snapshot().leads(0), 1);
    pad.pick = None;
    for key in [Button::Right, Button::Space] {
        pad.press = Some(key);
        s.play_step([pad]);
        pad.press = None;
        for _ in 0..120 {
            s.play_step([pad]);
        }
    }
    assert!(s.snapshot().actors[1].lift > 2.);
    let play = s.snapshot().play.as_ref().unwrap();
    assert!(play.items.is_empty());
    let held = play.fighters[1]
        .beast
        .as_ref()
        .unwrap()
        .holds
        .as_ref()
        .unwrap();
    let mut expected = book();
    assert!((1..expected.rest).contains(&held.rest));
    expected.rest = held.rest;
    assert_eq!(held, &expected);
    (s, expected)
}

fn check_save(s: &Server, expected: &Thing) {
    let m = Moment::of(s.snapshot(), &Default::default(), &Default::default());
    let bytes = serde_json::to_vec(&m).unwrap();
    let m: Moment = serde_json::from_slice(&bytes).unwrap();
    let (s, ..) = m.wake(vec![], 0);
    let play = s.snapshot().play.as_ref().unwrap();
    let mut books = play.items.iter().filter(|l| l.item == expected.item);
    let l = books.next().expect("the stolen book");
    assert_eq!(&l.thing, expected);
    assert!(books.next().is_none());
    assert!(foot::walkable(l.at));
    assert!((WORLD.stand(l.at, 0.) - l.lift).abs() < 0.05);
    assert!(play.reachable(l.at, l.lift).is_some());
}

#[test]
fn saving_in_flight_leaves_one_book_on_the_ground() {
    let (s, held) = in_flight();
    check_save(&s, &held);
    assert!(s.snapshot().play.as_ref().unwrap().items.is_empty());
}

#[test]
fn a_raven_killed_in_flight_leaves_the_book_once() {
    let (mut s, mut held) = in_flight();
    s.stage().0[1].hp = 0.;
    check_save(&s, &held);
    s.play_step([Pad::default()]);
    let play = s.snapshot().play.as_ref().unwrap();
    assert!(play.fighters[1].beast.as_ref().unwrap().holds.is_none());
    assert!((held.rest - 1..=held.rest).contains(&play.items[0].rest));
    held.rest = play.items[0].rest;
    assert_eq!(play.items[0].thing, held);
    check_save(&s, &held);
    for _ in 0..440 {
        s.play_step([Pad::default()]);
    }
    assert_eq!(s.snapshot().actors[1].kind, Body::Gone);
    held.rest = 0;
    check_save(&s, &held);
}
