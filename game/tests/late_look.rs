//! Somebody who comes in the middle of an effect sees it as those do who have watched from its start.
use bellward_effects::{
    Frame, Vertex,
    sim::{
        Action, LIVE, Pad, Server, WORLD,
        beasts::{Beast, Button},
        items,
        teleport::CIRCLES,
    },
};
use glam::Vec2;

/// Two people who face each other, with these things on them. Everybody else is far away.
fn pair(far: f32, things: [&[&str]; 2]) -> Server {
    let mut s = Server::grounds(35);
    let (actors, play) = s.stage();
    play.items.clear();
    for (i, a) in actors.iter_mut().enumerate() {
        a.at = Vec2::new(16., 10. + i as f32);
    }
    for id in 0..2 {
        let side = if id == 0 { 1. } else { -1. };
        (actors[id].at, actors[id].dir) = (Vec2::new(-1.6 - side * far / 2., 3.8), Vec2::X * side);
        let f = &mut play.fighters[id];
        f.gear = Default::default();
        for thing in things[id] {
            f.gear.equip(items::index(thing).unwrap());
        }
        f.wet = 5.;
    }
    s
}
/// Every corner of what flies, glows and lies there, for two painters.
fn apart(a: &Frame, b: &Frame) -> Option<String> {
    let far = |a: &[Vertex], b: &[Vertex]| {
        a.len() != b.len()
            || (a.iter().zip(b)).any(|(a, b)| {
                let pairs = a.position.iter().zip(&b.position);
                pairs
                    .chain(a.color.iter().zip(&b.color))
                    .any(|(a, b)| (a - b).abs() > 0.002)
            })
    };
    let gas = a.plumes.len() != b.plumes.len()
        || (a.plumes.iter().zip(&b.plumes))
            .any(|(a, b)| a.at.distance(b.at) > 0.002 || (a.cover - b.cover).abs() > 0.002);
    let what = [
        (gas, "gas", a.plumes.len(), b.plumes.len()),
        (far(&a.fx, &b.fx), "light", a.fx.len(), b.fx.len()),
        (
            far(&a.solid, &b.solid),
            "solid",
            a.solid.len(),
            b.solid.len(),
        ),
        (a.gusts != b.gusts, "gusts", 0, 0),
        (a.whirls != b.whirls, "whirls", 0, 0),
    ];
    let what: Vec<_> = (what.iter().filter(|w| w.0))
        .map(|w| format!("{} {} and {}", w.1, w.2, w.3))
        .collect();
    (!what.is_empty()).then(|| what.join(", "))
}
/// Runs a scene. At each of these ticks a newcomer paints its first picture beside the one who watches.
fn newcomers(
    mut s: Server,
    ticks: std::ops::Range<u32>,
    mut pads: impl FnMut(&mut Server, u32) -> Vec<Pad>,
) -> Vec<(u32, String)> {
    let (mut watcher, mut out) = (Frame::default(), vec![]);
    for t in 0..ticks.end {
        let pads = pads(&mut s, t);
        s.play_step(pads);
        watcher.cam.update(LIVE, s.snapshot());
        watcher.paint(s.snapshot());
        if ticks.contains(&t) && t % 3 == 0 {
            let mut fresh = Frame::default();
            fresh.cam = watcher.cam;
            fresh.paint(s.snapshot());
            out.extend(apart(&watcher, &fresh).map(|what| (t, what)));
        }
    }
    out
}
fn toward(s: &Server, id: usize) -> Pad {
    let at = s.snapshot().actors[1 - id].at;
    Pad {
        aim: at,
        ground: at,
        power: 3,
        ..Pad::default()
    }
}

#[test]
fn an_element_on_oneself() {
    for element in [1, 4] {
        let late = newcomers(pair(6., [&["G02"], &[]]), 11..50, |s, t| {
            let own = (t == 10).then_some(element);
            vec![
                Pad {
                    own,
                    ..toward(s, 0)
                },
                Pad::default(),
            ]
        });
        assert!(late.is_empty(), "{element}: {late:?}");
    }
}
/// The mist over the grass keeps what it knows of the ground, so only the cloth is compared.
#[test]
fn the_wind_of_ones_own_in_the_cloth() {
    let late = newcomers(pair(6., [&["G02"], &[]]), 11..50, |s, t| {
        let own = (t == 10).then_some(5);
        vec![
            Pad {
                own,
                ..toward(s, 0)
            },
            Pad::default(),
        ]
    });
    println!("own wind: {late:?}");
    assert!(!late.iter().any(|l| l.1.contains("whirls")), "{late:?}");
}
/// The third blow at tick 67 is left out: the rules add it to the one before, and a newcomer sees both as one.
#[test]
fn a_blow_a_block_and_a_shield_that_breaks() {
    for shield in ["H01", "H03"] {
        for spent in [false, true] {
            let kit: [&[&str]; 2] = [&[shield, "A03"], &["A03"]];
            let mut broke = false;
            let late = newcomers(pair(1.15, kit), 24..66, |s, t| {
                // `stage` moves the clock on, so it is only used before anything happens.
                if t < 12 {
                    let f = &mut s.stage().1.fighters[0];
                    (f.endless, f.stamina) = (!spent, if spent { 6. } else { f.stamina });
                }
                let play = s.snapshot().play.as_ref().unwrap();
                broke |= (play.cues.iter())
                    .any(|c| matches!(c.kind, bellward_effects::sim::play::CueKind::Break));
                let does = |on: bool, a| on.then_some(a);
                vec![
                    Pad {
                        action: does(t >= 10, Action::Block),
                        ..toward(s, 0)
                    },
                    Pad {
                        action: does(t >= 22, Action::Sword),
                        ..toward(s, 1)
                    },
                ]
            });
            assert_eq!(broke, spent, "{shield}");
            assert!(late.is_empty(), "{shield} {spent}: {late:?}");
        }
    }
}
/// A newcomer finds the ridge over the scorpion at once. The track from before they do not know.
#[test]
fn a_run_under_the_sand() {
    let mut s = pair(7., [&[], &[]]);
    s.become_beast(Beast::Scorpion);
    let (actors, _) = s.stage();
    (actors[0].at, actors[0].dir) = (Vec2::new(-5.1, 3.8), Vec2::X);
    let late = newcomers(s, 30..70, |s, t| {
        let press = (10..40).contains(&t).then_some(Button::One);
        vec![
            Pad {
                press,
                ..toward(s, 0)
            },
            Pad::default(),
        ]
    });
    println!("run: {late:?}");
    assert!(!late.iter().any(|l| l.1.contains("gas")), "{late:?}");
}
#[test]
fn a_teleport_of_a_party() {
    let find = |name: &str| CIRCLES.iter().position(|c| c.name == name).unwrap();
    let (here, to) = (find("Castle"), find("Bridge"));
    for stops in [None, Some(100)] {
        let mut s = Server::world();
        let (actors, play) = s.stage();
        for i in 0..2 {
            let at = CIRCLES[here].at + Vec2::new(1.9 - 1.5 * i as f32, 0.5);
            (actors[i].at, actors[i].lift) = (at, WORLD.stand(at, 0.));
            let f = &mut play.fighters[i];
            (f.circles, f.endless, f.party) = (u32::MAX, true, 1);
            f.gear.pack.extend([items::Thing::new(CIRCLES[to].tablet)]);
        }
        let mut seen = 0;
        let late = newcomers(s, 1..230, |s, t| {
            seen += usize::from(s.snapshot().actors[0].at.distance(CIRCLES[to].at) < 8.);
            let mut p = [Pad::default(); 2];
            if t == 0 {
                let tablet = CIRCLES[to].tablet;
                p[0].pick = Some(items::Pick::Travel {
                    tablet,
                    party: true,
                });
            }
            if stops.is_some_and(|stop| t >= stop) {
                p[0].movement = Vec2::NEG_X;
            }
            p.to_vec()
        });
        assert_eq!(seen > 0, stops.is_none());
        println!("teleport {stops:?}: {late:?}");
        assert!(!late.iter().any(|l| l.1.contains("gas")), "{late:?}");
    }
}
