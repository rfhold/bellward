#![cfg(feature = "minds")]
use bellward_effects::{
    bots::{Bots, Temper, way},
    link::{
        moment::Moment,
        script::{Script, Shared},
    },
    sim::{
        Beast, Body, Pad, Part, Server,
        items::{self, Page, Pick, Thing},
        mounts::Order,
        start::START,
        teleport::CIRCLES,
    },
};
use bellward_mind::{Draft, Mind};
use glam::Vec2;

fn part(name: &str, offset: Vec2) -> Part {
    Part {
        name: name.into(),
        at: START + offset,
        dir: Vec2::Y,
        human: 0,
        kit: vec!["S01", "I33", "Z38", "T01"],
        runes: 20,
        skills: Default::default(),
    }
}
fn own(s: &mut Server, at: Vec2, owner: &str) -> usize {
    let (a, p) = s.stage();
    let j = p
        .fighters
        .iter()
        .enumerate()
        .find(|(j, f)| a[*j].kind == Body::Beast(Beast::Donkey) && f.mount.is_none())
        .unwrap()
        .0;
    let f = &mut p.fighters[j];
    f.mount = Some(Box::default());
    f.mount.as_mut().unwrap().owner = owner.into();
    a[j].at = at;
    j
}
fn scene() -> Server {
    way::prepare();
    let mut s = Server::river(&[part("Elm", Vec2::ZERO), part("Ash", -Vec2::X * 1.5)]);
    let (_, p) = s.stage();
    for f in &mut p.fighters[..2] {
        f.circles = u32::MAX;
        f.party = 1;
    }
    s
}
fn pad(o: Order) -> Pad {
    Pad {
        pick: Some(Pick::Mount(o)),
        ..Default::default()
    }
}
fn run(s: &mut Server, n: u32) {
    for _ in 0..n {
        s.play_step([Pad::default(); 2]);
    }
}
#[test]
fn a_mount_and_a_dead_herd_mate_keep_their_own_places_after_a_restart() {
    let mut s = scene();
    let first = own(&mut s, START + Vec2::Y * 2., "Elm");
    let second = own(&mut s, START + Vec2::Y * 4., "Elm");
    assert_eq!(second, first + 1);
    let (actors, play) = s.stage();
    play.fighters[first].mount = None;
    actors[first].hp = 0.;
    let cargo = Thing::new(items::index("T01").unwrap());
    play.fighters[second]
        .mount
        .as_mut()
        .unwrap()
        .pack
        .push(cargo.clone());
    let save = Moment::of(s.snapshot(), &Default::default(), &Default::default());
    assert_eq!(save.herds.len(), 1);
    assert_eq!(save.herds[0].at, save.mounts[0].home);
    assert_eq!(save.herds[0].member, Some(0));
    assert_eq!(save.mounts[0].member, Some(1));
    let save: Moment = serde_json::from_slice(&serde_json::to_vec(&save).unwrap()).unwrap();
    let (mut s, ..) = save.wake(vec![part("Elm", Vec2::ZERO)], 4);
    let (actors, play) = s.stage();
    let (first, second) = (first + 2, second + 2);
    assert_eq!(actors[first].kind, Body::Gone);
    assert!(play.fighters[first].mount.is_none());
    assert_eq!(actors[second].kind, Body::Beast(Beast::Donkey));
    assert!(play.owns_mount(0, second));
    assert_eq!(play.fighters[second].mount.as_ref().unwrap().pack, [cargo]);
}

#[test]
fn unknown_cargo_keeps_every_field_through_two_restarts() {
    let mut s = scene();
    let at = START + Vec2::Y * 1.4;
    own(&mut s, at, "Elm");
    let mut save = Moment::of(s.snapshot(), &Default::default(), &Default::default());
    let future: bellward_effects::link::moment::Item = serde_json::from_value(
        serde_json::json!({"id":"from-tomorrow","count":7,"uses":9,"colour":[1,2,3]}),
    )
    .unwrap();
    save.mounts[0].pack = vec![
        future.clone(),
        serde_json::from_str(r#"{"id":"Z38","count":2}"#).unwrap(),
    ];
    for _ in 0..2 {
        let file = serde_json::to_vec(&save).unwrap();
        let (s, ages, strange, _) = serde_json::from_slice::<Moment>(&file)
            .unwrap()
            .wake(vec![part("Elm", Vec2::ZERO)], 2);
        save = Moment::of(s.snapshot(), &ages, &strange);
        let saved: Vec<_> = save
            .things
            .iter()
            .filter(|l| l.thing.id == future.id)
            .collect();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].thing, future);
        assert_eq!(saved[0].at, at);
        assert_eq!(save.mounts[0].pack.len(), 1);
        assert_eq!(save.mounts[0].pack[0].id, "Z38");
        assert_eq!(save.mounts[0].pack[0].count, 2);
    }
}

#[test]
fn a_restart_does_not_wear_out_a_wild_animals_wariness() {
    let mut s = scene();
    let (a, p) = s.stage();
    let j = a
        .iter()
        .position(|a| a.kind == Body::Beast(Beast::Donkey))
        .unwrap();
    a[j].at = START + 2. * Vec2::X;
    p.fighters[0]
        .gear
        .pack
        .push(Thing::new(items::index("I32").unwrap()));
    s.play_step([pad(Order::Lasso(j))]);
    assert!(s.stage().1.fighters[0].rope.is_some());
    run(&mut s, 1);
    assert_eq!(s.stage().1.fighters[j].wary, 3600);
    run(&mut s, 60);
    let save = Moment::of(s.snapshot(), &Default::default(), &Default::default());
    let file = serde_json::to_vec(&save).unwrap();
    let (mut s, ..) = serde_json::from_slice::<Moment>(&file)
        .unwrap()
        .wake(vec![part("Elm", Vec2::ZERO)], 4);
    let k = j + 2;
    let (a, p) = s.stage();
    assert_eq!(a[k].kind, Body::Beast(Beast::Donkey));
    assert_eq!(p.fighters[k].wary, 3540);
    a[k].at = a[0].at + 2. * Vec2::X;
    let before = p.fighters[0].skills;
    s.play_step([pad(Order::Lasso(k))]);
    let (_, p) = s.stage();
    assert!(p.fighters[0].rope.is_none());
    assert_eq!(p.fighters[0].skills, before);
    assert_eq!(p.fighters[k].wary, 3539);
}

#[test]
fn pack_survives_a_restart_and_a_different_character_in_the_same_slot() {
    let mut s = scene();
    let j = own(&mut s, START + Vec2::Y * 1.4, "Elm");
    let (a, p) = s.stage();
    let mut cargo = Thing::new(items::index("G02").unwrap());
    cargo.pages = vec![Page::new("X06")];
    cargo.pages[0].uses = 3;
    let slot = p.fighters[0].gear.pack.len();
    p.fighters[0].gear.pack.push(cargo.clone());
    p.fighters[j].mount.as_mut().unwrap().metres = 1234.;
    a[j].hp = 12.;
    s.play_step([pad(Order::Load(j, slot))]);
    let (a, p) = s.stage();
    assert_eq!(p.fighters[0].gear.pack.len(), slot);
    assert_eq!(p.fighters[j].mount.as_ref().unwrap().pack, [cargo.clone()]);
    a[j].hp = 0.;
    run(&mut s, 60);
    let save = Moment::of(s.snapshot(), &Default::default(), &Default::default());
    assert_eq!(save.mounts.len(), 1);
    let save: Moment = serde_json::from_slice(&serde_json::to_vec(&save).unwrap()).unwrap();
    let (mut s, ..) = save.wake(vec![part("Ash", -Vec2::X), part("Elm", Vec2::ZERO)], 4);
    let (a, p) = s.stage();
    let k = p.fighters.iter().position(|f| f.mount.is_some()).unwrap();
    assert_ne!(k, j);
    assert!(!p.owns_mount(0, k) && p.owns_mount(1, k));
    let m = p.fighters[k].mount.as_ref().unwrap();
    assert_eq!((a[k].hp, m.fallen, m.metres), (0., 60, 1234.));
    assert_eq!(m.pack, [cargo.clone()]);
    s.play_step([pad(Order::Revive(k)), Pad::default()]);
    assert_eq!(s.snapshot().actors[k].hp, 0.);
    s.play_step([Pad::default(), pad(Order::Revive(k))]);
    assert!(s.snapshot().actors[k].hp > 0.);
    run(&mut s, 120);
    s.play_step([pad(Order::Unload(k, 0)), Pad::default()]);
    assert_eq!(
        s.stage().1.fighters[k].mount.as_ref().unwrap().pack.len(),
        1
    );
    for _ in 0..2 {
        s.play_step([Pad::default(), pad(Order::Unload(k, 0))]);
    }
    let (_, p) = s.stage();
    assert!(p.fighters[k].mount.as_ref().unwrap().pack.is_empty());
    assert_eq!(
        p.fighters[1]
            .gear
            .pack
            .iter()
            .filter(|t| **t == cargo)
            .count(),
        1
    );
    assert!(p.mark(0, true));
    s.play_step([Pad {
        pick: Some(Pick::Possess(Some(k))),
        ..Default::default()
    }]);
    assert_eq!(s.snapshot().leads(0), k);
    s.play_step([
        Pad {
            movement: Vec2::Y,
            ..Default::default()
        },
        pad(Order::Ride(k)),
    ]);
    assert!(s.stage().1.fighters[1].saddle.is_none());
}

#[test]
fn leaving_lets_go_of_both_the_reins_and_the_rope() {
    let mut s = scene();
    let j = own(&mut s, START + Vec2::Y * 1.5, "Elm");
    s.play_step([pad(Order::Ride(j))]);
    assert_eq!(s.stage().1.fighters[0].saddle, Some(j));
    s.leave(0);
    run(&mut s, 120);
    assert_eq!(s.join(&part("Oak", Vec2::ZERO)), Some(0));
    assert!(!s.stage().1.owns_mount(0, j));
    let (a, p) = s.stage();
    p.fighters[0]
        .gear
        .pack
        .push(Thing::new(items::index("I32").unwrap()));
    let k = (0..p.fighters.len())
        .find(|&k| k != j && a[k].kind == Body::Beast(Beast::Donkey))
        .unwrap();
    a[k].at = a[0].at + 2. * Vec2::X;
    s.play_step([pad(Order::Lasso(k))]);
    let (_, p) = s.stage();
    assert!(
        p.fighters[0].rope.is_some(),
        "{:?}",
        p.fighters[0].mount_note
    );
    s.leave(0);
    assert_eq!(s.stage().1.fighters[k].wary, 3600);
    run(&mut s, 120);
    assert_eq!(s.join(&part("Elm", Vec2::ZERO)), Some(0));
    assert!(s.stage().1.owns_mount(0, j));
}
#[test]
fn the_whistle_reaches_sixty_metres() {
    let mut s = scene();
    let near = own(&mut s, START + Vec2::Y * 60., "Elm");
    let far = own(&mut s, START + Vec2::Y * 60.1, "Elm");
    let other = own(&mut s, START + Vec2::X * 12., "Ash");
    s.play_step([pad(Order::Whistle)]);
    let (_, p) = s.stage();
    for j in [near, far, other] {
        assert_eq!(p.fighters[j].mount.as_ref().unwrap().following, j == near);
    }
}
#[test]
fn circles_take_only_the_right_company_and_others_walk() {
    for tier in 1..=3 {
        let mut s = scene();
        let near = own(&mut s, START + Vec2::Y * 1.6, "Elm");
        let far = own(&mut s, START + Vec2::X * 3., "Elm");
        let other = own(&mut s, START - Vec2::Y * 1.5, "Ash");
        let tablet = CIRCLES[0].tablet;
        let before = s.stage().1.fighters[0].gear.runes();
        let pick = if tier == 2 {
            Pick::Caravan(tablet)
        } else {
            Pick::Travel {
                tablet,
                party: tier == 3,
            }
        };
        s.play_step([Pad {
            pick: Some(pick),
            ..Default::default()
        }]);
        run(&mut s, 180);
        let (a, p) = s.stage();
        let came = |id: usize| a[id].at.distance(CIRCLES[0].at) < 6.;
        assert!(came(0), "{tier}: {:?}", p.fighters[0].events);
        let after = p.fighters[0].gear.runes();
        for i in [0, 5] {
            assert_eq!(before[i] - after[i], [1, 3, 7][tier - 1]);
        }
        assert_eq!(came(near), tier >= 2);
        assert_eq!(came(far), tier == 3);
        assert_eq!(came(1), tier == 3);
        assert!(!came(other));
        assert_eq!(
            p.fighters[other].mount.as_ref().unwrap().following,
            tier == 3
        );
        if tier == 1 {
            let start = a[near].at;
            assert!(start.distance(START) < 3.);
            let mut prev = start;
            for _ in 0..360 {
                run(&mut s, 1);
                let at = s.snapshot().actors[near].at;
                assert!(at.distance(prev) < 0.2);
                prev = at;
            }
            assert!(prev.distance(start) > 5., "{start} -> {prev}");
            for _ in 0..70 {
                if !s.stage().1.fighters[near].mount.as_ref().unwrap().following {
                    break;
                }
                run(&mut s, 60);
            }
            let a = &s.snapshot().actors;
            assert!(
                a[near].at.distance(a[0].at) < 2.5,
                "donkey at {}, owner at {}",
                a[near].at,
                a[0].at
            );
        }
    }
}

#[test]
fn a_script_can_hold_the_lasso_until_the_animal_decides() {
    let mut s = scene();
    let (a, p) = s.stage();
    let j = p
        .fighters
        .iter()
        .enumerate()
        .find(|(j, _)| a[*j].kind == Body::Beast(Beast::Donkey))
        .unwrap()
        .0;
    a[j].at = a[0].at + Vec2::Y * 1.8;
    p.fighters[0]
        .gear
        .pack
        .push(Thing::new(items::index("I32").unwrap()));
    let mut mind = Mind::new(1);
    mind.change(
        Draft::new(
            r#"
local a=nearest("animal")
print(a.kind)
print(lasso(a))
wait(999)"#,
        )
        .unwrap(),
        "",
        0.,
    );
    let lead = Shared::new(mind, 0.);
    let mut bots = Bots::default();
    bots.add(0, Temper::default(), 1, Box::new(Script::new(lead.clone())));
    let mut age = 0;
    for _ in 0..360 {
        let pads = bots.pads(s.snapshot());
        s.play_step(pads);
        if let Some(r) = s.snapshot().play.as_ref().unwrap().fighters[0].rope {
            age = age.max(r.age);
        }
    }
    let lead = lead.lock();
    assert!(lead.failures.is_empty(), "{:?}", lead.failures);
    let lines: Vec<_> = lead.mind.lines().map(|l| l.text.clone()).collect();
    assert_eq!(
        lines.len(),
        2,
        "{lines:?}, age {age}, guarded {}",
        lead.guard
    );
    assert_eq!(lines[0], "donkey");
    assert_eq!(age + 1, bellward_effects::sim::mounts::HOLD, "{lines:?}");
    let (_, p) = s.stage();
    assert!(p.fighters.iter().any(|f| f.wary > 0 || f.mount.is_some()));
}
#[test]
fn a_script_uses_the_same_pad_for_mounts() {
    let mut s = scene();
    let j = own(&mut s, START + Vec2::Y * 1.5, "Elm");
    s.stage().0[j].hp = 1.;
    let mut mind = Mind::new(1);
    let script = r#"
local a = nearest("animal")
print(a.kind, a.mount.mine, a.mount.level, a.mount.capacity)
print(feed(a))
print(load_mount(a, 1))
print(#a.mount.pack == 1)
print(unload_mount(a, 1))
print(ride(a))
print(me.saddle == a.id)
print(dismount())
print(whistle())
print(teleport("Castle", "mounts"))
wait(999)"#;
    mind.change(Draft::new(script).unwrap(), "", 0.);
    let lead = Shared::new(mind, 0.);
    let mut bots = Bots::default();
    bots.add(0, Temper::default(), 1, Box::new(Script::new(lead.clone())));
    for _ in 0..600 {
        let pads = bots.pads(s.snapshot());
        s.play_step(pads);
    }
    let lead = lead.lock();
    assert!(lead.failures.is_empty(), "{:?}", lead.failures);
    let lines: Vec<_> = lead.mind.lines().map(|l| l.text.clone()).collect();
    assert_eq!(lines.len(), 10, "{lines:?}");
    assert!(lines[0].contains("donkey true 1 12"), "{lines:?}");
    assert!(
        lines[1..].iter().all(|l| l.starts_with("true")),
        "{lines:?}"
    );
    assert!(s.snapshot().actors[j].at.distance(CIRCLES[0].at) < 5.);
}
