use super::*;
use crate::terrain::{Area, CRATER, cave};
use std::collections::BTreeSet;

#[test]
fn all_six_hundred_start_in_their_district_and_on_their_floor() {
    use Beast::*;
    let s = world();
    let scene = s.snapshot();
    let plan: [(usize, &[Beast]); 10] = [
        (60, &[Donkey, Cow, Bull, Goat, Pigeon, Sheep, Stag, Chicken]),
        (30, &[Crab, Parrot]),
        (62, &[Horse, Cow, Pigeon, Unicorn, Goblin]),
        (80, &[Goblin, Ogre, Bear, Goat, Stag]),
        (55, &[Camel, Scorpion]),
        (50, &[Crocodile, Spider]),
        (75, &[Wolf, Bear, Ibex, Troll]),
        (
            85,
            &[Zombie, Skeleton, Ghost, Vampire, Werewolf, Owl, Dracula],
        ),
        (35, &[Imp, Raven, Dragon]),
        (74, &[Spider, Skeleton, Goblin, SpiderQueen]),
    ];
    let mut found = [0; 10];
    let mut kinds = [const { BTreeSet::new() }; 10];
    for (i, a, f) in animals(scene) {
        let b = f.beast.as_ref().unwrap();
        let herd = &HERDS[b.mind.as_ref().unwrap().home];
        let below = cave::below(a.at, a.lift);
        assert_eq!(below, herd.lift < 0., "{:?} at {}", b.kind, a.at);
        let area = if below && !matches!(b.kind, Troll) {
            9
        } else {
            TERRAIN.area(a.at) as usize
        };
        assert!(
            plan[area].1.contains(&b.kind),
            "{:?} in {area} at {}",
            b.kind,
            a.at
        );
        found[area] += 1;
        kinds[area].insert(b.kind as u8);
        assert!(
            WORLD.room(a.at, a.lift),
            "{:?} in a wall at {}",
            b.kind,
            a.at
        );
        assert_eq!(
            a.lift,
            WORLD.stand(a.at, herd.lift),
            "{:?} at {}",
            b.kind,
            a.at
        );
        if !below {
            assert!(
                !crate::sim::beasts::returning::by_gate(a.at),
                "{:?} blocks a barn gate at {}",
                b.kind,
                a.at
            );
        }
        if b.kind != Crocodile {
            assert!(
                foot::reached(a.at, foot::storey_at(a.at, a.lift)),
                "{:?} unreachable at {}",
                b.kind,
                a.at
            );
        }
        for (j, other) in scene.actors.iter().enumerate().skip(i + 1) {
            if !crate::sim::solid::level(other.lift, a.lift) {
                continue;
            }
            let gap = other.at.distance(a.at);
            assert!(
                gap >= other.radius() + a.radius(),
                "{:?} at {} overlaps {j} {:?} at {} by {}",
                b.kind,
                a.at,
                other.kind,
                other.at,
                other.radius() + a.radius() - gap
            );
        }
        match b.kind {
            Dragon => assert!(a.at.distance(CRATER) < 30.),
            SpiderQueen => assert!(below && a.at.distance(cave::HALL) < 15.),
            Troll => assert!(below && a.at.distance(cave::HALLS[2].0) < 15.),
            Dracula => assert!(!below && a.at.distance(herd.at) < 15.),
            // Two at the wreck, for those who come from the Old Bell.
            Goblin => assert!((2..=6).contains(&herd.count)),
            Wolf => assert!((3..=5).contains(&herd.count)),
            _ => {}
        }
    }
    assert_eq!(found.iter().sum::<usize>(), 606);
    assert_eq!(found, plan.map(|p| p.0));
    for (i, (_, list)) in plan.into_iter().enumerate() {
        let name = Area::ALL.get(i).map_or("Caves", |a| a.name());
        assert_eq!(kinds[i], list.iter().map(|k| *k as u8).collect(), "{name}");
        println!("{name}: {} mobs of {} kinds", found[i], kinds[i].len());
    }
}

#[test]
fn the_island_herds_have_a_way_back() {
    use crate::sim::land::depth_at;
    use Beast::*;
    let mut s = world();
    let mut homes = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    let mut exits = vec![];
    let mut wrong = vec![];
    for (i, a, f) in animals(s.snapshot()) {
        let b = f.beast.as_ref().unwrap();
        let home = b.mind.as_ref().unwrap().home;
        if !b.kind.door() || !homes.insert(home) {
            continue;
        }
        kinds.insert(b.kind as u8);
        let h = &HERDS[home];
        let c = Coming::new(b, a, h, true, 1);
        let outside = h.lift >= 0.;
        let near = |name: &str, distance: f32| {
            TERRAIN.landmarks.iter().any(|m| {
            matches!(m.site, crate::terrain::Site::Local(j, _) if TERRAIN.models[j].name == name)
                && m.at.distance(c.at) < distance
        })
        };
        let right = match b.kind {
            Donkey | Cow | Bull => TOWN.iter().any(|p| {
                p.name.ends_with("barn") && p.inside(c.at, 0) && !p.inside(c.at + c.way * 2., 0)
            }),
            Bear | Ogre | Wolf => [
                "tundra-den",
                "hills-den",
                "den-cleft",
                "den-root",
                "den-snag",
            ]
            .iter()
            .any(|n| near(n, 2.)),
            Goblin if outside => ["hills-burrow", "den-dugout", "den-bole"]
                .iter()
                .any(|n| near(n, 2.)),
            Owl => near("haunted-hollow", 2.5),
            Goat => near("hills-ledge", 4.) && c.lift > 0.5,
            Ibex => near("tundra-crag", 2.) && c.lift > 1.,
            Camel => c.lift > 0.1,
            Horse => crate::sim::start::GROWN
                .iter()
                .any(|(q, body)| *body == Body::Post && q.distance(c.at) < 2.),
            Imp => near("waste-vent", 0.1) && c.lift > 0.3,
            Unicorn => near("meadows-ring", 0.1),
            Werewolf => TERRAIN.trail(c.at) <= 0.,
            Crab => {
                (0.005..0.3).contains(&depth_at(c.at, c.lift)) && depth_at(c.at + c.way, 0.) == 0.
            }
            Crocodile => depth_at(c.at, c.lift) > 0.5,
            Skeleton => c.at == a.at,
            _ => true,
        };
        if !right || !WORLD.room(c.at, c.lift) || outside == cave::below(c.at, c.lift) {
            wrong.push(format!(
                "{:?} at {} -> {}, height {}, depth {}",
                b.kind,
                h.at,
                c.at,
                c.lift,
                depth_at(c.at, c.lift)
            ));
        }
        println!(
            "door {} {} {} {} {} {} {} {}",
            b.kind.name(),
            h.at.x,
            h.at.y,
            c.at.x,
            c.at.y,
            c.lift,
            c.way.x,
            c.way.y
        );
        exits.push((i, c));
    }
    assert_eq!(kinds.len(), 30);
    let (actors, play) = s.stage();
    for &(id, c) in &exits {
        actors[id].hp = 0.;
        actors[id].kind = Body::Gone;
        let b = play.fighters[id].beast.as_mut().unwrap();
        b.bones = Bones::Gathered;
        b.dead = 10.;
        b.left = 0.;
        b.coming = Some(c);
    }
    s.tend();
    for _ in 0..129 {
        s.play_step([Pad::default()]);
    }
    for (i, c) in exits {
        let a = s.snapshot().actors[i];
        let b = s.snapshot().play.as_ref().unwrap().fighters[i]
            .beast
            .as_ref()
            .unwrap();
        let k = b.kind;
        if a.hp <= 0.
            || matches!(
                k,
                Cow | Bull
                    | Donkey
                    | Bear
                    | Wolf
                    | Goat
                    | Ibex
                    | Ogre
                    | Horse
                    | Camel
                    | Crab
                    | Unicorn
            ) && (a.at.distance(c.at) < 0.8
                || matches!(k, Goat | Ibex) && a.lift >= c.lift
                || matches!(k, Cow | Bull | Donkey) && TOWN.iter().any(|p| p.inside(a.at, 0)))
        {
            wrong.push(format!(
                "{k:?} stuck: {} at {} -> {} at {}",
                c.at, c.lift, a.at, a.lift
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn dragon_returns_over_the_waterfall_and_lands_at_the_crater() {
    let mut s = world();
    let id = animals(s.snapshot())
        .find(|(_, a, _)| a.kind == Body::Beast(Beast::Dragon))
        .unwrap()
        .0;
    let (actors, play) = s.stage();
    actors[id].hp = 0.;
    play.fighters[id].beast.as_mut().unwrap().dead = 7.;
    s.tend();
    let (actors, play) = s.stage();
    let b = play.fighters[id].beast.as_mut().unwrap();
    b.left = 0.;
    let c = b.coming.as_mut().unwrap();
    assert!(TERRAIN.ocean(c.at) > crate::terrain::FALLS);
    c.wait = 1;
    assert_eq!(actors[id].kind, Body::Gone);
    s.tend();
    let mut along = 0;
    for _ in 0..3600 {
        let scene = s.snapshot();
        let a = scene.actors[id];
        assert!(a.hp > 0., "fell at {}", a.at);
        let b = scene.play.as_ref().unwrap().fighters[id]
            .beast
            .as_ref()
            .unwrap();
        if b.place == Place::Ground {
            assert!(
                along > 0 && a.at.distance(CRATER) < 15.,
                "landed at {}",
                a.at
            );
            return;
        }
        along += usize::from(TERRAIN.ocean(a.at) > 0.);
        s.play_step([Pad::default()]);
    }
    panic!("still flying at {}", s.snapshot().actors[id].at);
}

/// Somebody who cannot die keeps it busy for two minutes, on the floor and up on the shelf.
#[test]
fn dragon_walks_flies_and_lands_in_its_pit() {
    let mut s = world();
    let id = animals(s.snapshot())
        .find(|(_, a, _)| a.kind == Body::Beast(Beast::Dragon))
        .unwrap()
        .0;
    s.endless(0, true);
    let pit = TERRAIN.pit.as_ref().unwrap();
    let (mut flown, mut landed, mut walked, mut air) = (0, 0, 0., false);
    let mut was = s.snapshot().actors[id].at;
    for t in 0..120 * 60 {
        let angle = t as f32 / 60. * 0.25;
        if t % 240 == 0 {
            let (actors, play) = s.stage();
            // It uses every move only when it is badly hurt.
            actors[id].hp = play.most_health(id) * 0.2;
            let spoke = pit.spoke(angle);
            let far = if t % 960 == 720 && spoke.shelf > 1.5 {
                spoke.back() - 1.5
            } else {
                10.
            };
            let at = CRATER + Vec2::from_angle(angle) * far;
            (actors[0].at, actors[0].lift) = (at, WORLD.stand(at, 0.));
        }
        s.stage().0[0].hp = 100.;
        s.play_step([Pad::default()]);
        let scene = s.snapshot();
        let a = scene.actors[id];
        let b = scene.play.as_ref().unwrap().fighters[id]
            .beast
            .as_ref()
            .unwrap();
        assert!(a.at.distance(CRATER) < 45., "strayed to {}", a.at);
        if b.place == Place::Ground {
            landed += usize::from(air);
            assert!(WORLD.room(a.at, a.lift), "in a wall at {} {}", a.at, a.lift);
            walked += a.at.distance(was);
        } else {
            flown += 1;
        }
        air = b.place == Place::Air;
        was = a.at;
    }
    println!("{walked:.0} m on foot, {flown} ticks in the air, {landed} landings");
    assert!(
        walked > 20. && flown > 60 && landed > 0,
        "{walked} {flown} {landed}"
    );
}
