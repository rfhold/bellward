use super::*;
use crate::sim::{Balance, items::Pick};
use std::sync::LazyLock;

static NUMBERS: LazyLock<Numbers> = LazyLock::new(|| {
    Balance::read(include_str!("../../../../assets/balance.txt"))
        .unwrap()
        .into()
});

fn coming(s: &Server) -> Coming {
    s.snapshot().play.as_ref().unwrap().fighters[1]
        .beast
        .as_ref()
        .unwrap()
        .coming
        .unwrap()
}

fn died(kind: Beast) -> Server {
    let mut s = pair(None, 4., &[]);
    s.loose(kind, &[1]);
    let (people, play) = s.stage();
    play.balance = NUMBERS.clone();
    people[1].hp = 0.;
    let b = play.fighters[1].beast.as_mut().unwrap();
    b.bones = Bones::Gathered;
    b.dead = 7. - DT;
    s.tend();
    assert_eq!(s.snapshot().actors[1].kind, Body::Gone);
    let b = s.stage().1.fighters[1].beast.as_mut().unwrap();
    b.left = 0.;
    s
}

fn face(s: &mut Server, metres: f32) -> Vec2 {
    let at = coming(s).at;
    let me = &mut s.stage().0[0];
    me.at = at - Vec2::X * metres;
    me.dir = Vec2::X;
    at
}

fn delay(s: &mut Server, pad: Pad) {
    let before = coming(s);
    for _ in 0..90 {
        step(s, pad);
    }
    let c = coming(s);
    assert!(c.delayed, "{before:?} -> {c:?}");
    assert_eq!(c.wait, before.wait + before.wait / 2 - 90);
    for _ in 0..10 {
        step(s, pad);
    }
    assert_eq!(coming(s).wait, c.wait - 10);
}

#[test]
fn all_thirty_return_in_view_and_walk_fly_or_rise() {
    let mut seen = 0;
    for &kind in Beast::ALL.iter().filter(|k| k.door()) {
        let mut s = died(kind);
        let c = coming(&s);
        let old = s.stage().1.fighters[1].life;
        assert_eq!(c.wait, NUMBERS.animal(kind).back * 60, "{kind:?}");
        face(&mut s, 5.);
        s.stage().1.fighters[1]
            .beast
            .as_mut()
            .unwrap()
            .coming
            .as_mut()
            .unwrap()
            .wait = 2;
        step(&mut s, Pad::default());
        assert_eq!(s.snapshot().actors[1].kind, Body::Gone);
        step(&mut s, Pad::default());
        let (actors, play) = s.stage();
        let f = &play.fighters[1];
        let b = f.beast.as_ref().unwrap();
        assert_eq!(actors[1].kind, Body::Beast(kind));
        assert_eq!(actors[1].hp, NUMBERS.animal(kind).health);
        assert_ne!(f.life, old);
        assert_eq!(b.place == Place::Air, kind.arrives_by_air());
        assert_eq!(b.human_shape(), kind == Beast::Werewolf);
        let acted = b.act.is_some() || b.place != Place::Ground;
        for _ in 0..110 {
            step(&mut s, Pad::default());
        }
        let p = &s.snapshot().actors[1];
        assert!(
            acted || p.at.distance(c.at) > 0.5,
            "{kind:?} motionless at {}",
            c.at
        );
        assert!(p.at.is_finite() && p.lift.is_finite());
        seen += 1;
    }
    assert_eq!(seen, 30);
}

#[test]
fn nobody_materializes_inside_a_watcher() {
    let mut s = died(Beast::Troll);
    let at = face(&mut s, 0.);
    s.stage().1.fighters[1]
        .beast
        .as_mut()
        .unwrap()
        .coming
        .as_mut()
        .unwrap()
        .wait = 1;
    s.tend();
    let a = &s.snapshot().actors;
    assert_eq!(a[0].at, at);
    assert!(a[1].at.distance(at) >= a[0].radius() + a[1].radius());
}

#[test]
fn a_stone_at_the_burrow_or_a_ward_on_the_coffin_buys_time() {
    for (kind, item) in [
        (Beast::Goblin, "U06"),
        (Beast::Goblin, "Y18"),
        (Beast::Vampire, "R07"),
    ] {
        let mut s = died(kind);
        let aim = face(&mut s, 0.8);
        let gear = &mut s.stage().1.fighters[0].gear;
        gear.pack.clear();
        gear.pack.push(Thing::new(items::index(item).unwrap()));
        let p = Pad {
            aim,
            pick: Some(Pick::DropStack(0)),
            ..Pad::default()
        };
        delay(&mut s, p);
    }
}

#[test]
fn a_blow_breaks_the_egg_sac() {
    let mut s = died(Beast::Spider);
    let aim = face(&mut s, 0.85);
    delay(
        &mut s,
        Pad {
            aim,
            action: Some(Action::Punch),
            ..Pad::default()
        },
    );
}

#[test]
fn a_post_stops_a_punch_before_the_sac() {
    let mut s = died(Beast::Spider);
    let aim = face(&mut s, 1.05);
    let (actors, _) = s.stage();
    actors[2] = Actor::new(aim - Vec2::X * 0.55, Vec2::X, Body::Post);
    for _ in 0..36 {
        step(
            &mut s,
            Pad {
                aim,
                action: Some(Action::Punch),
                ..Pad::default()
            },
        );
    }
    assert!(!coming(&s).delayed);
}

#[test]
fn fire_on_a_grave_and_ice_on_a_vent_delay_the_return() {
    for (kind, spell) in [(Beast::Zombie, Spell::Fire), (Beast::Imp, Spell::Ice)] {
        let mut s = died(kind);
        let aim = face(&mut s, 4.);
        delay(
            &mut s,
            Pad {
                aim,
                ground: aim,
                action: Some(Action::Cast(spell)),
                ..Pad::default()
            },
        );
    }
}

#[test]
fn picking_up_the_skull_delays_only_its_own_skeleton() {
    let mut s = died(Beast::Skeleton);
    let skull = coming(&s).skull.unwrap();
    s.stage().0[0].at = skull;
    delay(
        &mut s,
        Pad {
            pickup: true,
            ..Pad::default()
        },
    );
    assert!(coming(&s).skull.is_none());
    assert!(
        s.stage().1.fighters[0]
            .gear
            .pack
            .iter()
            .any(|t| t.info().id == "Z33")
    );
}

#[cfg(feature = "minds")]
#[test]
fn a_delayed_return_keeps_its_place_and_tick_across_a_save() {
    use crate::link::moment::Moment;
    let mut s = world();
    let id = s
        .snapshot()
        .actors
        .iter()
        .position(|p| p.kind == Body::Beast(Beast::Scorpion))
        .unwrap();
    let (actors, play) = s.stage();
    actors[id].hp = 0.;
    play.fighters[id].beast.as_mut().unwrap().dead = 7.;
    s.tend();
    let c = s.stage().1.fighters[id]
        .beast
        .as_mut()
        .unwrap()
        .coming
        .as_mut()
        .unwrap();
    c.wait = 39001;
    c.delayed = true;
    let want = *c;
    let m = Moment::of(s.snapshot(), &Default::default(), &Default::default());
    let data = serde_json::to_vec(&m).unwrap();
    let saved: Moment = serde_json::from_slice(&data).unwrap();
    let (mut again, _, _, _) = saved.wake(vec![part("One", START, &[])], 1);
    let c = |s: &Server| {
        animals(s.snapshot())
            .find_map(|(_, _, f)| f.beast.as_ref()?.coming)
            .unwrap()
    };
    assert_eq!(c(&again), want);
    again.tend();
    assert_eq!(c(&again).wait, 39000);
}
