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
        (60, &[Horse, Cow, Pigeon, Unicorn]),
        (80, &[Goblin, Ogre, Bear, Goat, Stag]),
        (55, &[Camel, Scorpion]),
        (50, &[Crocodile, Spider]),
        (75, &[Wolf, Bear, Ibex, Troll]),
        (
            85,
            &[Zombie, Skeleton, Ghost, Vampire, Werewolf, Owl, Dracula],
        ),
        (35, &[Imp, Raven, Dragon]),
        (70, &[Spider, Skeleton, Goblin, SpiderQueen]),
    ];
    let mut found = [0; 10];
    let mut kinds = [const { BTreeSet::new() }; 10];
    for (i, a, f) in animals(scene) {
        let b = f.beast.as_ref().unwrap();
        let herd = &HERDS[b.mind.as_ref().unwrap().home];
        let below = cave::below(a.at, a.lift);
        assert_eq!(below, herd.lift < 0., "{:?} at {}", b.kind, a.at);
        let area = if below && !matches!(b.kind, Troll | Dracula) {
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
        assert_eq!(a.lift, WORLD.stand(a.at, herd.lift));
        if b.kind != Crocodile {
            assert!(
                foot::reached(a.at, foot::storey(a.lift)),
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
            Dracula => assert!(below && a.at.distance(cave::HALLS[3].0) < 15.),
            Goblin => assert!((3..=6).contains(&herd.count)),
            Wolf => assert!((3..=5).contains(&herd.count)),
            _ => {}
        }
    }
    assert_eq!(found.iter().sum::<usize>(), 600);
    assert_eq!(found, plan.map(|p| p.0));
    for (i, (_, list)) in plan.into_iter().enumerate() {
        let name = Area::ALL.get(i).map_or("Caves", |a| a.name());
        assert_eq!(kinds[i], list.iter().map(|k| *k as u8).collect(), "{name}");
        println!("{name}: {} mobs of {} kinds", found[i], kinds[i].len());
    }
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
