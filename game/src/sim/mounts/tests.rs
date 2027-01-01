use super::*;
use Order::*;

fn ask(o: Order) -> Pad {
    Pad {
        pick: Some(Pick::Mount(o)),
        ..Default::default()
    }
}
fn run(s: &mut Server, pad: Pad, n: usize) {
    for _ in 0..n {
        s.play_step([pad]);
    }
}
fn beast(kind: Beast) -> Server {
    let mut s = Server::sandbox(35);
    let (a, p) = s.stage();
    a[1].at = Vec2::X * 1.8;
    p.fighters[0].name = "Elm".into();
    for code in ["I32", "I33", "Z38", "T01"] {
        p.fighters[0]
            .gear
            .pack
            .push(Thing::new(items::index(code).unwrap()));
    }
    s.loose(kind, &[1]);
    s
}
fn training(s: &Server) -> f64 {
    s.snapshot().play.as_ref().unwrap().fighters[0]
        .skills
        .experience(Skill::Taming)
}
fn trained(kind: Beast) -> Server {
    let mut s = beast(kind);
    s.stage().1.fighters[1].mount = Some(Box::new(Mount {
        owner: "Elm".into(),
        ..Default::default()
    }));
    s
}
#[test]
#[cfg(feature = "native")]
fn tack_and_rider_follow_the_live_skeleton() {
    use crate::{Frame, dress::Shape};
    for kind in [Beast::Donkey, Beast::Horse, Beast::Camel, Beast::Ibex] {
        let mut s = trained(kind);
        s.play_step([ask(Ride(1))]);
        run(
            &mut s,
            Pad {
                movement: Vec2::Y,
                sprint: true,
                ..Default::default()
            },
            24,
        );
        let mut frame = Frame::default();
        let state = s.snapshot();
        frame.cam.update(LIVE, state);
        frame.paint(state);
        let draws = &frame.figures.draws;
        let body = draws
            .iter()
            .find(|d| matches!(d.shape, Shape::Beast(k) | Shape::Kin(k, ..) if k == kind))
            .unwrap();
        let tack = draws.iter().find(|d| d.shape == Shape::Tack(kind)).unwrap();
        assert_eq!((body.first, body.owner), (tack.first, tack.owner));
        let mesh = kind.tack().unwrap();
        let model = kind.model();
        assert!(!mesh.indices.is_empty());
        for corner in &mesh.corners {
            assert!(
                corner
                    .slots
                    .iter()
                    .all(|i| (*i as usize) < model.joints.len())
            );
            assert!((corner.weights.iter().sum::<f32>() - 1.).abs() < 0.001);
        }
        let f = &state.play.as_ref().unwrap().fighters;
        let hips = f[0].joints(&state.actors[0], state.tick)[0];
        let (joint, offset) = model.seat.unwrap();
        let target = f[1].limbs(&state.actors[1])[joint].point(offset);
        assert!((hips - target - Vec3::Y * (model.pad + 0.11)).length() < 0.001);
    }
}
#[test]
fn life_revives_a_fallen_mount() {
    let mut s = trained(Beast::Donkey);
    s.stage().0[1].hp = 0.;
    run(&mut s, Pad::default(), 90);
    s.play_step([Pad {
        action: Some(Action::Cast(Spell::Revive)),
        power: 1,
        ..Default::default()
    }]);
    run(&mut s, Pad::default(), 120);
    let (a, p) = s.stage();
    assert!(a[1].hp > 0.);
    assert_eq!(p.fighters[1].mount.as_ref().unwrap().fallen, 0);
    assert!(p.fighters[1].doll.is_none());
}
#[test]
fn only_the_donkey_ignores_a_frightful_cry_and_only_the_ibex_climbs() {
    for kind in [Beast::Donkey, Beast::Camel, Beast::Horse, Beast::Ibex] {
        let mut s = trained(kind);
        s.play_step([ask(Ride(1))]);
        let (a, p) = s.stage();
        assert_eq!(p.fighters[0].saddle, Some(1));
        let mut animal = a[1];
        animal.locomotion = Vec2::X;
        let rock = Actor::new(animal.at + Vec2::X, Vec2::Y, Body::Rock);
        assert_eq!(
            p.fighters[1].climbs(&animal, &rock, None),
            kind == Beast::Ibex
        );
        p.cries.push(beasts::Shout {
            by: 2,
            kind: Beast::Wolf,
            what: beasts::Cry::Fright,
            at: a[2].at,
            lift: 0.,
            reach: 8.,
            foe: None,
            age: 0,
        });
        s.play_step([Pad::default()]);
        assert_eq!(
            s.stage().1.fighters[0].saddle.is_some(),
            kind == Beast::Donkey
        );
    }
}
fn attempt(s: &mut Server, success: bool) {
    run(s, ask(Lasso(1)), HOLD as usize);
    let (_, play) = s.stage();
    assert_eq!(
        play.fighters[0].rope.map(|r| r.age),
        Some(HOLD - 1),
        "{:?}",
        play.fighters[0].mount_note
    );
    play.dice = if success {
        0u64.wrapping_sub(0x9e37_79b9_7f4a_7c15)
    } else {
        0
    };
    s.play_step([ask(Lasso(1))]);
    assert_eq!(s.stage().1.owns_mount(0, 1), success);
}
#[test]
fn a_donkey_from_first_throw_to_last_breath() {
    let mut s = beast(Beast::Donkey);
    attempt(&mut s, false);
    let xp = training(&s);
    assert!(xp > 0.);
    assert_eq!(s.stage().1.fighters[1].wary, 3600);
    s.play_step([ask(Lasso(1))]);
    assert_eq!(training(&s), xp);
    assert!(s.stage().1.fighters[0].rope.is_none());
    run(&mut s, Pad::default(), 3599);
    let (a, p) = s.stage();
    assert_eq!(p.fighters[1].wary, 0);
    a[0].at = a[1].at - Vec2::X * 2.;
    attempt(&mut s, true);
    run(&mut s, Pad::default(), 240);
    let xp = training(&s);
    s.play_step([ask(Ride(1))]);
    let (_, p) = s.stage();
    assert_eq!(
        p.fighters[0].saddle,
        Some(1),
        "{:?}",
        p.fighters[0].mount_note
    );
    let pad = Pad {
        movement: Vec2::Y,
        sprint: true,
        action: Some(Action::Cast(Spell::Nova)),
        roll: true,
        ..Default::default()
    };
    run(&mut s, pad, 75);
    assert!(training(&s) > xp);
    let (a, p) = s.stage();
    assert!(p.fighters[0].seat.is_some() && p.fighters[0].gesture.action.is_none());
    assert_eq!(a[0].at, a[1].at);
    assert!(
        (a[1].locomotion.length() - 5.5).abs() < 0.05,
        "{}",
        a[1].locomotion
    );
    assert!(p.fighters[1].mount.as_ref().unwrap().metres > 3.);
    s.play_step([ask(Dismount)]);
    let (a, p) = s.stage();
    assert!(p.fighters[0].saddle.is_none());
    assert!(a[0].at.distance(a[1].at) > 1.);
    a[1].hp = 1.;
    let xp = training(&s);
    s.play_step([ask(Care(1))]);
    assert!(training(&s) > xp);
    let xp = training(&s);
    run(&mut s, Pad::default(), 180);
    s.play_step([ask(Feed(1))]);
    assert!(training(&s) > xp && s.snapshot().actors[1].hp > 9.);
    let (a, p) = s.stage();
    let slot = p.fighters[0].gear.pack.len();
    let cargo = Thing::new(items::index("G02").unwrap());
    p.fighters[0].gear.pack.push(cargo.clone());
    a[1].hp = 0.;
    run(&mut s, Pad::default(), 60);
    s.play_step([ask(Order::Revive(1))]);
    assert!(s.snapshot().actors[1].hp > 0.);
    run(&mut s, Pad::default(), 150);
    let (_, p) = s.stage();
    assert!(p.fighters[1].doll.is_none());
    assert_eq!(p.fighters[1].mount.as_ref().unwrap().fallen, 0);
    let slot = p.fighters[0]
        .gear
        .pack
        .iter()
        .position(|t| t == &cargo)
        .unwrap_or(slot);
    s.play_step([ask(Load(1, slot))]);
    let (a, p) = s.stage();
    assert_eq!(p.fighters[1].mount.as_ref().unwrap().pack, [cargo.clone()]);
    a[1].hp = 0.;
    run(&mut s, Pad::default(), LAST as usize - 1);
    assert!(s.stage().1.owns_mount(0, 1));
    s.play_step([Pad::default()]);
    let (a, p) = s.stage();
    assert_eq!(a[1].kind, Body::Gone);
    assert!(!p.owns_mount(0, 1));
    assert_eq!(p.items.iter().filter(|x| x.thing == cargo).count(), 1);
}

#[test]
fn release_and_skill_gate() {
    for (kind, level, slots, pace) in [
        (Beast::Donkey, 1, 12, 5.5),
        (Beast::Horse, 20, 4, 10.5),
        (Beast::Camel, 10, 16, 6.5),
        (Beast::Ibex, 30, 0, 7.),
    ] {
        let mut s = beast(kind);
        assert_eq!(kind.taming(), Some(level));
        s.play_step([ask(Lasso(1))]);
        assert_eq!(s.stage().1.fighters[0].rope.is_some(), level == 1);
        s.play_step([Pad::default()]);
        assert_eq!(s.stage().1.fighters[1].wary > 0, level == 1);
        let mut m = Mount::default();
        let spot = |area| {
            beasts::HERDS
                .iter()
                .find(|h| TERRAIN.area(h.at) == area && TERRAIN.soil(h.at).trail <= 0.5)
                .unwrap()
                .at
        };
        let turf = spot(Area::Meadows);
        let sand = spot(Area::Desert);
        assert_eq!(m.capacity(kind), slots);
        assert_eq!(m.pace(kind, turf, true), pace);
        assert_eq!(m.pace(kind, sand, true) == pace, kind == Beast::Camel);
        m.metres = 6000.;
        assert_eq!(m.level(), 20);
        assert_eq!(m.capacity(kind), if slots == 0 { 0 } else { slots + 4 });
        assert!(m.pace(kind, turf, true) > pace);
        let (_, p) = s.stage();
        let f = &mut p.fighters[1];
        f.mount = Some(Box::new(m));
        let limit = f.stamina_limit(&p.balance);
        assert!(limit > p.balance.stamina.all);
        f.stamina = limit;
        let same = p.balance.clone();
        s.rebalance(same);
        assert_eq!(s.stage().1.fighters[1].stamina, limit);
    }
}
