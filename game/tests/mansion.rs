//! The mansion: its master is at home in the great hall, comes through all rooms at the ground, and
//! nobody may hit him from a place where he cannot answer.
mod fixed;
use bellward_effects::{
    build::{Place, STOREY, TOWN},
    sim::{
        Body, Pad, Part, Server, WORLD,
        beasts::{Beast, HERDS},
        foot,
        play::Action,
    },
};
use glam::{Vec2, vec2};

/// Seconds of a fight.
const LONG: usize = 90;
/// Metres from which he strikes back at all: `Row::sight`. Farther off he only gets out of sight,
/// wherever the walls are.
const SIGHT: f32 = 44.;

fn house() -> &'static Place {
    TOWN.iter().find(|p| p.label == "mansion").unwrap()
}
/// A place in the plan, in cells.
fn cell(x: f32, z: f32) -> Vec2 {
    house().site.to_world(vec2(x, z) * 2.)
}
#[derive(Debug)]
struct Fight {
    hurt: f32,
    late: f32,
    /// When the archer lost health first, in seconds.
    answered: Option<f32>,
    near: f32,
    /// Where he ended.
    end: Vec2,
}
impl Fight {
    fn cheated(&self) -> bool {
        self.answered.is_none() && self.hurt > 0. && self.late > 0.
    }
}
/// Somebody who stands still on a floor at this height and shoots.
fn fight(at: Vec2, lift: f32) -> Fight {
    from(at, lift, None)
}
/// The same, with him at this place of the hall as it begins: somebody has lured him there.
fn from(at: Vec2, lift: f32, lured: Option<Vec2>) -> Fight {
    let mut s = Server::river(&[Part {
        name: "Ash".into(),
        at,
        dir: Vec2::X,
        human: 0,
        kit: vec!["C01", "D01"],
        runes: 0,
        skills: Default::default(),
    }]);
    s.endless(0, true);
    let actors = s.stage().0;
    (actors[0].at, actors[0].lift) = (at, WORLD.stand(at, lift));
    let dracula = Body::Beast(Beast::Dracula);
    let id = actors.iter().position(|a| a.kind == dracula).unwrap();
    if let Some(p) = lured {
        (actors[id].at, actors[id].lift) = (p, WORLD.stand(p, 0.));
    }
    let (me, whole) = (actors[0].hp, actors[id].hp);
    let mut out = Fight {
        hurt: 0.,
        late: 0.,
        answered: None,
        near: f32::MAX,
        end: Vec2::ZERO,
    };
    let mut half = whole;
    for t in 0..LONG * 60 {
        let to = s.snapshot().actors[id].at;
        s.play_step([Pad {
            aim: to,
            ground: to,
            power: 1,
            action: (t % 100 < 80).then_some(Action::Bow),
            ..Default::default()
        }]);
        let a = &s.snapshot().actors;
        out.near = out.near.min(a[id].at.distance(a[0].at));
        out.end = a[id].at;
        if t == LONG * 30 {
            half = a[id].hp;
        }
        if a[0].hp < me - 0.01 {
            out.answered = Some(t as f32 / 60.);
            break;
        }
    }
    let end = s.snapshot().actors[id].hp;
    (out.hurt, out.late) = (whole - end, half - end);
    out
}
fn all(places: &[(Vec2, f32)]) -> Vec<(Vec2, f32, Fight)> {
    fixed::numbers();
    let one = places.len().div_ceil(3).max(1);
    std::thread::scope(|scope| {
        let parts: Vec<_> = (places.chunks(one))
            .map(|some| {
                scope.spawn(move || {
                    let fights = some.iter().map(|&(p, y)| (p, y, fight(p, y)));
                    fights.collect::<Vec<_>>()
                })
            })
            .collect();
        parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
    })
}
#[test]
fn the_master_is_at_home_in_a_hall_that_he_can_cross() {
    let herd = HERDS.iter().find(|h| h.kind == Beast::Dracula).unwrap();
    assert!(house().inside(herd.at, 0) && herd.lift == 0.);
    assert!(herd.at.distance(cell(9.75, 8.)) < 1.);
    assert!(herd.spots.iter().all(|p| house().inside(*p, 0)));
    // Whoever stands in a corner of the hall is near enough for an answer.
    for (x, z) in [(4.3, 4.3), (14.7, 4.3), (14.7, 12.7), (4.3, 12.7)] {
        assert!(cell(x, z).distance(herd.at) < SIGHT);
    }
}
#[test]
fn every_gate_lets_a_party_through() {
    for (x, z, along) in [
        (6., 17., Vec2::X),
        (6., 13., Vec2::X),
        (4., 10., Vec2::Y),
        (4., 6., Vec2::Y),
        (7., 4., Vec2::X),
        (13., 4., Vec2::X),
        (15., 11., Vec2::Y),
        (18., 11., Vec2::Y),
    ] {
        // Two abreast.
        for side in [-0.45, 0., 0.45] {
            let p = vec2(x, z) + along * side;
            let p = cell(p.x, p.y);
            assert!(
                foot::walkable(p) && WORLD.room(p, WORLD.stand(p, 0.)),
                "{x},{z}"
            );
        }
    }
}
#[test]
fn he_answers_in_doorways_corners_and_behind_pillars() {
    let places = [
        // Gates and doors.
        (6., 13.),
        (6., 17.),
        (4., 10.),
        (4., 6.),
        (7., 4.),
        (13., 4.),
        (15., 11.),
        (18., 11.),
        (10., 2.5),
        (2.5, 8.),
        // Corners of the hall, and behind its pillars.
        (4.5, 4.5),
        (14.5, 4.5),
        (14.5, 12.5),
        (4.5, 12.5),
        (6.3, 5.3),
        (12.7, 5.3),
        (6.3, 11.7),
        (12.7, 11.7),
        // The far ends of the rooms around it.
        (1.6, 12.4),
        (17.4, 12.),
        (5., 1.6),
        (14., 1.6),
    ];
    let mut places = places.map(|(x, z)| (cell(x, z), 0.)).to_vec();
    // Up both flights of stairs.
    for (x, z) in [(0.5, 6.5), (0.5, 5.6), (4.5, 16.4), (4.5, 15.6)] {
        for lift in [0.6, 1.5, 2.4] {
            let p = cell(x, z);
            if (WORLD.stand(p, lift) - lift).abs() < 0.6 && WORLD.room(p, WORLD.stand(p, lift)) {
                places.push((p, lift));
            }
        }
    }
    let mut bad = vec![];
    for (p, y, f) in all(&places) {
        let q = house().site.to_plan(p) / 2.;
        println!("{:.1},{:.1} at {y}: {f:?}", q.x, q.y);
        if f.cheated() && f.near < SIGHT {
            bad.push(p);
        }
    }
    assert!(bad.is_empty(), "he cannot answer at {bad:?}");
}
/// The same on a grid over all floors of the house and the ground around it.
#[test]
#[ignore = "takes many minutes"]
fn no_place_in_or_round_the_mansion_is_safe() {
    let t = house();
    let mut places = vec![];
    for storey in 0..t.site.plan.storeys.len() {
        let lift = storey as f32 * STOREY + 0.1;
        for z in -12..=12 {
            for x in -12..=12 {
                let p = t.middle() + vec2(x as f32, z as f32) * 3.;
                let there = storey == 0 || t.inside(p, storey);
                let y = WORLD.stand(p, lift);
                if there
                    && (y - lift).abs() < 0.3
                    && WORLD.room(p, y)
                    && p.distance(t.middle()) < 34.
                {
                    places.push((p, lift));
                }
            }
        }
    }
    println!("{} places", places.len());
    let (mut safe, mut walls) = (0, 0);
    for (p, y, f) in all(&places) {
        let q = t.site.to_plan(p) / 2.;
        let word = match (f.cheated(), f.near < SIGHT) {
            (true, true) => "SAFE",
            (true, false) => "FAR",
            _ if f.hurt == 0. => "blind",
            _ => "ok",
        };
        safe += usize::from(f.cheated());
        walls += usize::from(word == "SAFE");
        println!("{word} {:.1},{:.1} at {y:.1}: {f:?}", q.x, q.y);
    }
    println!("safe {safe}, of them within {SIGHT} m of him {walls}");
}

/// Places on the steps of all stairs, and how high they are.
fn steps() -> Vec<(Vec2, f32)> {
    let t = house();
    let mut places: Vec<(Vec2, f32)> = vec![];
    for z in -60..=60 {
        for x in -60..=60 {
            let p = t.middle() + vec2(x as f32, z as f32) * 0.5;
            let heights = [0.6, 1.2, 1.8, 2.4].map(|h| WORLD.stand(p, h));
            let on = heights.into_iter().find(|y| (0.4..2.8).contains(y));
            if let Some(y) = on.filter(|y| t.inside(p, 0) && WORLD.room(p, *y))
                && places.iter().all(|q| q.0.distance(p) > 1.2)
            {
                places.push((p, y));
            }
        }
    }
    places
}
#[test]
fn nobody_shoots_him_from_the_stairs_for_nothing() {
    let places = steps();
    assert!(places.len() > 10, "{} places", places.len());
    let mut bad = vec![];
    for (p, y, f) in all(&places) {
        let q = house().site.to_plan(p) / 2.;
        println!("{:.1},{:.1} at {y:.1}: {f:?}", q.x, q.y);
        if f.cheated() {
            bad.push(p);
        }
    }
    assert!(bad.is_empty(), "he cannot answer at {bad:?}");
}
/// Somebody lures him to the foot of the stairs first.
#[test]
#[ignore = "takes many minutes"]
fn no_step_is_safe_from_him_when_he_is_lured_there() {
    fixed::numbers();
    let t = house();
    let free = |p: &Vec2| t.inside(*p, 0) && WORLD.stand(*p, 0.) < 0.2 && WORLD.room(*p, 0.);
    let mut cases = vec![];
    for (p, y) in steps() {
        for (k, far) in [3., 6., 9.].into_iter().enumerate() {
            for i in 0..6 {
                let way =
                    Vec2::from_angle((i as f32 + k as f32 * 0.5) * std::f32::consts::TAU / 6.);
                cases.extend(Some(p + way * far).filter(free).map(|q| (p, y, q)));
            }
        }
    }
    let half = cases.len().div_ceil(2);
    let (mut safe, mut hit, mut slow) = (0, 0, 0f32);
    std::thread::scope(|scope| {
        let run = |some: &[(Vec2, f32, Vec2)]| {
            let fights = some.iter().map(|&(p, y, q)| (p, y, q, from(p, y, Some(q))));
            fights.collect::<Vec<_>>()
        };
        let parts: Vec<_> = cases
            .chunks(half)
            .map(|c| scope.spawn(move || run(c)))
            .collect();
        for (p, y, q, f) in parts.into_iter().flat_map(|p| p.join().unwrap()) {
            safe += usize::from(f.cheated());
            hit += usize::from(f.hurt > 0.);
            slow = slow.max(f.answered.unwrap_or(0.));
            if f.cheated() {
                println!("SAFE {p} at {y:.1}, he from {q}: {f:?}");
            }
        }
    });
    let all = cases.len();
    println!("SUM stairs: {safe} safe of {all}, hurt from {hit}, slowest answer {slow:.1} s");
}
