//! Everything in the world that can be worked: where it stands, who can work it, what comes of it.
mod fixed;

use bellward_effects::sim::{
    Action, Actor, Balance, Body, Event, Numbers, Pad, Play, Refusal, Server, Skill, Sort, Spot,
    WORLD, foot, items,
};
use bellward_effects::terrain::cave;
use glam::{Vec2, vec2};

const HOLD: Pad = Pad {
    aim: Vec2::ZERO,
    ground: Vec2::ZERO,
    movement: Vec2::ZERO,
    sprint: false,
    roll: false,
    ring: None,
    action: None,
    off: false,
    power: 0,
    pickup: false,
    hold: true,
    work: None,
    make: None,
    check_recipe: None,
    drop: false,
    quaff: false,
    own: None,
    pick: None,
    press: None,
    trade: None,
};
const PRESS: Pad = Pad {
    pickup: true,
    ..HOLD
};
const LET_GO: Pad = Pad {
    hold: false,
    ..HOLD
};

fn play(s: &Server) -> &Play {
    s.snapshot().play.as_ref().unwrap()
}
fn id(name: &str) -> u16 {
    let at = items::ITEMS.iter().position(|i| i.name == name);
    at.unwrap_or_else(|| panic!("no {name}")) as u16
}
fn aimed(s: &Server, at: Vec2, pad: Pad) -> Pad {
    let _ = s;
    Pad {
        aim: at,
        ground: at,
        ..pad
    }
}
/// The first spot of a sort in the world.
fn find(s: &Server, sort: Sort) -> (Spot, Vec2) {
    let actors = &s.snapshot().actors;
    let rooted = (0..actors.len()).map(Spot::Rooted);
    let all = rooted.chain((0..play(s).plants.len()).map(Spot::Plant));
    all.filter(|spot| {
        play(s)
            .spot_at(*spot, actors)
            .is_some_and(|(k, _)| k == sort)
    })
    .map(|spot| (spot, play(s).spot_at(spot, actors).unwrap().1))
    .find(|(_, at)| place_beside(s, sort, *at).is_some())
    .unwrap_or_else(|| panic!("no {sort:?}"))
}
/// A free place on foot from which it can be worked.
fn place_beside(s: &Server, sort: Sort, at: Vec2) -> Option<Vec2> {
    place_beside_at(s, sort, at, 0.)
}
fn place_beside_at(s: &Server, sort: Sort, at: Vec2, lift: f32) -> Option<Vec2> {
    let far = match sort {
        Sort::Ancient => 1.5,
        _ if sort.rock() => 1.6,
        _ if sort.tree() => 1.1,
        _ => 0.95,
    };
    let free = |p: Vec2| {
        s.snapshot().actors.iter().skip(1).all(|a| {
            !a.kind.rooted() || a.hp <= 0. || a.lift != lift || a.at.distance(p) > a.radius() + 0.42
        })
    };
    (0..24)
        .map(|k| at + Vec2::from_angle(k as f32 * 0.2618) * far)
        .find(|&p| {
            let reachable = if lift == cave::FLOOR {
                WORLD.room(p, lift) && WORLD.stand(p, lift) == lift && cave::depth(p) < 0.5
            } else {
                foot::walkable(p)
            };
            reachable && free(p)
        })
}
/// Somebody at a spot, alone in the world.
struct Scene {
    s: Server,
    spot: Spot,
    at: Vec2,
}
fn scene(sort: Sort, level: u8, worn: &[&str], belt: &[&str]) -> Scene {
    let mut s = fixed::world();
    let (spot, at) = find(&s, sort);
    let me = place_beside(&s, sort, at).unwrap();
    let skill = fixed::numbers().work(sort).skill;
    let (actors, play) = s.stage();
    actors[0].at = me;
    actors[0].dir = (at - me).normalize();
    let f = &mut play.fighters[0];
    f.gear = Default::default();
    for item in worn {
        f.gear.equip(id(item));
    }
    for item in belt {
        let place = items::belt_place(id(item)).unwrap();
        f.gear.belt[place] = Some(id(item));
    }
    f.skills.set(skill, fixed::numbers().levels.start(level));
    // Nothing lies here that would come first.
    play.items.clear();
    let mut out = Scene { s, spot, at };
    out.step(LET_GO, 2);
    out
}
impl Scene {
    fn step(&mut self, pad: Pad, ticks: usize) -> Vec<Event> {
        let pad = aimed(&self.s, self.at, pad);
        let mut out = vec![];
        for _ in 0..ticks {
            self.s.play_step([pad]);
            out.extend(play(&self.s).fighters[0].events.iter().copied());
        }
        out
    }
    /// Press the key and hold it for some seconds, or until the spot is empty.
    fn work(&mut self, seconds: f32) -> (Vec<Event>, f32) {
        let mut out = self.step(PRESS, 1);
        let mut n = 1;
        while self.ripe() && n < (seconds * 60.) as usize {
            out.extend(self.step(HOLD, 1));
            n += 1;
        }
        (out, n as f32 / 60.)
    }
    fn ripe(&self) -> bool {
        play(&self.s).ripe(self.spot, &self.s.snapshot().actors)
    }
    fn me(&self) -> &bellward_effects::sim::Fighter {
        &play(&self.s).fighters[0]
    }
    fn has(&self, item: &str) -> usize {
        let item = id(item);
        self.me()
            .gear
            .pack
            .iter()
            .filter(|t| t.item == item)
            .count()
    }
}
fn learned(events: &[Event]) -> u32 {
    let gains = events.iter().filter_map(|e| match e {
        Event::Found { gain, .. } => Some(u32::from(*gain)),
        _ => None,
    });
    gains.sum()
}
fn level_for(sort: Sort) -> u8 {
    fixed::numbers().work(sort).level
}
const TOOLS: [&str; 3] = ["Bronze axe", "Bronze pickaxe", "Bronze sickle"];

#[test]
fn every_spot_is_where_it_belongs() {
    let s = fixed::world();
    let actors = &s.snapshot().actors;
    let mut spots: Vec<_> = play(&s)
        .plants
        .iter()
        .map(|p| (p.sort, p.at, p.lift))
        .collect();
    for (id, a) in actors.iter().enumerate() {
        match play(&s).land.sort(id, a.kind) {
            Some(Sort::Tree | Sort::Boulder) | None => {}
            Some(sort) => spots.push((sort, a.at, a.lift)),
        }
    }
    let count = |sort| spots.iter().filter(|s| s.0 == sort).count();
    let on_river_road = |sort: Sort| {
        let prefix = format!("spots {} ", sort.slug());
        include_str!("../assets/world.txt")
            .lines()
            .filter_map(|line| line.strip_prefix(&prefix))
            .flat_map(str::split_whitespace)
            .map(|place| {
                let (x, z) = place.split_once(',').unwrap();
                let at = vec2(x.parse().unwrap(), z.parse().unwrap());
                assert!(spots.contains(&(sort, at, 0.)), "{sort:?} moved from {at}");
                at
            })
            .count()
    };
    for sort in [
        Sort::Hemp,
        Sort::Flax,
        Sort::Heartleaf,
        Sort::Reeds,
        Sort::Bush,
    ] {
        assert_eq!(on_river_road(sort), 12, "{sort:?}");
    }
    for sort in [Sort::Quickroot, Sort::Moss, Sort::Berries, Sort::Mussels] {
        assert_eq!(on_river_road(sort), 5, "{sort:?}");
    }
    assert_eq!(count(Sort::Mussels), 5);
    assert_eq!(on_river_road(Sort::Ancient), 6);
    assert_eq!(count(Sort::Basalt), 13);
    assert_eq!(count(Sort::Greenstone), 9);
    for sort in [Sort::Sandstone, Sort::Slate, Sort::Quartz] {
        assert!(count(sort) >= 7, "{sort:?}");
    }
    for p in &play(&s).plants {
        // A tree to the south would hide it from the player.
        let hides = |a: &&Actor| {
            let d = a.at - p.at;
            a.kind == Body::Post && a.lift == p.lift && d.x.abs() < 2.4 && (0. ..5.9).contains(&d.y)
        };
        let tree = actors.iter().find(hides).map(|a| a.at);
        assert_eq!(tree, None, "{:?} at {}", p.sort, p.at);
    }
    let mut places = std::collections::HashSet::new();
    for &(sort, at, lift) in &spots {
        if matches!(sort, Sort::Basalt | Sort::Greenstone) {
            let ring =
                bellward_effects::sim::stakes::ring(at, lift).expect("outside the wasteland");
            assert_eq!(
                sort == Sort::Greenstone,
                ring < 2,
                "{sort:?} at {at} in ring {ring}"
            );
        }
        assert!(
            places.insert(((at * 20.).round().as_ivec2(), lift as i32)),
            "duplicate: {at} {lift}"
        );
        assert!(
            place_beside_at(&s, sort, at, lift).is_some(),
            "nobody gets to {sort:?} at {at}"
        );
        // On a slope the ones of a group lie at several heights.
        let others = spots
            .iter()
            .filter(|o| o.1 != at && (o.2 - lift).abs() < 1.5);
        let near = others
            .clone()
            .map(|o| o.1.distance(at))
            .fold(f32::MAX, f32::min);
        assert!(
            near > if sort.rock() { 2.4 } else { 1.5 },
            "{sort:?} at {at}: {near}"
        );
        if sort.rock() {
            // Two more of its kind belong to the group.
            let group = others
                .filter(|o| o.0 == sort && o.1.distance(at) < 9.)
                .count();
            assert!((2..=8).contains(&group), "{sort:?} at {at}: {group}");
        }
    }
}

#[test]
#[cfg(feature = "minds")]
fn cave_harvest_and_spilled_goods_remain_below_through_a_save() {
    use bellward_effects::{
        link::moment::Moment,
        sim::{Part, start::START},
    };
    let n = fixed::numbers();
    let ash = Part {
        name: "Ash".into(),
        at: START,
        dir: Vec2::X,
        human: 0,
        kit: vec![],
        runes: 0,
        skills: Default::default(),
    };
    let mut s = Server::river(std::slice::from_ref(&ash));
    let sort = Sort::Mushrooms;
    let (index, plant) = play(&s)
        .plants
        .iter()
        .copied()
        .enumerate()
        .find(|(_, p)| p.lift == cave::FLOOR && p.sort == sort)
        .unwrap();
    let at = plant.at;
    let by = place_beside_at(&s, sort, at, plant.lift).unwrap();
    let (actors, state) = s.stage();
    actors[0].at = by;
    actors[0].dir = (at - by).normalize();
    state.fighters[0]
        .skills
        .set(Skill::Foraging, n.levels.start(50));
    for _ in 0..items::PACK_SLOTS {
        state.fighters[0]
            .gear
            .stow(items::Thing::new(id("Stone")))
            .unwrap();
    }
    let mut t = Scene {
        s,
        spot: Spot::Plant(index),
        at,
    };
    t.step(
        Pad {
            work: Some(at),
            ..HOLD
        },
        12,
    );
    assert!(t.me().toil.is_none());
    assert_eq!(play(&t.s).plants[index].done, 0.);
    t.s.stage().0[0].lift = cave::FLOOR;
    t.step(LET_GO, 2);
    let (events, _) = t.work(10.);
    assert!(
        events.contains(&Event::Refused(Refusal::PackFull)),
        "{events:?}"
    );
    assert!(!t.ripe());
    let p = t.s.snapshot().actors[0];
    let (actors, state) = t.s.stage();
    let rock = actors
        .iter_mut()
        .find(|a| a.kind == Body::Rock && a.lift == cave::FLOOR)
        .unwrap();
    rock.hp = 42.;
    let there = rock.at;
    state.plants[index].gone = Some(n.work(sort).back - 1);
    let save = Moment::of(t.s.snapshot(), &Default::default(), &Default::default());
    let saved: Moment = serde_json::from_slice(&serde_json::to_vec(&save).unwrap()).unwrap();
    let (server, _, _, _) = saved.wake(vec![ash], 1);
    t.s = server;
    let restored = t.s.snapshot().actors[0];
    assert_eq!((restored.at, restored.lift), (p.at, cave::FLOOR));
    assert!(
        t.s.snapshot()
            .actors
            .iter()
            .any(|a| a.at == there && a.lift == cave::FLOOR && a.hp == 42.)
    );
    let item = items::index(sort.gives().unwrap()).unwrap();
    let lying: Vec<_> = play(&t.s)
        .items
        .iter()
        .filter(|l| l.item == item && l.at.distance(at) < 3.)
        .collect();
    assert_eq!(lying.len(), n.work(sort).pieces);
    assert!(lying.iter().all(|l| l.lift == cave::FLOOR));
    t.step(LET_GO, 130);
    assert!(!t.ripe());
    t.s.stage().0[0].lift = 0.;
    t.step(LET_GO, 120);
    assert!(t.ripe());
    assert_eq!(play(&t.s).plants[index].lift, cave::FLOOR);
}

#[test]
fn a_tool_in_the_hand_or_on_the_belt_does_the_work() {
    for sort in Sort::ALL {
        let level = level_for(sort);
        let n = fixed::numbers();
        let work = n.work(sort);
        for held in [true, false] {
            let tool = work.tool.map(|place| TOOLS[place]);
            let (worn, belt): (Vec<_>, Vec<_>) = match (tool, held) {
                (Some(tool), true) => (vec![tool], vec![]),
                (Some(tool), false) => (vec!["Bronze short sword"], vec![tool]),
                (None, true) => (vec![], vec![]),
                (None, false) => (vec!["Bronze short sword"], vec![]),
            };
            let mut t = scene(sort, level, &worn, &belt);
            let before = t.me().gear.worn;
            t.step(PRESS, 1);
            t.step(HOLD, 5);
            let toil = t
                .me()
                .toil
                .unwrap_or_else(|| panic!("{sort:?} held {held}"));
            assert_eq!((toil.spot, toil.sort), (t.spot, sort));
            if !held && let Some(tool) = tool {
                assert_eq!(t.me().held(items::MAIN).unwrap().name, tool);
            }
            let (events, _) = t.work(30.);
            assert!(!t.ripe(), "{sort:?} held {held}");
            assert!(learned(&events) > 0, "{sort:?}: {events:?}");
            if let Some(item) = sort.gives() {
                let item = items::ITEMS[usize::from(items::index(item).unwrap())].name;
                assert_eq!(t.has(item), work.pieces, "{sort:?}");
            }
            // The weapon is back in the hand.
            t.step(LET_GO, 60);
            assert_eq!(t.me().gear.worn, before);
            assert_eq!(t.me().tool, None);
            assert!(t.me().toil.is_none());
        }
    }
}

#[test]
fn it_takes_the_seconds_of_the_file_and_metal_makes_it_faster() {
    let n = fixed::numbers();
    for (sort, metals) in [
        (Sort::Boulder, ["Bronze pickaxe", "Adamant pickaxe"]),
        (Sort::Hemp, ["Bronze sickle", "Adamant sickle"]),
    ] {
        for (tool, tier) in metals.into_iter().zip([1, 5]) {
            let mut t = scene(sort, 1, &[], &[tool]);
            let (_, took) = t.work(30.);
            let want = n.work(sort).seconds / n.speed(tier);
            assert!((took - want).abs() < 0.45, "{tool}: {took} for {want}");
        }
    }
}

#[test]
fn a_missing_tool_or_level_is_told_once_and_nothing_happens() {
    for sort in Sort::ALL {
        let work = fixed::numbers().work(sort);
        if work.tool.is_some() {
            let mut t = scene(sort, level_for(sort), &["Bronze short sword"], &[]);
            // In the pack it does not count.
            let (actors, play) = t.s.stage();
            let _ = actors;
            let tool = TOOLS[work.tool.unwrap()];
            play.fighters[0]
                .gear
                .stow(items::Thing::new(id(tool)))
                .unwrap();
            let (events, _) = t.work(2.);
            assert_eq!(events, [Event::Refused(Refusal::Tool(sort))], "{sort:?}");
            assert!(t.ripe());
        }
        if work.level > 1 {
            let mut t = scene(sort, work.level - 1, &[], &TOOLS);
            let (events, _) = t.work(2.);
            assert_eq!(events, [Event::Refused(Refusal::Level(sort))], "{sort:?}");
            assert!(t.ripe() && t.me().toil.is_none());
        }
    }
}

#[test]
fn striking_a_rock_above_the_level_does_nothing() {
    let mut t = scene(
        Sort::Slate,
        level_for(Sort::Slate) - 1,
        &["Bronze pickaxe"],
        &[],
    );
    let pad = Pad {
        action: Some(Action::Pick),
        ..LET_GO
    };
    let events = t.step(pad, 200);
    assert_eq!(events, [Event::Refused(Refusal::Level(Sort::Slate))]);
    let Spot::Rooted(rock) = t.spot else { panic!() };
    assert_eq!(t.s.snapshot().actors[rock].hp, 100.);
}

/// A step ends the work in the middle of a stroke, and the tool goes back to the belt.
#[test]
fn the_next_press_works_at_any_moment() {
    let mut t = scene(Sort::Tree, 1, &["Bronze short sword"], &TOOLS);
    let Spot::Rooted(tree) = t.spot else { panic!() };
    let aside = Pad {
        movement: vec2(0.01, 0.),
        ..LET_GO
    };
    for stroke in [4, 14, 24] {
        for pause in 0..24 {
            t.step(PRESS, 1);
            t.step(HOLD, stroke);
            t.step(aside, 1);
            t.step(LET_GO, pause);
            t.s.stage().0[tree].hp = 100.;
            t.step(PRESS, 1);
            t.step(HOLD, 60);
            let left = t.s.snapshot().actors[tree].hp;
            assert!(left < 100., "{pause} ticks after a step at {stroke}");
            t.step(LET_GO, 60);
            t.s.stage().0[tree].hp = 100.;
        }
    }
}
#[test]
fn letting_go_moving_and_a_blow_stop_the_work_and_lose_nothing() {
    for sort in [Sort::Tree, Sort::Boulder, Sort::Hemp] {
        for how in 0..3 {
            let mut t = scene(sort, 1, &["Bronze short sword"], &TOOLS);
            t.step(PRESS, 1);
            t.step(HOLD, 70);
            assert!(t.me().toil.is_some());
            let left = |t: &Scene| match t.spot {
                Spot::Rooted(i) => 100. - t.s.snapshot().actors[i].hp,
                Spot::Plant(i) => play(&t.s).plants[i].done,
            };
            let done = left(&t);
            assert!(done > 0.);
            match how {
                0 => drop(t.step(LET_GO, 40)),
                1 => drop(t.step(
                    Pad {
                        movement: vec2(0.01, 0.),
                        ..HOLD
                    },
                    40,
                )),
                _ => {
                    t.s.stage().0[0].hp -= 5.;
                    // The key stays down, but it has to be pressed again.
                    t.step(HOLD, 40);
                }
            }
            assert!(t.me().toil.is_none(), "{sort:?} {how}");
            assert!(t.me().tool.is_none(), "{sort:?} {how}");
            assert!(left(&t) >= done && t.ripe());
            t.step(HOLD, 60);
            let (_, took) = t.work(10.);
            assert!(!t.ripe(), "{sort:?} {how}");
            assert!(
                took < fixed::numbers().work(sort).seconds,
                "{sort:?} {how}: {took}"
            );
        }
    }
}

/// Somebody stands between a worker and the spot at every tick. Gives the least health of the other,
/// and how well they stood in the way.
fn crowd(t: &mut Scene, pad: Pad, ticks: usize) -> (f32, f32) {
    let (mut least, mut ahead) = (f32::MAX, 1_f32);
    for _ in 0..ticks {
        let me = t.s.snapshot().actors[0].at;
        let way = (t.at - me).normalize();
        t.s.stage().0[1].at = me + way * 0.7;
        t.step(pad, 1);
        let [me, other] = [0, 1].map(|i| t.s.snapshot().actors[i]);
        least = least.min(other.hp);
        ahead = ahead.min((other.at - me.at).normalize_or_zero().dot(way));
    }
    (least, ahead)
}
/// A worker at a side of the spot from which the ground does not push the other away.
fn beset(sort: Sort) -> Scene {
    let mut t = scene(sort, 1, &[], &TOOLS);
    let far = t.at.distance(t.s.snapshot().actors[0].at);
    let free = (0..24).any(|i| {
        let at = t.at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 24.) * far;
        t.s.stage().0[0].at = at;
        let (_, ahead) = crowd(&mut t, LET_GO, 3);
        ahead > 0.95 && t.s.snapshot().actors[0].at.distance(at) < 0.05 && t.ripe()
    });
    assert!(free, "{sort:?}: no side to work from");
    t
}
/// First the work, then a wanted blow.
fn in_the_way(sort: Sort, tool: Action, item: &str) {
    let mut t = beset(sort);
    let whole = t.s.snapshot().actors[1].hp;
    crowd(&mut t, PRESS, 1);
    assert!(t.me().toil.is_some(), "{sort:?}");
    let seconds = fixed::numbers().work(sort).seconds + 1.;
    let (left, ahead) = crowd(&mut t, HOLD, (seconds * 60.) as usize);
    assert_eq!(left, whole, "{sort:?}");
    assert!(ahead > 0.95, "{sort:?}: {ahead}");
    assert!(!t.ripe(), "{sort:?}: they stood in the way of the work");
    t.s.equip(0, item);
    let blow = Pad {
        action: Some(tool),
        ..LET_GO
    };
    assert!(crowd(&mut t, blow, 90).0 < whole, "{sort:?}");
}
/// Two work at one spot, and one empties it while the tool of the other is on its way.
#[test]
fn a_stroke_hurts_nobody_when_somebody_else_empties_the_spot() {
    let mut hurt = vec![];
    for (sort, tool) in [(Sort::Tree, Action::Axe), (Sort::Boulder, Action::Pick)] {
        for age in [2, 10, 16, 17, 18] {
            let mut t = beset(sort);
            let whole = t.s.snapshot().actors[1].hp;
            crowd(&mut t, PRESS, 1);
            let there =
                |t: &Scene| (t.me().gesture.action, t.me().gesture.age) == (Some(tool), age);
            for _ in 0..120 {
                if !there(&t) {
                    crowd(&mut t, HOLD, 1);
                }
            }
            assert!(there(&t) && t.me().toil.is_some(), "{sort:?} {age}");
            let Spot::Rooted(i) = t.spot else {
                unreachable!()
            };
            t.s.stage().0[i].hp = 0.;
            let (left, ahead) = crowd(&mut t, HOLD, 40);
            assert!(ahead > 0.95, "{sort:?} {age}: {ahead}");
            assert!(t.me().toil.is_none(), "{sort:?} {age}");
            if left < whole {
                hurt.push((sort, age, whole - left));
            }
        }
    }
    assert!(hurt.is_empty(), "{hurt:?}");
}
#[test]
fn felling_hurts_nobody_and_a_wanted_blow_does() {
    in_the_way(Sort::Tree, Action::Axe, "I01");
}
#[test]
fn mining_hurts_nobody_and_a_wanted_blow_does() {
    in_the_way(Sort::Boulder, Action::Pick, "I02");
}

#[test]
fn what_lies_on_the_ground_comes_first() {
    let mut t = scene(Sort::Tree, 1, &[], &TOOLS);
    let (actors, play) = t.s.stage();
    let at = actors[0].at;
    play.items.push(items::Loose {
        thing: items::Thing::new(id("Copper ore")),
        at,
        lift: 0.,
    });
    t.step(PRESS, 1);
    t.step(HOLD, 90);
    assert_eq!(t.has("Copper ore"), 1);
    assert!(t.me().toil.is_none() && t.ripe());
    let (_, _) = t.work(10.);
    assert!(!t.ripe());
}

#[test]
fn a_tool_from_the_ground_hangs_on_the_belt_first() {
    let mut t = scene(Sort::Tree, 1, &["Bronze short sword"], &[]);
    let put = |t: &mut Scene, item: &str| {
        let (actors, play) = t.s.stage();
        play.items.push(items::Loose {
            thing: items::Thing::new(id(item)),
            at: actors[0].at,
            lift: 0.,
        });
        t.step(PRESS, 1);
        t.step(LET_GO, 30);
    };
    put(&mut t, "Bronze axe");
    let axe = items::belt_place(id("Bronze axe")).unwrap();
    assert_eq!(t.me().gear.belt[axe], Some(id("Bronze axe")));
    assert_eq!(
        t.me().gear.item(items::MAIN).unwrap().name,
        "Bronze short sword"
    );
    // The place is taken, so the next one goes where it always went.
    put(&mut t, "Iron axe");
    assert_eq!(t.me().gear.belt[axe], Some(id("Bronze axe")));
    assert_eq!(t.me().gear.item(items::MAIN).unwrap().name, "Iron axe");
}

#[test]
fn a_full_pack_leaves_the_finds_on_the_ground() {
    for sort in [Sort::Tree, Sort::Hemp, Sort::Ancient, Sort::Boulder] {
        let mut t = scene(sort, level_for(sort), &[], &TOOLS);
        let (_, play_) = t.s.stage();
        for _ in 0..items::PACK_SLOTS {
            play_.fighters[0]
                .gear
                .stow(items::Thing::new(id("Stone")))
                .unwrap();
        }
        let (events, _) = t.work(30.);
        assert!(
            events.contains(&Event::Refused(Refusal::PackFull)),
            "{sort:?}"
        );
        t.step(LET_GO, 150);
        let found = events.iter().filter_map(|e| match e {
            Event::Found { count, .. } => Some(usize::from(*count)),
            _ => None,
        });
        let lying = play(&t.s).chunks().count() + play(&t.s).items.len();
        assert_eq!(lying, found.sum::<usize>(), "{sort:?}");
        assert_eq!(t.me().gear.pack.len(), items::PACK_SLOTS);
    }
}

/// Breaks many rocks of a sort by hand, and counts what each piece held.
fn pieces(sort: Sort, level: u8, count: usize) -> std::collections::BTreeMap<Option<u16>, usize> {
    let mut t = scene(sort, level, &["Adamant pickaxe"], &[]);
    let Spot::Rooted(rock) = t.spot else { panic!() };
    let whole: Actor = t.s.snapshot().actors[rock];
    assert_eq!(whole.kind, Body::Rock);
    let xp = fixed::numbers().levels.start(level);
    let mut out = std::collections::BTreeMap::new();
    let mut n = 0;
    while n < count {
        let (actors, play) = t.s.stage();
        actors[rock] = whole;
        // One stroke from a piece that comes off.
        actors[rock].hp = 0.5;
        play.fighters[0].gear.pack.clear();
        play.fighters[0].skills.set(Skill::Mining, xp);
        let events = t.step(
            Pad {
                action: Some(Action::Pick),
                ..LET_GO
            },
            1,
        );
        for e in events {
            if let Event::Found { item, .. } = e {
                *out.entry(item).or_default() += 1;
                n += 1;
            }
        }
    }
    out
}
#[test]
fn ten_thousand_pieces_hold_the_chances_of_the_file() {
    let n: &Balance = fixed::numbers();
    for sort in Sort::ALL.into_iter().filter(|s| s.rock()) {
        let level = level_for(sort).max(30);
        let bellward_effects::sim::balance::Yield::Luck { miss, finds } = &n.work(sort).yields
        else {
            panic!()
        };
        let got = pieces(sort, level, 10_000);
        let mut rest = 100.;
        for f in finds {
            let want = f.chance(level, n.levels.top);
            let have = got.get(&Some(f.item)).copied().unwrap_or(0) as f32 / 100.;
            assert!(
                (want - have).abs() < 1.6,
                "{sort:?} {}: {have} for {want}",
                f.item
            );
            rest -= want;
        }
        let have = got.get(miss).copied().unwrap_or(0) as f32 / 100.;
        assert!((rest - have).abs() < 1.6, "{sort:?}: {have} for {rest}");
        // Nothing that is not listed.
        assert!(
            got.keys()
                .all(|k| k == miss || finds.iter().any(|f| Some(f.item) == *k))
        );
    }
}
#[test]
fn an_ore_above_the_level_never_comes() {
    let n: &Balance = fixed::numbers();
    for sort in Sort::ALL.into_iter().filter(|s| s.rock()) {
        let level = level_for(sort);
        let bellward_effects::sim::balance::Yield::Luck { finds, .. } = &n.work(sort).yields else {
            panic!()
        };
        let got = pieces(sort, level, 1500);
        for f in finds.iter().filter(|f| f.level > level) {
            assert!(!got.contains_key(&Some(f.item)), "{sort:?}");
        }
    }
}

#[test]
fn luck_is_the_same_in_two_runs() {
    let run = || {
        let mut t = scene(Sort::Boulder, 1, &["Bronze pickaxe"], &[]);
        t.work(20.).0
    };
    assert_eq!(run(), run());
}

#[test]
fn spells_give_the_stones_of_a_boulder_and_nothing_else() {
    use bellward_effects::sim::Spell;
    for sort in Sort::ALL.into_iter().filter(|s| s.rock() || s.tree()) {
        let mut t = scene(sort, 50, &[], &[]);
        t.s.stage().1.fighters[0].endless = true;
        let Spot::Rooted(j) = t.spot else { panic!() };
        for round in 0..90 {
            let spell = if round % 2 == 0 {
                Spell::Orb
            } else {
                Spell::Nova
            };
            t.step(
                Pad {
                    action: Some(Action::Cast(spell)),
                    ..LET_GO
                },
                50,
            );
            t.step(LET_GO, 20);
            if !t.ripe() {
                break;
            }
        }
        t.step(LET_GO, 200);
        let near = |at: Vec2| at.distance(t.at) < 6.;
        let chunks = play(&t.s).chunks().filter(|c| near(*c)).count();
        let items = play(&t.s).items.iter().filter(|l| near(l.at)).count();
        assert_eq!(items, 0, "{sort:?}");
        assert!(t.me().gear.pack.is_empty());
        if sort == Sort::Ancient {
            assert_eq!(t.s.snapshot().actors[j].hp, 100.);
            continue;
        }
        assert!(!t.ripe(), "{sort:?}");
        match sort {
            // Others may have fallen beside it.
            Sort::Tree => assert!(chunks >= 3),
            Sort::Boulder => assert!(chunks >= 4),
            _ => assert_eq!(chunks, 0, "{sort:?}"),
        }
        let skill = fixed::numbers().work(sort).skill;
        let still = fixed::numbers().levels.start(50);
        assert_eq!(t.me().skills.experience(skill), still, "{sort:?}");
    }
}

#[test]
#[cfg(feature = "minds")]
fn a_save_keeps_the_harvest_and_each_picked_plant() {
    use bellward_effects::{
        link::moment::Moment,
        sim::{Part, start::START},
    };

    fixed::numbers();
    let ash = Part {
        name: "Ash".into(),
        at: START,
        dir: Vec2::X,
        human: 0,
        kit: vec![],
        runes: 0,
        skills: Default::default(),
    };
    let mut server = Server::river(std::slice::from_ref(&ash));
    let (_, state) = server.stage();
    let mut picked = vec![];
    for sort in Sort::ALL.into_iter().filter(|s| s.plant()) {
        let p = state.plants.iter_mut().find(|p| p.sort == sort).unwrap();
        p.gone = Some(1 + sort as u32);
        let item = items::index(sort.gives().unwrap()).unwrap();
        state.fighters[0]
            .gear
            .stow(items::Thing::new(item))
            .unwrap();
        picked.push((sort, p.at, p.gone, item));
    }
    let save = Moment::of(server.snapshot(), &Default::default(), &Default::default());
    let bytes = serde_json::to_vec(&save).unwrap();
    let loaded: Moment = serde_json::from_slice(&bytes).unwrap();
    let (server, _, _, _) = loaded.wake(vec![ash], 1);
    let state = play(&server);
    for (sort, at, gone, item) in picked {
        let p = state
            .plants
            .iter()
            .find(|p| p.sort == sort && p.at == at)
            .unwrap();
        assert_eq!(p.gone, gone, "{sort:?}");
        assert_eq!(state.fighters[0].gear.count(item), 1, "{sort:?}");
    }
}

#[test]
fn solid_plants_stay_solid_and_grow_back_after_picking() {
    for sort in [
        Sort::DatePalm,
        Sort::Cactus,
        Sort::CoconutPalm,
        Sort::Hive,
        Sort::Lichen,
    ] {
        let mut t = scene(sort, level_for(sort), &[], &TOOLS);
        let Spot::Plant(i) = t.spot else { panic!() };
        let world = &*bellward_effects::sim::WORLD;
        let lift = world.stand(t.at, 0.);
        assert!(!world.room(t.at, lift));
        let (_, seconds) = t.work(10.);
        assert!((seconds - 4.).abs() < 0.45);
        assert!(!t.ripe() && !world.room(t.at, lift));
        let (_, state) = t.s.stage();
        let back = state.balance.work(sort).back;
        state.plants[i].gone = Some(back - 2);
        t.step(LET_GO, 180);
        assert!(!t.ripe());
        t.s.stage().0[0].at = bellward_effects::sim::start::START;
        t.step(LET_GO, 61);
        assert!(t.ripe());
        let p = play(&t.s).plants[i];
        assert_eq!((p.done, p.gone), (0., None));
    }
}

#[test]
fn a_spot_is_back_after_its_minutes_when_nobody_is_near() {
    for sort in [Sort::Tree, Sort::Slate, Sort::Hemp] {
        let mut t = scene(sort, 50, &[], &TOOLS);
        t.work(20.);
        assert!(!t.ripe());
        let back = fixed::numbers().work(sort).back as usize;
        t.step(LET_GO, (back + 5) * 60);
        assert!(!t.ripe(), "{sort:?} came back before somebody's eyes");
        let away = t.at + vec2(0., 20.);
        t.s.stage().0[0].at = away;
        t.at = away;
        t.step(LET_GO, 200);
        assert!(t.ripe(), "{sort:?}");
    }
}

#[test]
fn numbers_can_change_while_somebody_works() {
    let mut t = scene(Sort::Boulder, 1, &["Bronze pickaxe"], &[]);
    let text = include_str!("data/balance.txt");
    let quick = text.replace("Boulder    | 1  | 3.4259259", "Boulder    | 1  | 0.6");
    assert_ne!(text, quick);
    t.step(PRESS, 1);
    t.step(HOLD, 10);
    t.s.rebalance(Numbers::from(Balance::read(&quick).unwrap()));
    let (_, took) = t.work(5.);
    assert!(took < 1.5, "{took}");
}
