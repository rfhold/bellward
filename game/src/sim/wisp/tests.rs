//! A light that nothing stops and nothing touches, and the body that comes back.
use super::*;
use crate::{
    draw::rand,
    sim::possess::{
        End, Why,
        tests::{Scene, part},
    },
};
use glam::vec2;

const LIGHT: Pick = Pick::Wisp { dark: false };

#[test]
fn a_hidden_light_leaves_no_trace_for_the_other_window() {
    let lights = |id, dark| {
        let mut w = Scene::field(&[part(Vec2::ZERO, &[]), part(Vec2::X * 2., &[])]);
        assert!(w.s.stage().1.mark(id, true));
        let wish = Pick::Wisp { dark };
        w.wish(id, wish);
        assert_eq!(w.play().cues.is_empty(), dark);
        w.wait(60);
        let mut frame = crate::draw::Frame::default();
        frame.cam.follow(w.s.snapshot());
        frame.cam.update(crate::LIVE, w.s.snapshot());
        frame.paint(w.s.snapshot());
        w.wish(id, wish);
        assert_eq!(w.play().cues.is_empty(), dark);
        frame.uniforms[3][2]
    };
    assert_eq!(lights(1, false), lights(1, true) + 1.);
    assert_eq!(lights(0, false), lights(0, true));
}

#[cfg(feature = "minds")]
#[test]
fn a_wisp_lands_and_reopens_under_the_surface_crowd() {
    use crate::{link::moment::Moment, terrain::cave};
    let first = part(start::START, &["A01"]);
    let mut other = part(start::START + Vec2::X * 3., &[]);
    other.name = "Two".into();
    let parts = vec![first, other];
    let mut w = Scene::river(&parts);
    let at = cave::HALL;
    for (id, height) in [cave::FLOOR, 0.].into_iter().enumerate() {
        let (a, f) = w.body(id);
        (a.at, a.lift, f.previous_at) = (at, height, at);
    }
    w.wish(0, LIGHT);
    assert!(w.f(0).wisp.is_some());
    let save = Moment::of(w.s.snapshot(), &Default::default(), &Default::default());
    let body = &save.people["One"];
    assert_eq!((body.at, body.height), (at, cave::FLOOR));
    let (s, ..) = save.wake(parts, 2);
    let restored = s.snapshot().actors[0];
    assert_eq!((restored.at, restored.lift), (at, cave::FLOOR));
    w.wish(0, LIGHT);
    assert_eq!((w.p(0).at, w.p(0).lift), (at, cave::FLOOR));
    w.wish(0, LIGHT);
    let p = w.body(1).0;
    (p.at, p.lift) = (at, cave::FLOOR);
    w.tick();
    w.wish(0, LIGHT);
    assert_eq!(w.p(0).lift, cave::FLOOR);
    assert!(w.p(0).at.distance(w.p(1).at) >= 1.2);
}

#[cfg(feature = "minds")]
#[test]
fn saving_a_wisp_keeps_the_body_that_would_land_here() {
    use crate::link::moment::Moment;
    let mut w = Scene::river(&[part(start::START, &["A01"])]);
    w.body(0).0.hp = 61.;
    w.wish(0, LIGHT);
    w.body(0).0.at = WORLD.low;
    let save = Moment::of(w.s.snapshot(), &Default::default(), &Default::default());
    let body = &save.people["One"];
    assert!(w.f(0).wisp.is_some() && w.p(0).kind == Body::Gone);
    assert!(body.ghost.is_none() && body.pose.is_none());
    assert!(foot::walkable(body.at) && depth_at(body.at, body.height) == 0.);
    w.wish(0, LIGHT);
    let back = w.p(0);
    assert_eq!(
        (body.at, body.height, body.health),
        (back.at, back.lift, 61.)
    );
}

#[test]
fn a_wisp_flies_through_walls_as_fast_as_it_should() {
    let start = start::START;
    let mut w = Scene::river(&[part(start, &[])]);
    let lift = w.p(0).lift;
    let inside = |p: Vec2| p.clamp(WORLD.low, WORLD.high) == p;
    let ways = (0..360).map(|k| Vec2::from_angle((k as f32).to_radians()));
    let wall = |d: Vec2| WORLD.reach(start, d, 30., lift).map(|hit| hit.0);
    let way = ways
        .filter(|d| inside(start + *d * 60.))
        .find(|d| wall(*d).is_some());
    let way = way.expect("no wall near the start");
    w.wish(0, LIGHT);
    assert!(w.f(0).wisp.is_some() && w.p(0).kind == Body::Gone);
    w.pads[0].movement = way;
    w.wait(60);
    let from = w.p(0).at;
    w.wait(60);
    let far = w.p(0).at - from;
    println!(
        "{:.2} m in a second, a wall after {:.1} m",
        far.length(),
        wall(way).unwrap()
    );
    assert!((far.length() - PACE).abs() < 0.2 && far.normalize().dot(way) > 0.9999);
    assert!(w.p(0).at.distance(start) > wall(way).unwrap() + 5.);
    // It stops as quickly.
    w.pads[0].movement = Vec2::ZERO;
    w.wait(60);
    let there = w.p(0).at;
    w.wait(60);
    assert!(w.p(0).at.distance(there) < 0.1);
}
#[test]
fn nothing_touches_a_wisp_and_all_it_had_comes_back() {
    let at = vec2(-10., 12.);
    let mut w = Scene::field(&[
        part(at, &["A01", "H01"]),
        part(at + Vec2::X * 0.9, &["A01"]),
        part(at + Vec2::Y * 4., &[]),
    ]);
    w.s.loose(Beast::Wolf, &[2]);
    w.body(0).0.hp = 63.;
    let gear = format!("{:?}", w.f(0).gear);
    w.wish(0, LIGHT);
    let strike = Some(Action::Sword);
    (w.pads[1].aim, w.pads[1].ground, w.pads[1].action) = (at, at, strike);
    for t in 0..60 * 10 {
        w.body(1).0.hp = 100.;
        w.pads[1].action = strike.filter(|_| t % 40 < 20);
        w.tick();
        assert!(w.play().touches.iter().all(|t| t.id != 0 && t.by != 0));
    }
    assert_eq!(w.f(0).wisp.map(|w| w.health), Some(63.));
    w.pads[1].action = None;
    w.wish(0, LIGHT);
    let p = w.p(0);
    assert!(w.f(0).wisp.is_none());
    assert_eq!((p.kind, p.hp), (Body::Person, 63.));
    assert_eq!(format!("{:?}", w.f(0).gear), gear);
    // There is room for it.
    assert!((1..3).all(|i| w.p(i).at.distance(p.at) > 1.));
    w.pads[0].movement = -Vec2::X;
    w.wait(30);
    assert!(w.p(0).at.x < p.at.x - 0.5, "it cannot walk");
}
/// From over the sea, out of a wall, from the top of a tree.
#[test]
fn the_body_comes_back_on_free_ground_from_everywhere() {
    let mut w = Scene::river(&[part(start::START, &[])]);
    let mut far = 0f32;
    for k in 0..300 {
        w.wish(0, LIGHT);
        let at = WORLD.low + (WORLD.high - WORLD.low) * vec2(rand(k), rand(k + 5000));
        w.body(0).0.at = at;
        w.wish(0, LIGHT);
        let p = w.p(0);
        assert!(w.f(0).wisp.is_none() && p.kind == Body::Person && p.hp > 0.);
        assert!(foot::walkable(p.at) && WORLD.room(p.at, p.lift), "{at}");
        assert_eq!(depth_at(p.at, p.lift), 0., "{at}");
        far = far.max(p.at.distance(at));
        w.body(0).0.hp = 100.;
        w.wait(3);
        assert!(
            w.p(0).at.distance(p.at) < 0.05,
            "{} is no place to stand",
            p.at
        );
    }
    println!("at most {far:.0} m from the light");
}
#[test]
fn whoever_may_not_fly_is_told_why() {
    type Before = fn(&mut Scene);
    let cases: [(&str, Before, Why); 4] = [
        ("dead", |w| w.body(0).0.hp = 0., Why::Dead),
        (
            "no lantern",
            |w| w.body(0).1.gear.pack.clear(),
            Why::Missing,
        ),
        ("no mark", |w| w.body(0).1.admin = false, Why::Mark),
        ("frozen", |w| w.body(0).1.frozen = 1., Why::Helpless),
    ];
    for (name, before, why) in cases {
        let mut w = Scene::field(&[part(vec2(-8., 12.), &[])]);
        before(&mut w);
        w.wish(0, LIGHT);
        assert!(w.hears(0, Event::Refused(Refusal::Wisp(why))), "{name}");
        assert!(
            w.f(0).wisp.is_none() && w.p(0).kind == Body::Person,
            "{name}"
        );
    }
}
/// Its own body is out of reach meanwhile.
#[test]
fn a_wisp_can_lead_a_body_too() {
    let mut w = Scene::field(&[part(vec2(-14., 12.), &[]), part(vec2(0., 12.), &[])]);
    w.wish(0, LIGHT);
    w.lead(0, 1);
    assert!(w.f(0).trance == Some(1) && w.f(0).wisp.is_some());
    let (light, at) = (w.p(0).at, w.p(1).at);
    w.pads[0].movement = Vec2::X;
    w.wait(60);
    assert!(w.p(1).at.x > at.x + 2. && w.p(0).at.distance(light) < 0.1);
    w.wish(0, Pick::Possess(None));
    assert!(w.hears(0, Event::Woke(End::Wish)) && w.f(0).wisp.is_some());
    w.wait(30);
    assert!(w.p(0).at.x > light.x + 5.);
}

#[test]
fn no_light_comes_up_to_the_island_in_the_sky_or_down_from_it() {
    use crate::terrain::TERRAIN;
    let isle = TERRAIN.isle.as_ref().unwrap();
    let middle = (isle.low + isle.high) / 2.;
    for (from, way) in [
        (vec2(middle.x, isle.high.y + 6.), -Vec2::Y),
        (vec2(isle.low.x - 6., middle.y), Vec2::X),
        (crate::sim::bell::WAKE, Vec2::X),
        (crate::sim::bell::WAKE, Vec2::Y),
    ] {
        let mut w = Scene::river(&[part(start::START, &[])]);
        w.wish(0, LIGHT);
        w.body(0).0.at = from;
        let high = TERRAIN.sky(from);
        for _ in 0..1200 {
            w.s.play_step([Pad {
                movement: way,
                aim: from + way * 500.,
                ..Default::default()
            }]);
            assert_eq!(TERRAIN.sky(w.p(0).at), high, "{from} {way}: {}", w.p(0).at);
        }
        assert!(w.f(0).wisp.is_some() && w.p(0).at.distance(from) > 2.);
    }
}
