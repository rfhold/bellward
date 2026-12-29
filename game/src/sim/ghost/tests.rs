use super::*;
use crate::sim::play::Action;

const ME: usize = 0;
const OTHER: usize = 1;

fn part(name: &str, at: Vec2, kit: &[&'static str]) -> Part {
    Part {
        name: name.into(),
        at,
        dir: Vec2::X,
        human: 0,
        kit: kit.to_vec(),
        runes: 100,
        skills: Default::default(),
    }
}
const FULL: [&str; 9] = [
    "A03", "G02", "X01", "X02", "X03", "X04", "X05", "X06", "J07",
];
fn pair(at: Vec2) -> Server {
    let one = part("one", at, &FULL);
    Server::crowd(3, &[one, part("two", at + vec2(3., 0.), &FULL)])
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

fn south(d: f32) -> Vec2 {
    let mut at = vec2(-329., 193.);
    for _ in 0..12 {
        at.y += d - TERRAIN.ocean(at);
    }
    assert!((TERRAIN.ocean(at) - d).abs() < 0.01, "{at}");
    at
}

#[test]
fn the_mount_and_rider_go_over_the_falls_together() {
    let at = south(FALLS - 1.);
    let mut s = Server::river(&[part("one", at, &FULL)]);
    let (a, p) = s.stage();
    let j = a
        .iter()
        .position(|a| a.kind == Body::Beast(Beast::Donkey))
        .unwrap();
    let cargo = items::Thing::new(items::index("Z38").unwrap());
    let m = p.fighters[j].mount.get_or_insert_with(Box::default);
    m.owner = "one".into();
    m.pack.push(cargo.clone());
    a[j].at = at;
    a[j].lift = 0.;
    p.fighters[j].previous_at = at;
    p.land.stray(j);
    p.fighters[ME].saddle = Some(j);
    let had = things(&p.fighters[ME].gear);
    for _ in 0..30 {
        s.play_step([Pad::default()]);
        if s.state.actors[j].hp == 0. {
            break;
        }
        assert_eq!(play(&s).fighters[ME].saddle, Some(j));
    }
    assert_eq!(s.state.actors[j].hp, 0.);
    assert!(TERRAIN.ocean(s.state.actors[j].at) < FALLS);
    assert_eq!(play(&s).fighters[j].mount.as_ref().unwrap().pack, [cargo]);
    assert_eq!(s.state.actors[ME].kind, Body::Gone);
    assert!(play(&s).fighters[ME].saddle.is_none());
    assert!(!ghost(&s).bound);
    let grave = play(&s).grave_of(ME).unwrap();
    assert_eq!(things(&grave.gear), had);
    assert_eq!(depth(grave.at), 0.);
    assert!(foot::walkable(grave.at));
}

#[test]
fn the_current_takes_a_swimmer_and_the_grave_washes_ashore() {
    let at = south(FALLS - 1.);
    let mut s = Server::river(&[part("one", at, &FULL)]);
    assert_eq!(TERRAIN.current(south(24.9)), Vec2::ZERO);
    assert!(TERRAIN.current(south(35.)).y > 1.);
    assert!(TERRAIN.current(at).y > 5.);
    let had = things(&play(&s).fighters[ME].gear);
    for _ in 0..30 {
        s.play_step([Pad::default()]);
        if s.state.actors[ME].hp == 0. {
            break;
        }
    }
    assert_eq!(s.state.actors[ME].kind, Body::Gone);
    assert!(!ghost(&s).bound);
    let grave = play(&s).grave_of(ME).unwrap();
    assert_eq!(things(&grave.gear), had);
    assert!(grave.at.distance(TERRAIN.beach(at)) < 7., "{:?}", grave.at);
    assert_eq!(depth(grave.at), 0.);
    assert!(foot::walkable(grave.at));
    s.stage().1.fighters[ME].ghost.as_mut().unwrap().me.at = at;
    walk(&mut s, south(FALLS + 2.), 60);
    assert!(TERRAIN.ocean(ghost(&s).me.at) < FALLS);
}

#[test]
fn a_ghost_keeps_to_the_cave_until_the_grave_is_dug() {
    let mut at = cave::HALL;
    while cave::PLAN.under(at + Vec2::X * 1.5) {
        at.x += 0.25;
    }
    let mut s = Server::river(&[part("one", at, &FULL)]);
    s.stage().0[ME].lift = cave::FLOOR;
    kill(&mut s);
    walk(&mut s, at + Vec2::X * 5., 120);
    let me = ghost(&s).me;
    assert!(
        cave::PLAN.under(me.at) && me.lift == cave::FLOOR,
        "{:?}",
        me
    );
    give_up(&mut s);
    assert!(!ghost(&s).bound);
    assert!(ghost(&s).me.lift >= 0.);
    let grave = play(&s).grave_of(ME).unwrap();
    assert!(foot::walkable(grave.stand()));
    assert!(WORLD.room(grave.stand(), 0.));
}

#[test]
fn a_thing_lost_in_the_cave_pool_reaches_its_bank() {
    let mut s = Server::river(&[part("one", start::START, &FULL)]);
    let (actors, play) = s.stage();
    play.shed(
        items::Thing::new(items::index("A01").unwrap()),
        cave::POOL,
        cave::FLOOR,
        actors,
    );
    let l = play.items.last().unwrap();
    assert_eq!(l.lift, cave::FLOOR);
    assert!(l.at.distance(cave::POOL) < 6.);
    assert_eq!(cave::depth(l.at), 0.);
    assert!(foot::reached(l.at, foot::storey(l.lift)));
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
    s.equip(ME, items::THREEFOLD);
    s.stage().1.fighters[ME].gear.belt[items::PICKAXE] = items::index("I07");
    let had = things(&play(&s).fighters[ME].gear);
    kill(&mut s);
    let body = s.state.actors[ME].at;
    give_up(&mut s);
    let grave = play(&s).grave_of(ME).unwrap().clone();
    assert!(grave.at.distance(body) < 1.5, "{:?} {body:?}", grave.at);
    assert_eq!(things(&grave.gear), had);
    assert_eq!(
        grave.gear.item(items::NECKLACE).unwrap().id,
        items::THREEFOLD
    );
    assert!(play(&s).fighters[ME].gear.worn.iter().all(|w| w.is_none()));
    assert!(ghost(&s).me.at.distance(Vec2::ZERO) < 0.1);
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
    assert!(me.kind == Body::Person && me.hp == Numbers::default().healing.grave);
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
        let to = grave_place(at, Vec2::Y, actors, &graves, &Land::default(), false);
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
/// Any place in the world with a floor or without, at some height.
fn everywhere() -> Vec<(Vec2, f32, String)> {
    let mut all = vec![];
    for t in crate::build::TOWN.iter().filter(|t| t.is_building()) {
        for s in 0..t.site.plan.storeys.len() {
            let at = t.middle() + Vec2::from_angle(s as f32 * 2.) * (s as f32 * 0.4);
            all.push((at, s as f32 * crate::build::STOREY, t.label.to_string()));
        }
    }
    for o in &WORLD.openings {
        let kind = if o.door { "door" } else { "stair or bridge" };
        all.push((o.at, o.low, kind.into()));
    }
    for d in &TERRAIN.decks {
        all.extend([0.1, 0.5, 0.9].map(|t| (d.a.lerp(d.b, t), 0.5, "deck".into())));
    }
    for c in &TERRAIN.cliffs {
        let rim = c.rim.iter().step_by(c.rim.len() / 12 + 1);
        all.extend(rim.map(|p| (*p, 0., "cliff".into())));
    }
    for i in 0..100 {
        let part = vec2(i as f32 * 0.618, i as f32 * 0.755).fract();
        all.push((
            WORLD.low + (WORLD.high - WORLD.low) * part,
            0.,
            "land".into(),
        ));
    }
    all.retain(|a| {
        a.0.cmpge(WORLD.low).all() && a.0.cmple(WORLD.high).all() && TERRAIN.ocean(a.0) < FALLS
    });
    all
}
#[test]
fn graves_of_the_world_lie_in_the_open() {
    let s = Server::river(&[part("one", start::START, &[])]);
    let (actors, land) = (&s.state.actors, &s.state.play.as_ref().unwrap().land);
    let all = everywhere();
    assert!(all.len() >= 200, "{}", all.len());
    let fits = |p: Vec2| {
        let mut around = (0..40).map(|i| p + Vec2::from_angle(i as f32) * (i as f32 * 0.015));
        around.all(|q| {
            let house = crate::build::TOWN.iter().filter(|t| t.is_building());
            let house = house.flat_map(|t| (0..t.site.plan.storeys.len()).map(move |s| (t, s)));
            depth(q) == 0.
                && TERRAIN.deck(q).is_none()
                && TERRAIN.cliff(q).is_none()
                && WORLD.floor(q, 90.) == 0.
                && WORLD.room(q, 0.)
                && house.into_iter().all(|(t, s)| !t.inside(q, s))
        }) && foot::walkable(p + Vec2::Y * STAND)
            && (WORLD.openings.iter())
                .filter(|o| o.low < 1.5)
                .all(|o| o.at.distance(p) > 1.)
            && (actors.iter())
                .filter(|a| a.kind.rooted())
                .all(|a| a.at.distance(p) > a.radius() + 0.3)
    };
    let (mut far, mut long) = ((0., String::new()), 0.);
    for (at, _, what) in &all {
        let began = std::time::Instant::now();
        // The wall of First Bell parts the graves too.
        let learns = bell::inside(*at);
        let to = grave_place(*at, Vec2::Y, actors, &[], land, learns);
        long = began.elapsed().as_secs_f32().max(long);
        assert!(fits(to), "{what} at {at}: {to}");
        if to.distance(*at) > far.0 {
            far = (to.distance(*at), format!("{what} at {at}: {to}"));
        }
        // None is nearer that is plainly good for all around it.
        let near = foot::around(*at).take_while(|p| p.distance(*at) < to.distance(*at) - 0.3);
        let better = near.step_by(7).find(|p| {
            bell::inside(*p) == learns && open_ground(&WORLD, *p, Vec2::Y) && {
                let dry = (0..60)
                    .all(|i| depth(*p + Vec2::from_angle(i as f32) * (i as f32 * 0.05)) == 0.);
                dry && actors
                    .iter()
                    .all(|a| !a.kind.rooted() || a.at.distance(*p) > 4.)
            }
        });
        assert!(better.is_none(), "{what} at {at}: {to}, but {better:?}");
    }
    println!(
        "{} places, the farthest {far:?}, the longest search {:.2} ms",
        all.len(),
        long * 1e3
    );
}
#[test]
fn a_ghost_takes_the_stairs_and_no_cliff() {
    let mut s = Server::river(&[part("one", start::START, &[])]);
    s.state.actors[0].hp = 0.;
    for _ in 0..30 {
        s.play_step([Pad::default()]);
    }
    s.bury(0);
    assert_eq!(ghost(&s).me.at, start::START);
    let walk = |s: &mut Server, from: Vec2, lift: f32, way: Vec2, ticks: u32| {
        let g = s.state.play.as_mut().unwrap().fighters[0].ghost.as_mut();
        let g = g.unwrap();
        (g.me.at, g.me.lift, g.me.locomotion) = (from, lift, Vec2::ZERO);
        for _ in 0..ticks {
            s.play_step([Pad {
                movement: way,
                ..Pad::default()
            }]);
        }
        let g = ghost(s);
        (g.me.at, g.me.lift)
    };
    let inn = crate::build::TOWN
        .iter()
        .find(|t| t.label == "inn")
        .unwrap();
    let foot = (WORLD.openings.iter())
        .filter(|o| !o.door && o.low < 1. && inn.inside(o.at, 0))
        .find_map(|o| {
            [o.way, -o.way].into_iter().find_map(|way| {
                let mut me = (o.at - way * 0.3, 0.);
                (0..160).find_map(|_| {
                    me = walk(&mut s, me.0, me.1, way, 4);
                    (me.1 > crate::build::STOREY - 0.05).then_some((me.0, way))
                })
            })
        });
    let (top, way) = foot.expect("no way up in the inn");
    // Through the wall of the inn it comes down again, for nothing ties it there.
    let (out, lift) = walk(&mut s, top, crate::build::STOREY, way, 600);
    assert!(!inn.inside(out, 1) && lift < 0.5, "{out} {lift}");
    // And back down over the stairs.
    let (_, lift) = walk(&mut s, top, crate::build::STOREY, -way, 200);
    assert!(lift < 0.5, "{lift}");

    let mut met = 0;
    for c in &TERRAIN.cliffs {
        let middle = c.rim.iter().sum::<Vec2>() / c.rim.len() as f32;
        for i in 0..16 {
            let way = Vec2::from_angle(i as f32 * 0.39);
            let edge = (0..400).map(|k| middle - way * (k as f32 * 0.25));
            let edge = edge.into_iter().find(|p| to_rim(&c.rim, *p) < -2.);
            let Some(from) = edge.filter(|p| {
                p.cmpge(WORLD.low + 1.).all()
                    && p.cmple(WORLD.high - 1.).all()
                    && TERRAIN.cliffs.iter().all(|c| to_rim(&c.rim, *p) < -1.)
            }) else {
                continue;
            };
            let (to, _) = walk(&mut s, from, 0., way, 300);
            assert!(TERRAIN.cliff(to).is_none(), "{from} {to}");
            met += 1;
        }
    }
    assert!(met > 8, "{met}");
    for (from, way) in [(WORLD.low, -Vec2::ONE), (WORLD.high, Vec2::ONE)] {
        let (to, _) = walk(
            &mut s,
            from.clamp(WORLD.low + 5., WORLD.high - 5.),
            0.,
            way,
            300,
        );
        assert!(
            to.cmpge(WORLD.low).all() && to.cmple(WORLD.high).all(),
            "{to}"
        );
    }
}

#[test]
fn a_ghost_on_its_way_to_the_grave_floats_over_a_cave_mouth() {
    let mut s = Server::river(&[part("one", start::START, &[])]);
    s.state.actors[0].hp = 0.;
    for _ in 0..30 {
        s.play_step([Pad::default()]);
    }
    s.bury(0);
    assert!(!ghost(&s).bound);
    let mut go = |from: Vec2, lift: f32, way: Vec2| {
        let g = s.state.play.as_mut().unwrap().fighters[0].ghost.as_mut();
        let g = g.unwrap();
        (g.me.at, g.me.lift, g.me.locomotion) = (from, lift, Vec2::ZERO);
        for _ in 0..240 {
            s.play_step([Pad {
                movement: way,
                ..Pad::default()
            }]);
            let me = ghost(&s).me;
            assert!(lift < 0. || me.lift > -0.7, "{from} {way} {me:?}");
        }
        ghost(&s).me.lift
    };
    for mouth in cave::mouths() {
        let middle = (cave::top(mouth) + cave::foot(mouth)) / 2.;
        for i in 0..8 {
            let way = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4);
            go(middle - way * 6., 0., way);
        }
        // One that an older game left down there comes up again.
        assert!(
            go(cave::foot(mouth), cave::FLOOR, Vec2::ZERO) > -0.7,
            "{mouth}"
        );
    }
}
