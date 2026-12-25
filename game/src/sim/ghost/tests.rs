use super::*;
use crate::sim::play::Action;

const ME: usize = 0;
const OTHER: usize = 1;

fn part(name: &str, at: Vec2, team: u8, kit: &[&'static str]) -> Part {
    Part {
        name: name.into(),
        at,
        dir: Vec2::X,
        team,
        human: 0,
        kit: kit.to_vec(),
        runes: 100,
    }
}
const FULL: [&str; 9] = [
    "A03", "G02", "X01", "X02", "X03", "X04", "X05", "X06", "J07",
];
fn pair(at: Vec2) -> Server {
    let one = part("one", at, 1, &FULL);
    Server::crowd(3, &[one, part("two", at + vec2(3., 0.), 2, &FULL)])
}
fn play(s: &Server) -> &Play {
    s.state.play.as_ref().unwrap()
}
fn ghost(s: &Server) -> &Ghost {
    play(s).fighters[ME].ghost.as_ref().unwrap()
}
fn kill(s: &mut Server) {
    s.stage().0[ME].hp = 0.;
    s.play_step([Pad::default(); 2]);
}
fn hold(s: &Server) -> Pad {
    Pad {
        aim: s.state.self_of(ME).at + Vec2::X,
        hold: true,
        ..Pad::default()
    }
}
fn give_up(s: &mut Server) {
    s.play_step([Pad::default(); 2]);
    for _ in 0..HOLD_TICKS {
        s.play_step([hold(s), Pad::default()]);
    }
}
fn walk(s: &mut Server, to: Vec2, ticks: u32) {
    for _ in 0..ticks {
        let to = to - s.state.self_of(ME).at;
        let movement = if to.length() > 0.2 {
            to.normalize()
        } else {
            Vec2::ZERO
        };
        let pad = Pad {
            movement,
            sprint: movement != Vec2::ZERO,
            aim: s.state.self_of(ME).at + movement,
            ..Pad::default()
        };
        s.play_step([pad, Pad::default()]);
    }
}
fn things(g: &Gear) -> String {
    let mut g = g.clone();
    g.rests = [0; 2];
    format!("{g:?}")
}

#[test]
fn a_bound_ghost_stays_near_its_body() {
    let mut s = pair(vec2(-3., 6.));
    kill(&mut s);
    assert!(ghost(&s).bound);
    walk(&mut s, vec2(15., 6.), 300);
    let gap = ghost(&s).me.at.distance(s.state.actors[ME].at);
    assert!((gap - TETHER).abs() < 0.01, "{gap}");
    // A pushed body pulls it along.
    s.stage().0[ME].at = vec2(-9., 9.);
    s.play_step([Pad::default(); 2]);
    let gap = ghost(&s).me.at.distance(s.state.actors[ME].at);
    assert!(gap <= TETHER + 0.01, "{gap}");
}
#[test]
fn giving_up_needs_the_whole_time_and_a_fresh_press() {
    let mut s = pair(vec2(-3., 6.));
    s.stage().0[ME].hp = 0.;
    for _ in 0..3 * HOLD_TICKS {
        // The key was down when it died.
        s.play_step([hold(&s), Pad::default()]);
    }
    assert!(ghost(&s).bound);
    s.play_step([Pad::default(); 2]);
    for _ in 0..HOLD_TICKS - 1 {
        s.play_step([hold(&s), Pad::default()]);
    }
    assert!(ghost(&s).bound && ghost(&s).held == HOLD_TICKS - 1);
    s.play_step([Pad::default(); 2]);
    assert_eq!(ghost(&s).held, 0);
    give_up(&mut s);
    assert!(!ghost(&s).bound && play(&s).graves.len() == 1);
}
#[test]
fn a_life_goes_to_the_grave_and_back() {
    let mut s = pair(vec2(-3., 6.));
    let had = things(&play(&s).fighters[ME].gear);
    kill(&mut s);
    let body = s.state.actors[ME].at;
    give_up(&mut s);
    let grave = play(&s).grave_of(ME).unwrap().clone();
    assert!(grave.at.distance(body) < 1.5, "{:?} {body:?}", grave.at);
    assert_eq!(things(&grave.gear), had);
    assert!(play(&s).fighters[ME].gear.worn.iter().all(|w| w.is_none()));
    assert!(ghost(&s).me.at.distance(start_place()) < 0.1);
    // Not from afar.
    s.play_step([Pad::default(); 2]);
    for _ in 0..2 * HOLD_TICKS {
        s.play_step([hold(&s), Pad::default()]);
    }
    assert!(play(&s).fighters[ME].ghost.is_some());
    walk(&mut s, grave.at, 240);
    give_up(&mut s);
    let me = &s.state.actors[ME];
    assert!(play(&s).fighters[ME].ghost.is_none() && play(&s).graves.is_empty());
    assert!(me.kind == Body::Person && me.hp == RISE_HEALTH);
    assert!(me.at.distance(grave.stand()) < 1.);
    assert_eq!(things(&play(&s).fighters[ME].gear), had);
    walk(&mut s, vec2(3., 9.), 200);
    assert!(
        s.state.actors[ME].at.distance(vec2(3., 9.)) < 0.5,
        "it cannot walk"
    );
}
fn revive(s: &mut Server, ticks: u32) {
    for _ in 0..ticks {
        let pad = Pad {
            aim: s.state.actors[ME].at,
            action: Some(Action::Cast(Revive)),
            power: 1,
            ..Pad::default()
        };
        s.play_step([Pad::default(), pad]);
    }
}
#[test]
fn a_friend_revives_only_a_bound_one() {
    // On dry ground, elsewhere, and in the water.
    for to in [None, Some(vec2(-5., 8.)), Some(land::POND)] {
        let mut s = pair(vec2(-3., 6.));
        let had = things(&play(&s).fighters[ME].gear);
        if let Some(to) = to {
            let (actors, play) = s.stage();
            (actors[ME].at, play.fighters[ME].previous_at) = (to, to);
            let by = contour_near(to);
            (actors[OTHER].at, play.fighters[OTHER].previous_at) = (by, by);
        }
        kill(&mut s);
        for _ in 0..90 {
            s.play_step([Pad::default(); 2]);
        }
        revive(&mut s, 60);
        assert!(s.state.actors[ME].hp > 0., "{to:?}");
        assert!(play(&s).fighters[ME].ghost.is_none());
        assert_eq!(things(&play(&s).fighters[ME].gear), had);
    }
    let mut s = pair(vec2(-3., 6.));
    kill(&mut s);
    give_up(&mut s);
    let by = play(&s).graves[0].stand();
    let (actors, all) = s.stage();
    (actors[OTHER].at, all.fighters[OTHER].previous_at) = (by, by);
    revive(&mut s, 200);
    assert!(s.state.actors[ME].hp <= 0. && !ghost(&s).bound);
    assert_eq!(play(&s).graves.len(), 1);
}
/// A dry place from which a spell gets to `at`.
fn contour_near(at: Vec2) -> Vec2 {
    if depth(at) > 0. {
        land::contour(1.57, 1.05)
    } else {
        at + vec2(2., 0.)
    }
}
#[test]
fn graves_find_dry_and_free_ground() {
    let s = pair(vec2(-3., 6.));
    let actors = &s.state.actors;
    let solid = |p: Vec2| {
        (actors.iter())
            .filter(|a| a.kind.rooted())
            .any(|a| a.at.distance(p) < a.radius() + 0.38)
    };
    let mut graves = vec![];
    let rock = actors.iter().find(|a| a.kind == Body::Rock).unwrap().at;
    let tree = actors.iter().find(|a| a.kind == Body::Post).unwrap().at;
    let edge = vec2(20.9, -20.9);
    for at in [
        land::POND,
        land::POND,
        rock,
        tree,
        edge,
        edge,
        vec2(0., 8.),
        vec2(0., 8.1),
    ] {
        let to = grave_place(at, Vec2::Y, actors, &graves);
        let g = Grave {
            owner: 0,
            at: to,
            dir: Vec2::Y,
            gear: Gear::default(),
            age: 0,
        };
        assert!(depth(to) == 0. && depth(g.stand()) == 0., "{at:?} {to:?}");
        assert!(!solid(to) && !solid(g.stand()), "{at:?} {to:?}");
        assert!(to.distance(at) < 8., "{at:?} {to:?}");
        for o in &graves {
            assert!(o.at.distance(to) >= APART);
        }
        graves.push(g);
    }
}
#[test]
fn nobody_else_may_take_anything() {
    let mut s = pair(vec2(-3., 6.));
    kill(&mut s);
    // From the body.
    let had = things(&play(&s).fighters[ME].gear);
    let near = |s: &mut Server, at: Vec2| {
        let (actors, play) = s.stage();
        play.items.clear();
        (actors[OTHER].at, play.fighters[OTHER].previous_at) = (at, at);
    };
    let body = s.state.actors[ME].at;
    near(&mut s, body);
    let own = things(&play(&s).fighters[OTHER].gear);
    let greedy = |s: &mut Server| {
        for t in 0..400 {
            let pad = Pad {
                aim: s.state.actors[ME].at,
                pickup: t % 20 == 0,
                hold: t % 200 > 2,
                ..Pad::default()
            };
            s.play_step([Pad::default(), pad]);
        }
    };
    greedy(&mut s);
    assert_eq!(things(&play(&s).fighters[ME].gear), had);
    give_up(&mut s);
    let grave = play(&s).graves[0].clone();
    assert!(!may_take(&grave, OTHER, 0) && may_take(&grave, ME, 0));
    near(&mut s, grave.stand());
    greedy(&mut s);
    assert_eq!(things(&play(&s).graves[0].gear), had);
    assert_eq!(things(&play(&s).fighters[OTHER].gear), own);
}

const ACTIONS: [Action; 9] = [
    Action::Sword,
    Action::Knife,
    Action::Axe,
    Action::Pick,
    Action::Punch,
    Action::Staff,
    Action::Wand,
    Action::Bow,
    Action::Block,
];
fn spells() -> impl Iterator<Item = Action> {
    (BOOK.into_iter().chain([Lance, Vortex])).map(Action::Cast)
}
/// Everything but the ghost itself.
fn rest(s: &Server) -> String {
    let mut s = s.state.clone();
    for f in &mut s.play.as_mut().unwrap().fighters {
        f.ghost = None;
    }
    format!("{s:?}")
}
/// The ghost presses every button in the middle of a fight, in one of two equal worlds.
#[test]
fn a_ghost_changes_nothing_and_nothing_changes_it() {
    for free in [false, true] {
        for action in spells().chain(ACTIONS) {
            let mut worlds = [0; 3].map(|_| {
                let mut s = pair(vec2(-3., 7.));
                kill(&mut s);
                for _ in 0..=LAST {
                    s.play_step([Pad::default(); 2]);
                }
                if free {
                    give_up(&mut s);
                }
                s.endless(OTHER, true);
                s
            });
            for t in 0..240u32 {
                if worlds[0].state.actors[ME].hp > 0. {
                    assert!(action == Action::Cast(Revive) && !free);
                    break;
                }
                let at = worlds[0].state.self_of(ME).at;
                let me = worlds[0].state.actors[OTHER].at;
                let wild = Pad {
                    aim: me,
                    ground: me,
                    movement: (me - at).normalize_or(Vec2::X),
                    sprint: t % 90 > 40,
                    roll: t % 50 == 7,
                    ring: (t % 60 == 9).then_some(0),
                    action: spells().chain(ACTIONS).nth(t as usize / 8),
                    power: 2,
                    pickup: t % 30 == 3,
                    hold: false,
                    drop: t % 70 == 5,
                    quaff: t % 40 == 1,
                    own: (t % 25 == 0).then_some(4),
                    pick: (t % 35 == 0).then_some(items::Pick::Wear(0)),
                    ..Pad::default()
                };
                let foe = Pad {
                    aim: at,
                    ground: at,
                    action: (t % 80 < 70).then_some(action),
                    power: 3,
                    pickup: t % 40 == 0,
                    ..Pad::default()
                };
                let [a, b, c] = &mut worlds;
                a.play_step([wild, foe]);
                b.play_step([Pad::default(), foe]);
                // Here nobody attacks.
                c.play_step([wild, Pad::default()]);
                if t % 12 == 0 || t == 239 {
                    assert_eq!(rest(a), rest(b), "{free} {action:?} {t}");
                }
                if free {
                    let place = |s: &Server| (ghost(s).me.at, ghost(s).me.dir, ghost(s).me.hp);
                    assert_eq!(place(a), place(c), "{action:?} {t}");
                }
            }
        }
    }
}
#[test]
fn the_people_of_the_grounds_only_fall() {
    let mut s = Server::grounds(1);
    s.stage().0[ME].hp = 0.;
    s.stage().0[OTHER].hp = 0.;
    s.play_step([Pad::default(); 2]);
    let play = play(&s);
    assert!(play.fighters[ME].ghost.is_some() && play.fighters[OTHER].ghost.is_none());
}
