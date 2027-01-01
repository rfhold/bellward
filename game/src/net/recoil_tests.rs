//! How a body gives way to ice must show in every window, also for somebody who joins in the middle.
use super::*;
use crate::{
    bots::Bonds,
    link::sheet::{Folder, Ground},
    sim::{
        Action, Part, Snapshot, Spell,
        items::{self, PAGES, Page},
        start::START,
    },
};
use glam::{Vec2, Vec3};
use std::{env, fs, process::Command};

fn person(x: f32) -> Part {
    Part {
        name: format!("One{x}"),
        at: START + Vec2::X * x,
        dir: Vec2::X,
        human: 1,
        kit: vec![],
        runes: 0,
        skills: Default::default(),
    }
}
fn pose(s: &Snapshot) -> ([Vec3; 17], bool) {
    let bent = s.recoiled();
    let of = bent.as_ref().unwrap_or(s);
    let f = &of.play.as_ref().unwrap().fighters[1];
    (f.joints(&of.actors[1], of.tick), f.shown.is_some())
}

/// A new world in a home of its own, in another process. None in the process that started it.
fn opened(test: &str, name: &str) -> Option<(World, Server)> {
    const HOME: &str = "BELL_RECOIL_TEST";
    if env::var_os(HOME).is_none() {
        let path = env::temp_dir().join(format!("bellward-{name}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let status = Command::new(env::current_exe().unwrap())
            .args(["--exact", &format!("net::recoil_tests::{test}")])
            .env("XDG_DATA_HOME", &path)
            .env(HOME, "1")
            .status();
        fs::remove_dir_all(path).unwrap();
        assert!(status.unwrap().success());
        return None;
    }
    let files = Folder::open(name, "test", true).unwrap();
    files.save_ground(&Ground::default()).unwrap();
    drop(files);
    Some(World::open_to(name, "test", 0, false, Some(8)).unwrap())
}

#[test]
fn a_flinch_shows_in_every_window() {
    let Some((world, _)) = opened("a_flinch_shows_in_every_window", "tarn") else {
        return;
    };
    for (spell, hold) in [(Spell::Lance, 40), (Spell::Ice, 80), (Spell::Flash, 12)] {
        let mut server = Server::river(&[person(0.), person(2.4), person(6.)]);
        let f = &mut server.stage().1.fighters[0];
        f.endless = true;
        f.gear.equip(items::index("G02").unwrap());
        f.gear.book = PAGES.map(Page::new).to_vec();
        // One window that stays open through all of it, and a new one in every tick.
        let mut open: Option<Server> = None;
        let mut shown = 0;
        for t in 0..120 {
            server.play_step([Pad {
                aim: START + Vec2::X * 2.4,
                ground: START + Vec2::X * 2.4,
                power: 1,
                action: (t < hold).then_some(Action::Cast(spell)),
                ..Pad::default()
            }]);
            let sent = Picture::of(&world, server.snapshot(), 2, 0, 0, vec![]);
            let received: Picture =
                serde_json::from_slice(&serde_json::to_vec(&sent).unwrap()).unwrap();
            let (here, bent) = pose(server.snapshot());
            shown += usize::from(bent);
            let mut new = Server::display(sent.slots);
            let open = open.get_or_insert_with(|| Server::display(sent.slots));
            for window in [&mut new, open] {
                received.put(window.screen(), &mut Bonds::default());
                let (there, same) = pose(window.snapshot());
                assert_eq!(bent, same, "{spell:?} {t}");
                let far = (here.iter().zip(&there)).fold(0_f32, |m, (a, b)| m.max(a.distance(*b)));
                assert!(far < 0.02, "{spell:?} {t}: {far}");
            }
        }
        assert!(shown > 8, "{spell:?}: {shown}");
    }
}

/// Whoever joins in the middle of ice gets all that its picture is made of.
#[test]
fn ice_for_a_newcomer() {
    let Some((world, _)) = opened("ice_for_a_newcomer", "firth") else {
        return;
    };
    for (spell, hold) in [(Spell::Lance, 22), (Spell::Ice, 80), (Spell::Flash, 12)] {
        for wet in [0., 5.] {
            let mut server = Server::river(&[person(0.), person(2.4), person(6.)]);
            let (_, play) = server.stage();
            let f = &mut play.fighters[0];
            f.endless = true;
            f.gear.equip(items::index("G02").unwrap());
            f.gear.book = PAGES.map(Page::new).to_vec();
            play.fighters[1].wet = wet;
            let mut seen = 0;
            for t in 0..130 {
                server.play_step([Pad {
                    aim: START + Vec2::X * 2.4,
                    ground: START + Vec2::X * 2.4,
                    power: 1,
                    action: (t < hold).then_some(Action::Cast(spell)),
                    ..Pad::default()
                }]);
                if t % 5 != 0 {
                    continue;
                }
                let sent = Picture::of(&world, server.snapshot(), 2, 0, 0, vec![]);
                let received: Picture =
                    serde_json::from_slice(&serde_json::to_vec(&sent).unwrap()).unwrap();
                let mut new = Server::display(sent.slots);
                received.put(new.screen(), &mut Bonds::default());
                let all = |s: &Snapshot| {
                    let ours = |e: &&crate::sim::Effect| e.owner == 0;
                    let one = |e: &crate::sim::Effect| {
                        (
                            e.kind,
                            e.born,
                            e.age,
                            e.a,
                            e.b,
                            e.stack,
                            e.direct,
                            e.contact_ticks,
                        )
                    };
                    let now: Vec<_> = s.effects.iter().filter(ours).map(one).collect();
                    let past: Vec<_> = s.stream_history.iter().filter(ours).map(one).collect();
                    let (a, f) = (&s.actors[1], &s.play.as_ref().unwrap().fighters[1]);
                    let body = (a.chill, a.grip, a.grip_start, f.frozen, f.ice_pose);
                    // Nothing drawn reads the range. Without an end it arrives as 0.
                    format!(
                        "{now:?} {past:?} {:?} {:?} {:?} {body:?}",
                        s.grains, s.flows, s.frost
                    )
                    .replace("range: inf", "range: 0.0")
                };
                seen += usize::from(!server.snapshot().effects.is_empty());
                assert_eq!(
                    all(new.snapshot()),
                    all(server.snapshot()),
                    "{spell:?} {wet} {t}"
                );
            }
            assert!(seen > 2, "{spell:?}: {seen}");
        }
    }
}
