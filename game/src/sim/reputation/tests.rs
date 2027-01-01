use super::*;
use crate::sim::{
    Action, Fighter, Part, Server,
    ails::{Ail, Bout},
    start::START,
};
use glam::Vec2;

fn world() -> Play {
    let mut play = Play::default();
    play.incidents.enabled = true;
    play.fighters = (1..=3)
        .map(|life| Fighter {
            life,
            ..Default::default()
        })
        .collect();
    play
}

fn parts() -> [Part; 2] {
    [0, 1].map(|id| Part {
        name: format!("Test{id}"),
        at: START + Vec2::X * id as f32,
        dir: Vec2::X,
        human: id,
        kit: vec![],
        runes: 0,
        skills: Default::default(),
    })
}

#[test]
fn rapid_contacts_helpers_and_repeat_kills() {
    let mut p = world();
    for tick in 0..100 {
        p.incidents.begin(tick);
        p.hostile(0, 1, 100., 1.);
    }
    assert_eq!(p.judgments.len(), 1);
    assert_eq!(p.fighters[0].reputation, -1);
    p.hostile(2, 1, 50., 5.);
    p.hostile(0, 1, 45., 45.);
    assert_eq!(p.judgments[0].incident, p.judgments[2].incident);
    assert_ne!(p.judgments[1].incident, p.judgments[2].incident);
    assert_eq!(p.fighters[0].reputation, -2);
    assert_eq!(p.fighters[2].reputation, -1);
    p.hostile(2, 1, 0., 100.);
    assert_eq!(p.judgments.len(), 3);
    p.hostile(0, 1, 10., 100.);
    assert_eq!(p.fighters[0].reputation, -3);
}

#[test]
fn red_one_defense_uses_pre_death_mark_and_signed_credit() {
    let mut p = world();
    p.hostile(0, 1, 100., 0.);
    p.hostile(1, 0, 100., 20.);
    assert_eq!(p.fighters[1].reputation, 0);
    p.hostile(1, 0, 80., 80.);
    assert_eq!(p.fighters[0].reputation, 0);
    assert_eq!(p.fighters[1].reputation, 1);
    assert_eq!(p.judgments.last().unwrap().victim, [-1, 0]);
    p.hostile(0, 1, 100., 100.);
    assert_eq!(p.fighters[1].reputation, 0);
    assert_eq!(p.fighters[0].reputation, -2);
    p.hostile(1, 0, 100., 100.);
    assert_eq!(p.fighters[0].reputation, -1);
    assert_eq!(p.fighters[1].reputation, 1);
}

#[test]
fn contact_refreshes_incident_and_only_world_pvp_gets_protection() {
    let mut p = world();
    p.fighters[1].reputation = 3;
    assert_eq!(p.hostile(1, 1, 100., 100.), 100.);
    assert_eq!(p.hostile(0, 1, 100., 100.), 95.);
    p.incidents.begin(QUIET - 1);
    p.hostile(0, 1, 100., 1.);
    p.incidents.begin(QUIET);
    p.hostile(0, 1, 100., 1.);
    assert_eq!(p.fighters[0].reputation, -1);
    p.incidents.begin(2 * QUIET);
    p.hostile(0, 1, 100., 1.);
    assert_eq!(p.fighters[0].reputation, -2);
    p.hostile(2, 1, 95., 100.);
    assert_eq!(p.fighters[1].reputation, 2);
    assert_eq!(p.hostile(0, 1, 100., 1.), 1.);
    for mut arena in [
        Server::crowd(7, &parts()),
        Server::populate(parts().iter().map(Part::begin).collect()),
    ] {
        let (_, p) = arena.stage();
        p.fighters[1].reputation = 3;
        assert_eq!(p.hostile(0, 1, 100., 100.), 100.);
        assert!(p.judgments.is_empty());
    }
}

#[test]
fn whoever_carries_the_seal_never_loses_reputation() {
    let marks = |p: &Play| [0, 1, 2].map(|i| p.fighters[i].reputation);
    for sealed in [true, false] {
        let fresh = |marks: [i8; 3]| {
            let mut p = world();
            if sealed {
                p.seal(0);
                p.seal(0);
            }
            for (f, mark) in p.fighters.iter_mut().zip(marks) {
                f.reputation = mark;
            }
            p
        };
        // It strikes and kills somebody of good name, and then one more.
        let mut p = fresh([0, 2, 0]);
        p.hostile(0, 1, 100., 1.);
        let struck = marks(&p);
        p.hostile(0, 1, 90., 90.);
        let killed = marks(&p);
        p.hostile(0, 2, 90., 90.);
        let own = if sealed { [0, 0, 0] } else { [-1, -2, -3] };
        assert_eq!(struck, [own[0], 2, 0]);
        assert_eq!(killed, [own[1], 1, 0]);
        assert_eq!(marks(&p), [own[2], 1, 0]);
        assert_eq!(p.judgments.len(), 3);
        assert_eq!(p.judgments[1].attacker, [own[0], own[1]]);
        assert_eq!(p.judgments[1].victim, [2, 1]);
        // It dies with a good name, and with a bad one.
        for (mark, left) in [(2, if sealed { 2 } else { 1 }), (-2, -1), (0, 0)] {
            let mut p = fresh([mark, -3, 0]);
            p.hostile(1, 0, 50., 50.);
            assert_eq!(p.fighters[0].reputation, left);
            assert_eq!(p.judgments[0].victim, [mark, left]);
        }
        // Each red one that it kills still counts, up to three.
        let mut p = fresh([0, -2, -1]);
        for (whom, now) in [(1, 1), (2, 2), (1, 3)] {
            p.hostile(0, whom, 50., 50.);
            assert_eq!(p.fighters[0].reputation, now);
        }
    }
}
#[test]
fn nobody_lets_go_of_the_seal_and_it_is_still_there_after_the_grave() {
    use crate::sim::{Pad, items::Pick};
    let seal = items::index(items::SEAL).unwrap();
    let mut server = Server::crowd(7, &parts());
    let has = |s: &mut Server, id: usize| s.stage().1.fighters[id].gear.count(seal);
    server.stage().1.fighters[0].gear.pack = vec![Thing::new(items::index("U05").unwrap()); 28];
    server.stage().1.seal(0);
    server.stage().1.seal(0);
    let f = &server.stage().1.fighters[0];
    assert_eq!((f.gear.pack.len(), f.gear.count(seal)), (PACK_SLOTS, 1));
    assert_eq!(f.trade.owed.len(), 1);
    let place = f.gear.pack.iter().position(|t| t.item == seal).unwrap();
    for pick in [
        Pick::DropPack(place),
        Pick::DropStack(place),
        Pick::DropSome { place, count: 1 },
    ] {
        assert!(server.stage().1.fighters[0].gear.drop_pick(pick).is_none());
        let pad = Pad {
            pick: Some(pick),
            ..Default::default()
        };
        server.play_step([pad, Pad::default()]);
        assert_eq!(has(&mut server, 0), 1, "{pick:?}");
    }
    server.stage().0[0].hp = 0.;
    server.bury(0);
    let play = server.stage().1;
    let grave = play.grave_of(0).unwrap();
    assert_eq!(grave.gear.count(seal), 1);
    assert!(!crate::sim::ghost::may_take(grave, 1, seal));
    // The owner still counts as one who has it, and gets no second one.
    play.incidents.enabled = true;
    play.seal(0);
    play.hostile(0, 1, 100., 1.);
    assert_eq!(play.fighters[0].reputation, 0);
    assert_eq!(play.grave_of(0).unwrap().gear.count(seal), 1);
    assert_eq!((has(&mut server, 0), has(&mut server, 1)), (0, 0));
}

#[test]
fn only_a_landed_player_blow_starts_an_incident() {
    use crate::sim::{Beast, Pad};
    let mut server = Server::river_with(&parts(), |b| b == Beast::Crab);
    let (_, play) = server.stage();
    assert!(play.fighters[2].beast.is_some());
    play.hostile(2, 0, 10., 10.);
    play.hostile(0, 2, 10., 10.);
    assert!(play.judgments.is_empty());
    let mut contacts = 0;
    for tick in 0..60 {
        server.play_step([
            Pad {
                action: (tick == 5).then_some(Action::Punch),
                aim: START + Vec2::X * 6.,
                ..Default::default()
            },
            Pad::default(),
        ]);
        let (a, play) = server.stage();
        contacts += play.judgments.len();
        if a[1].hp == 100. {
            assert_eq!(play.fighters[0].reputation, 0);
        }
    }
    assert_eq!(contacts, 1);
    assert_eq!(server.stage().1.fighters[0].reputation, -1);
}

#[test]
fn weapon_then_poison_resolves_one_kill_without_trace() {
    let mut server = Server::river_with(&parts(), |_| false);
    let (a, p) = server.stage();
    p.fighters[1].reputation = 3;
    p.weapon_hit(0, 1, &mut a[1], 100., Vec2::ZERO);
    assert_eq!(a[1].hp, 5.);
    p.fighters[1]
        .ails
        .give(Ail::Poison, Bout::new(60, 0, Action::Knife, 20.));
    for _ in 0..60 {
        server.suffer();
    }
    let (a, p) = server.stage();
    assert_eq!(a[1].hp, 0.);
    assert_eq!(p.judgments.len(), 2);
    assert_eq!(p.fighters[0].reputation, -2);
    assert_eq!(p.fighters[1].reputation, 2);
}

#[cfg(feature = "minds")]
#[test]
fn saved_world_preserves_signed_marks_but_not_open_incidents() {
    use crate::link::moment::Moment;
    let mut server = Server::river_with(&parts(), |_| false);
    let (_, p) = server.stage();
    p.fighters[1].reputation = 3;
    p.hostile(0, 1, 100., 1.);
    let saved = Moment::of(server.snapshot(), &Default::default(), &Default::default());
    let json = serde_json::to_string(&saved).unwrap();
    let loaded: Moment = serde_json::from_str(&json).unwrap();
    let (mut server, ..) = loaded.wake(parts().to_vec(), 2);
    let (_, p) = server.stage();
    assert_eq!(p.fighters[0].reputation, -1);
    assert_eq!(p.fighters[1].reputation, 3);
    assert!(p.incidents.active.is_empty());
}
