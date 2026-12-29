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
