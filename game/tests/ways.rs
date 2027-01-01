//! Bots walk over the whole world with the real physics, through doors and over stairs and bridges,
//! and know no more of it than a player.
mod fixed;
use bellward_effects::{
    bots::{
        Bots, Brain, Dice, Event, Fault, Once, Orders, Target, Temper, View, Walk, hears, meets,
    },
    build::{CELL, STOREY, TOWN, plan::covers},
    sim::{
        Event as Told, Server, Spell, WORLD, bell, foot,
        items::{ITEMS, Pick, Thing},
        land::depth_at,
        start::START,
        teleport::{CIRCLES, rings},
    },
    terrain::{Span, TERRAIN, cave},
};
use glam::{Vec2, vec2};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

/// A brain made of one function.
struct Act<F>(F);
impl<F: FnMut(&View, &mut Orders) + Send + Sync> Brain for Act<F> {
    fn think(&mut self, view: &View, orders: &mut Orders, _: &mut Dice) -> Result<(), Fault> {
        (self.0)(view, orders);
        Ok(())
    }
    fn haunts(&self) -> bool {
        true
    }
}
/// One walk, told as a script would tell it.
struct Trek {
    s: Server,
    bots: Bots,
    news: Arc<Mutex<News>>,
}
#[derive(Default)]
struct News {
    no_way: bool,
    /// The walk has come to its end.
    over: bool,
}
impl Trek {
    fn new(at: Vec2, lift: f32, tell: impl Fn(&mut Orders) + Send + Sync + 'static) -> Self {
        fixed::numbers();
        let mut s = Server::village();
        put(&mut s, 0, at, lift);
        let mut bots = Bots::default();
        let news = Arc::new(Mutex::new(News::default()));
        let (mine, mut told) = (news.clone(), false);
        let brain = Act(move |view: &View, orders: &mut Orders| {
            let mut news = mine.lock().unwrap();
            news.no_way |= view.events.iter().any(|e| matches!(e, Event::NoWay { .. }));
            if !told {
                tell(orders);
                told = true;
            } else {
                news.over |= orders.walk == Walk::Stay && orders.once.is_empty();
            }
        });
        bots.add(0, Temper::default(), 1, Box::new(brain));
        Self { s, bots, news }
    }
    fn tick(&mut self) {
        let pads = self.bots.pads(self.s.snapshot());
        self.s.play_step(pads);
    }
    /// Walks to the end. Gives the seconds and the metres, or None after so many seconds.
    fn run(&mut self, most: u32) -> Option<(f32, f32)> {
        let mut far = 0.;
        for t in 0..most * 60 {
            let was = self.me().0;
            self.tick();
            far += self.me().0.distance(was);
            if self.news.lock().unwrap().over {
                return Some((t as f32 / 60., far));
            }
        }
        None
    }
    fn me(&self) -> (Vec2, f32) {
        let a = &self.s.snapshot().actors[0];
        (a.at, a.lift)
    }
    fn no_way(&self) -> bool {
        self.news.lock().unwrap().no_way
    }
}
fn put(s: &mut Server, id: usize, at: Vec2, lift: f32) {
    let a = &mut s.stage().0[id];
    (a.at, a.lift) = (at, WORLD.stand(at, lift));
}
/// The same work for many things, on a few threads. The results keep their order.
fn each<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= count {
                        return;
                    }
                    let result = work(i);
                    done.lock().unwrap().push((i, result));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}
/// A place on a floor of a building, as far in as there is one.
fn upstairs(label: &str, storey: usize) -> (Vec2, f32) {
    let b = TOWN.iter().find(|b| b.label == label).unwrap();
    let lift = storey as f32 * STOREY;
    let spot = (0..4000)
        .map(|i| b.middle() + Vec2::from_angle(i as f32 * 2.4) * (0.15 * (i as f32).sqrt()))
        .find(|p| {
            b.inside(*p, storey)
                && (WORLD.stand(*p, lift) - lift).abs() < 0.1
                && WORLD.room(*p, lift)
        });
    (spot.unwrap(), lift)
}

/// From the start to each thing in the world, and then it is picked up.
#[test]
fn a_bot_fetches_every_thing_in_the_world() {
    let all = fixed::world()
        .snapshot()
        .play
        .as_ref()
        .unwrap()
        .items
        .clone();
    let mut walks = each(all.len(), |i| {
        let l = all[i].clone();
        let mut w = Trek::new(START, 0., move |o| o.go_up(l.at, l.lift, 1., true));
        let l = &all[i];
        let name = format!(
            "{} at {:.1} {:.1}",
            ITEMS[usize::from(l.item)].id,
            l.at,
            l.lift
        );
        let Some((time, far)) = w.run(120) else {
            return Err(format!("{name}: still on the way at {:?}", w.me()));
        };
        let (at, lift) = w.me();
        if w.no_way() || at.distance(l.at) > 1.3 || (lift - l.lift).abs() > 0.5 {
            return Err(format!(
                "{name}: ended at {:?}, no way: {}",
                w.me(),
                w.no_way()
            ));
        }
        let count = |w: &Trek| w.s.snapshot().play.as_ref().unwrap().items.len();
        let before = count(&w);
        let (at, mut told) = (l.at, false);
        let mut bots = Bots::default();
        let brain = Act(move |view: &View, o: &mut Orders| {
            let seen = view.items.iter().find(|o| o.at == at);
            if let (false, Some(l)) = (told, seen) {
                o.once.push(Once::PickUp(l.id));
                told = true;
            }
        });
        bots.add(0, Temper::default(), 1, Box::new(brain));
        w.bots = bots;
        for _ in 0..600 {
            w.tick();
            let play = w.s.snapshot().play.as_ref().unwrap();
            if play.items.len() < before {
                let gone = !play.items.iter().any(|o| o.item == l.item && o.at == l.at);
                return if gone {
                    Ok((name, START.distance(l.at), far, time))
                } else {
                    Err(format!("{name}: took something else"))
                };
            }
        }
        Err(format!("{name}: not picked up from {:?}", w.me()))
    });
    walks.sort_by(|a, b| {
        let far = |w: &Result<(String, f32, f32, f32), String>| w.as_ref().map_or(0., |w| w.2);
        far(b).total_cmp(&far(a))
    });
    for (name, direct, far, time) in walks.iter().flatten() {
        println!("{name}: {far:.0} m in {time:.1} s, {direct:.0} m direct");
    }
    let wrong: Vec<_> = walks.iter().filter_map(|w| w.as_ref().err()).collect();
    assert!(
        wrong.is_empty(),
        "{} of {}: {wrong:#?}",
        wrong.len(),
        all.len()
    );
}

#[test]
fn a_bot_walks_to_every_person_of_the_world() {
    // Include every wild starting place. Combat on the way is a separate test.
    let world = fixed::world();
    let people = world.snapshot().play.as_ref().unwrap().fighters.len();
    let wrong = each(people - 1, |i| {
        let p = world.snapshot().actors[i + 1];
        // Pupils are on the island in the sky.
        let learns = TERRAIN.sky(p.at);
        let from = if learns { bell::WAKE } else { START };
        let mut w = Trek::new(from, 0., move |o| o.go_up(p.at, p.lift, 1., true));
        w.s.stage().1.fighters[0].pupil = learns.then(|| bell::Pupil::new(true));
        // Long journeys cross sand and water. Allow the same pace as a walk to the cursor.
        let limit = 120.max((from.distance(p.at) / 1.5).ceil() as u32);
        let there = w.run(limit).is_some()
            && !w.no_way()
            && w.me().0.distance(p.at) < 1.4
            && (w.me().1 - p.lift).abs() < 0.6;
        (!there).then(|| format!("{} is not reached from {:?}", p.at, w.me()))
    });
    let wrong: Vec<_> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
/// Nothing that was put beside a road stands in it, and none leads into a wall or deep water.
#[test]
fn a_bot_walks_along_every_road_without_a_detour() {
    let roads = &TERRAIN.trails;
    let wrong = each(roads.len(), |i| {
        let line = &roads[i].1;
        let mut t = Trek::new(line[0], 0., |_| ());
        let mut wrong = vec![];
        let mut stage = 0.;
        // Some begin inside a house.
        let house = |p: Vec2| {
            let near = (0..8).map(|i| p + Vec2::from_angle(i as f32 * 0.785) * 1.5);
            let mut near = near.chain([p]);
            near.any(|p| TOWN.iter().any(|b| b.is_building() && b.inside(p, 0)))
        };
        for w in line.windows(2) {
            if house(t.me().0) || house(w[1]) {
                t = Trek::new(w[1], 0., |_| ());
                stage = 0.;
                continue;
            }
            stage += w[0].distance(w[1]);
            let end = w[1] == *line.last().unwrap();
            if stage < 15. && !end {
                continue;
            }
            let (to, from) = (w[1], t.me().0);
            let me = t.me();
            t = Trek::new(me.0, me.1, move |o| o.go(to, 1., false));
            match t.run(20 + stage as u32) {
                Some((_, far)) if !t.no_way() && far < stage * 1.25 + 3. => {}
                got => {
                    wrong.push(format!(
                        "road {i}: {from} to {to}, {stage:.0} m: {got:?}, at {}",
                        t.me().0
                    ));
                    t = Trek::new(to, 0., |_| ());
                }
            }
            stage = 0.;
        }
        wrong
    });
    let wrong: Vec<_> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_bot_walks_into_the_middle_of_every_circle() {
    let wrong = each(rings().len(), |i| {
        let c = &CIRCLES[i];
        let mut w = Trek::new(START, 0., move |o| o.go(c.at, 0.3, true));
        let time = w.run(150);
        let knows = w.s.snapshot().play.as_ref().unwrap().fighters[0].knows(i);
        let there = time.is_some() && !w.no_way() && knows && w.me().0.distance(c.at) < 0.5;
        println!("{} after {time:?}", c.name);
        (!there).then(|| format!("{}: {time:?}, ended at {:?}", c.name, w.me()))
    });
    let wrong: Vec<_> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
/// Somebody takes it along while it walks. It goes on to its goal from there, by a new way.
#[test]
fn a_walker_that_is_taken_along_finds_its_way_anew() {
    let wrong = each(rings().len(), |i| {
        let c = &CIRCLES[i];
        // To the start place of all, from another circle and from within a house.
        let (from, lift) = if i % 2 == 0 {
            upstairs("inn", 1)
        } else {
            (CIRCLES[i - 1].at, 0.05)
        };
        let mut w = Trek::new(from, lift, move |o| o.go_up(START, 0., 0.5, true));
        let near = (0..200)
            .map(|k| from + Vec2::from_angle(k as f32 * 2.4) * (0.1 * (k as f32).sqrt()))
            .find(|p| {
                p.distance(from) > 0.8 && WORLD.clear(from, *p, lift) && WORLD.room(*p, lift)
            });
        put(&mut w.s, 1, near.unwrap(), lift);
        let fighters = &mut w.s.stage().1.fighters;
        (fighters[0].party, fighters[1].party) = (1, 1);
        fighters[1].circles = u32::MAX;
        fighters[1].endless = true;
        fighters[1].gear.pack = vec![Thing::new(c.tablet)];
        // It sets out a moment before the other one has cast.
        let mut taken = false;
        for t in 0..150 * 60 {
            let mut pads = if t < 150 {
                vec![]
            } else {
                w.bots.pads(w.s.snapshot())
            };
            pads.resize(2, Default::default());
            if t == 0 {
                pads[1].pick = Some(Pick::Travel {
                    tablet: c.tablet,
                    party: true,
                });
            }
            w.s.play_step(pads);
            let play = w.s.snapshot().play.as_ref().unwrap();
            taken |= play.fighters[0]
                .events
                .contains(&Told::Teleported { to: i, by: Some(1) });
            if w.news.lock().unwrap().over {
                break;
            }
        }
        let there = taken && !w.no_way() && w.me().0.distance(START) < 0.9;
        (!there).then(|| format!("{}: taken {taken}, ended at {:?}", c.name, w.me()))
    });
    let wrong: Vec<_> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
#[test]
fn stairs_lead_from_one_upper_floor_to_another() {
    let pairs = [
        ("inn", 1, "townhouse", 1),
        ("townhouse", 1, "tower", 2),
        ("tower", 2, "castle", 1),
        ("castle", 1, "inn", 1),
    ];
    let wrong = each(pairs.len(), |i| {
        let (from, low, to, high) = pairs[i];
        let ((a, lift), (b, up)) = (upstairs(from, low), upstairs(to, high));
        let mut w = Trek::new(a, lift, move |o| o.go_up(b, up, 0.5, i % 2 == 0));
        let time = w.run(90);
        let (at, lift) = w.me();
        let there = time.is_some() && at.distance(b) < 0.9 && (lift - up).abs() < 0.3;
        (!there).then(|| format!("{from} to {to}: {time:?}, ended at {at} {lift}, not {b} {up}"))
    });
    let wrong: Vec<_> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
/// Walks from a place outside into each room of a building, and out again.
fn in_and_out(label: &str, outside: Vec2, rooms: &[(&str, f32, f32, usize)]) {
    let wrong = each(rooms.len() * 2, |i| {
        let (name, x, z, storey) = rooms[i / 2];
        let (room, up) = inside(label, vec2(x, z), storey);
        let ((a, lift), (b, high)) = if i % 2 == 0 {
            ((outside, 0.), (room, up))
        } else {
            ((room, up), (outside, 0.))
        };
        let mut w = Trek::new(a, lift, move |o| o.go_up(b, high, 0.5, true));
        let time = w.run(90);
        let (at, y) = w.me();
        let there = time.is_some() && at.distance(b) < 0.9 && (y - high).abs() < 0.4;
        println!("{name} {}: {time:?}", if i % 2 == 0 { "in" } else { "out" });
        (!there).then(|| format!("{name} {i}: {time:?}, ended at {at} {y}, not {b} {high}"))
    });
    let wrong: Vec<_> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
#[test]
fn every_room_of_the_mansion_has_a_way_in_and_out() {
    let rooms = [
        ("hall", 9.5, 8.5, 0),
        ("vestibule", 6., 14.5, 0),
        ("crypt", 7., 2.8, 0),
        ("library", 12.4, 2.8, 0),
        ("dining room", 1.7, 9.2, 0),
        ("stair tower", 3., 6., 0),
        ("winter garden", 16.5, 11.6, 0),
        ("gallery", 9.5, 2.5, 1),
        ("bedroom", 2., 9.6, 1),
        ("study", 6.4, 14.8, 1),
        ("tower room", 1.6, 6.6, 2),
    ];
    in_and_out("mansion", vec2(-502., -221.), &rooms);
}
#[test]
fn every_part_of_the_castle_has_a_way_in_and_out() {
    // The street before the gate, and the trail behind the postern.
    for outside in [vec2(66., 0.4), vec2(119., -23.4)] {
        let upper = [
            ("kitchen", 9.8, 7.5, 0),
            ("cellar", 7.5, 2.5, 0),
            ("passage", 2., 7., 0),
            ("terrace", 6., 8., 1),
            ("great hall", 6.5, 5.3, 1),
            ("back terrace", 7., 1., 1),
            ("tower room", 2.2, 3.5, 2),
            ("tower corner", 2.2, 2.6, 3),
            ("bedchamber", 3.4, 2., 4),
            ("horn room", 1.6, 3.4, 5),
            ("tower top", 3.4, 2.5, 6),
            ("turret", 2.5, 1.2, 6),
        ];
        in_and_out("castle", outside, &upper);
        let gate = [
            ("arms of the watch", 5.6, 18., 0),
            ("gate tower", 5.5, 18.4, 1),
            ("crossbow", 4.6, 16.8, 2),
            ("winch room", 8.5, 16.8, 1),
            ("gate roof", 8.5, 17.5, 2),
        ];
        in_and_out("castle-gate", outside, &gate);
        in_and_out("castle-north", outside, &[("north wall", 0.5, 13., 1)]);
        let south = [
            ("bastion", 13.2, 16.4, 0),
            ("bastion above", 13.5, 17., 1),
            ("south wall", 14.5, 8., 1),
            ("small turret", 14.4, 1.4, 1),
        ];
        in_and_out("castle-south", outside, &south);
        in_and_out(
            "castle-yard",
            outside,
            &[("stable", 12., 3.6, 0), ("smithy", 11.75, 13.7, 0)],
        );
    }
}
/// All the way round on the castle's walls, in both directions, without coming down.
#[test]
fn the_walls_of_the_castle_are_a_closed_round() {
    let stops = [
        (6., 8.),
        (0.5, 12.),
        (3., 16.5),
        (8.5, 17.),
        (11., 16.5),
        (13.4, 16.5),
        (14.5, 8.),
        (14., 1.),
        (11.5, 0.5),
        (6., 1.),
        (3.2, 3.),
    ];
    let castle = TOWN.iter().find(|p| p.label == "castle").unwrap();
    let place = |i: usize| {
        let (x, z) = stops[i % stops.len()];
        castle.site.to_world(vec2(x, z) * CELL)
    };
    let wrong = each(stops.len() * 2, |i| {
        let (k, back) = (i / 2, i % 2);
        let (a, b) = (place(k + back), place(k + 1 - back));
        let mut w = Trek::new(a, STOREY, move |o| o.go_up(b, STOREY, 0.5, true));
        let mut low = STOREY;
        for _ in 0..30 * 60 {
            w.tick();
            low = low.min(w.me().1);
            if w.news.lock().unwrap().over {
                break;
            }
        }
        let (at, lift) = w.me();
        let there = at.distance(b) < 0.9 && low > STOREY - 0.3;
        (!there).then(|| format!("leg {k}, back {back}: at {at} {lift}, lowest {low}, not {b}"))
    });
    let wrong: Vec<_> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
#[test]
fn rivers_are_crossed_by_a_bridge() {
    // West over one river, and south over the other.
    let goals = [vec2(-118., -7.5), vec2(29.5, 66.5), vec2(63., 80.)];
    let wrong = each(goals.len(), |i| {
        let to = goals[i];
        let mut w = Trek::new(START, 0., move |o| o.go(to, 1., true));
        let (mut over, mut deepest) = (false, 0f32);
        for _ in 0..90 * 60 {
            w.tick();
            let (at, lift) = w.me();
            deepest = deepest.max(depth_at(at, lift));
            let deck = TERRAIN.deck(at).filter(|(d, _)| d.span != Span::Dock);
            over |= deck.is_some_and(|(_, height)| (height - lift).abs() < 0.3);
            if w.news.lock().unwrap().over {
                break;
            }
        }
        let there = w.me().0.distance(to) < 1.4 && !w.no_way();
        (!(there && over && deepest < 0.6))
            .then(|| format!("{to}: at {:?}, bridge {over}, {deepest} deep", w.me()))
    });
    let wrong: Vec<_> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
#[test]
fn whoever_is_in_deep_water_gets_out() {
    // The middle of the river, west of the stone bridge.
    let river = vec2(-20., 45.);
    let deep = (0..4000)
        .map(|i| river + Vec2::from_angle(i as f32 * 2.4) * (0.3 * (i as f32).sqrt()))
        .find(|p| depth_at(*p, 0.) > 1.2)
        .expect("no deep water there");
    let mut w = Trek::new(deep, 0., |o| o.go(START, 1., true));
    assert!(w.run(90).is_some() && !w.no_way());
    assert!(w.me().0.distance(START) < 1.4, "ended at {:?}", w.me());
}
#[test]
fn nobody_walks_up_a_cliff() {
    for to in [vec2(-120., -26.), vec2(-82., -32.)] {
        assert!(TERRAIN.cliff(to).is_some());
        let mut w = Trek::new(START, 0., move |o| o.go(to, 1., true));
        let time = w.run(10).expect("the walk does not end").0;
        assert!(w.no_way() && time < 1., "{to}: {time} s");
    }
}
/// It gives up, and then a cliff stands between it and its grave.
#[test]
fn a_ghost_goes_round_a_cliff_to_its_grave() {
    let cliff = |a: Vec2, b: Vec2| {
        let n = a.distance(b).ceil();
        (0..n as i32).any(|k| TERRAIN.cliff(a.lerp(b, k as f32 / n)).is_some())
    };
    let (at, lift) = foot::nearest(vec2(-97., -28.), |_| true).unwrap();
    let mut w = Trek::new(at, lift, |_| {});
    let brain = Act(|view: &View, o: &mut Orders| {
        if view.me.ghost.is_some() && o.once.is_empty() {
            o.once.push(Once::GiveUp);
        }
    });
    w.bots = Bots::default();
    w.bots.add(0, Temper::default(), 1, Box::new(brain));
    let (actors, play) = w.s.stage();
    actors[0].hp = 0.;
    // Only somebody who is led becomes a ghost.
    play.fighters[0].led = true;
    let ghost = |w: &Trek| {
        let play = w.s.snapshot().play.as_ref().unwrap();
        play.fighters[0].ghost.as_ref().map(|g| (g.bound, g.me.at))
    };
    let free = (0..600).any(|_| {
        w.tick();
        ghost(&w).is_some_and(|g| !g.0)
    });
    assert!(free, "still tied to the body");
    assert!(ghost(&w).unwrap().1.distance(START) < 1.);
    let play = w.s.snapshot().play.as_ref().unwrap();
    let grave = play.grave_of(0).unwrap().at;
    let (from, _) = foot::nearest(vec2(-60., -37.), |p| cliff(p, grave)).unwrap();
    let ghosted = w.s.stage().1.fighters[0].ghost.as_mut().unwrap();
    ghosted.me.at = from;
    w.bots = Bots::default();
    let brain = Act(|_: &View, o: &mut Orders| (o.walk, o.run) = (Walk::Rise, true));
    w.bots.add(0, Temper::default(), 1, Box::new(brain));
    let risen = (0..120 * 60).find(|_| {
        w.tick();
        ghost(&w).is_none()
    });
    let risen = risen.unwrap_or_else(|| panic!("at {:?}, the grave is at {grave}", ghost(&w)));
    let me = &w.s.snapshot().actors[0];
    assert!(me.hp > 0. && me.at.distance(grave) < 2.5, "{}", me.at);
    println!("{:.0} m in {} s", from.distance(grave), risen / 60);
}
#[cfg(feature = "minds")]
#[test]
fn a_script_learns_that_there_is_no_way() {
    use bellward_effects::link::script::{Script, Shared};
    use bellward_mind::{Draft, Mind};
    let text = "print(go_to(place(-120, -26), { within = 30 }))
        print(go_to(place(41, -5)))
        print(me.height < 1)
        wait(99)";
    let mut mind = Mind::new(1);
    mind.change(Draft::new(text).unwrap(), "", 0.);
    let lead = Shared::new(mind, 0.);
    let mut w = Trek::new(START, 0., |_| {});
    w.bots = Bots::default();
    let brain = Box::new(Script::new(lead.clone()));
    w.bots.add(0, Temper::default(), 1, brain);
    for _ in 0..600 {
        w.tick();
    }
    let lead = lead.lock();
    let lines: Vec<_> = lead.mind.lines().map(|l| l.text.as_str()).collect();
    assert_eq!(lines, ["false no way there", "true", "true"]);
}
/// The river is 15 m wide there, and the footbridge near by leads across.
#[cfg(feature = "minds")]
#[test]
fn a_script_learns_that_a_place_lies_in_the_river() {
    use bellward_effects::link::script::{Script, Shared};
    use bellward_mind::{Draft, Mind};
    let text = "print(go_to({ x = 64, y = 64, height = 0 }, { near = 2, within = 25 }))
        print(go_to(place(76, 55), { within = 60 }))
        wait(99)";
    let mut mind = Mind::new(1);
    mind.change(Draft::new(text).unwrap(), "", 0.);
    let lead = Shared::new(mind, 0.);
    let mut w = Trek::new(glam::vec2(52.4, 66.), 0., |_| {});
    w.bots = Bots::default();
    let brain = Box::new(Script::new(lead.clone()));
    w.bots.add(0, Temper::default(), 1, brain);
    for _ in 0..1200 {
        w.tick();
    }
    let lead = lead.lock();
    let lines: Vec<_> = lead.mind.lines().map(|l| l.text.as_str()).collect();
    assert_eq!(lines, ["false no way there: deep water", "true"]);
}
/// Somebody stands in each of the two doors of a house, and then one of them leaves.
#[cfg(feature = "minds")]
#[test]
fn a_script_learns_who_stands_in_the_door() {
    use bellward_effects::link::script::{Script, Shared};
    use bellward_mind::{Draft, Mind};
    let text = "local out = place(-33, 90)
        print(go_to(out, { near = 1, within = 12 }))
        print(go_to(out, { near = 1, within = 15 }))
        wait(99)";
    let mut mind = Mind::new(1);
    mind.change(Draft::new(text).unwrap(), "", 0.);
    let lead = Shared::new(mind, 0.);
    let farm = TOWN.iter().find(|b| b.label == "farmhouse").unwrap();
    let door = |x, y| farm.site.to_world(vec2(x, y) * CELL);
    let mut w = Trek::new(vec2(-34.37, 87.12), 0., |_| {});
    for (id, name, at) in [(1, "Hob", door(0.5, 3.)), (2, "Corin", door(5.5, 4.))] {
        put(&mut w.s, id, at, 0.);
        w.s.stage().1.fighters[id].name = name.into();
    }
    w.bots = Bots::default();
    let brain = Box::new(Script::new(lead.clone()));
    w.bots.add(0, Temper::default(), 1, brain);
    for _ in 0..13 * 60 {
        w.tick();
    }
    put(&mut w.s, 2, START, 0.);
    for _ in 0..16 * 60 {
        w.tick();
    }
    let lead = lead.lock();
    let lines: Vec<_> = lead.mind.lines().map(|l| l.text.as_str()).collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    let who = ["false Hob is in the way", "false Corin is in the way"];
    assert!(who.contains(&lines[0]), "{lines:?}");
    assert_eq!(lines[1], "true", "{lines:?}");
}

/// The nearest place with room to one in the plan of a building, in its cells, on a storey.
fn inside(label: &str, cell: Vec2, storey: usize) -> (Vec2, f32) {
    let b = TOWN.iter().find(|b| b.label == label).unwrap();
    let (at, lift) = (b.site.to_world(cell * CELL), storey as f32 * STOREY);
    let solid = |p: Vec2| {
        covers(
            &b.site.plan.storeys[storey - 1].fills,
            b.site.to_plan(p) / CELL,
        )
    };
    let open = storey == 0 && !TOWN.iter().any(|b| b.inside(at, 0));
    let spot = (0..400)
        .map(|i| at + Vec2::from_angle(i as f32 * 2.4) * (0.05 * (i as f32).sqrt()))
        .find(|p| {
            // A flat roof belongs to the room or the solid wall below it. A lean-to has no room.
            (b.inside(*p, storey) || open || storey > 0 && (b.inside(*p, storey - 1) || solid(*p)))
                && (WORLD.stand(*p, lift) - lift).abs() < 0.2
                && WORLD.room(*p, lift)
        });
    (spot.expect("no room there"), lift)
}
/// What the first two people know of each other.
#[derive(Default)]
struct Eyes {
    seen: bool,
    spells: bool,
    /// The least time until a spell arrives.
    meets: Option<f32>,
}
/// Puts two people somewhere and lets the second one cast at the first.
fn look(me: (Vec2, f32), other: (Vec2, f32), cast: bool) -> (Server, Eyes) {
    let mut s = fixed::world();
    put(&mut s, 0, me.0, me.1);
    put(&mut s, 1, other.0, other.1);
    for item in ["A03", "G02", "X01"] {
        s.equip(1, item);
    }
    s.endless(1, true);
    let eyes = Arc::new(Mutex::new(Eyes::default()));
    let mine = eyes.clone();
    let mut bots = Bots::default();
    let brain = Act(move |view: &View, _: &mut Orders| {
        let mut eyes = mine.lock().unwrap();
        eyes.seen = view.person(1).is_some();
        eyes.spells |= !view.spells.is_empty();
        for m in view.spells.iter().filter_map(|v| v.meets) {
            eyes.meets = Some(eyes.meets.map_or(m, |e: f32| e.min(m)));
        }
    });
    bots.add(0, Temper::default(), 1, Box::new(brain));
    let brain = Act(move |_: &View, o: &mut Orders| {
        if cast {
            o.hold(Spell::Beam, 1, Target::Place(me.0), 60.);
        }
    });
    bots.add(1, Temper::default(), 1, Box::new(brain));
    for _ in 0..240 {
        let pads = bots.pads(s.snapshot());
        s.play_step(pads);
    }
    let eyes = std::mem::take(&mut *eyes.lock().unwrap());
    (s, eyes)
}
#[test]
fn who_is_in_a_house_is_seen_only_from_inside() {
    let table = inside("inn", vec2(2.5, 3.6), 0);
    let door = inside("inn", vec2(4.4, 2.6), 0);
    let above = inside("inn", vec2(3., 3.), 1);
    let inn = TOWN.iter().find(|b| b.label == "inn").unwrap();
    let road = (inn.site.to_world(vec2(2.5, 6.) * CELL), 0.);
    let knows = |a, b| {
        let (s, eyes) = look(a, b, false);
        let s = s.snapshot();
        assert_eq!(meets(s, 0, 1), eyes.seen, "whoever is seen is met");
        assert_eq!(hears(s, 0, 1), hears(s, 1, 0), "half of a talk is lost");
        assert_eq!(hears(s, 0, 1), meets(s, 0, 1) || meets(s, 1, 0));
        eyes.seen
    };
    assert!(road.0.distance(table.0) < 6.);
    assert!(!knows(road, table), "seen through the roof");
    assert!(knows(door, table), "not seen in the same room");
    assert!(!knows(table, above), "seen through the ceiling");
    assert!(!knows(above, table), "seen through the floor");
    assert!(knows(table, road), "the road is hidden from inside");
}
#[test]
fn a_beam_that_a_wall_stops_is_no_danger() {
    // The kitchen of the inn, and the room beside it.
    let foe = inside("inn", vec2(7.4, 2.3), 0);
    let me = inside("inn", vec2(4.2, 1.2), 0);
    let eyes = look(me, foe, true).1;
    assert!(eyes.seen && eyes.spells, "there is no beam to see");
    assert_eq!(eyes.meets, None, "behind a wall");
    let eyes = look((START, 0.), (START + vec2(4., 0.), 0.), true).1;
    assert!(eyes.spells && eyes.meets.is_some(), "nothing in the way");
}
#[test]
fn a_follower_goes_through_the_door() {
    let (to, _) = inside("inn", vec2(1.1, 2.6), 0);
    let mut s = fixed::world();
    put(&mut s, 0, START, 0.);
    put(&mut s, 1, START + vec2(1.5, 0.), 0.);
    let mut bots = Bots::default();
    let follow = Act(|_: &View, o: &mut Orders| {
        o.circle(1, 0., 2., 0.);
        o.run = true;
    });
    let lead = Act(move |view: &View, o: &mut Orders| {
        if view.time < 0.2 {
            o.go(to, 0.5, false);
        }
    });
    bots.add(0, Temper::default(), 1, Box::new(follow));
    bots.add(1, Temper::default(), 1, Box::new(lead));
    for _ in 0..30 * 60 {
        let pads = bots.pads(s.snapshot());
        s.play_step(pads);
    }
    let (a, b) = (s.snapshot().actors[0], s.snapshot().actors[1]);
    assert!(b.at.distance(to) < 1.5, "the first one is at {}", b.at);
    let near = a.at.distance(b.at) < 2.6 && WORLD.clear(a.at, b.at, a.lift);
    assert!(near, "left behind at {}, the other is at {}", a.at, b.at);
}
#[test]
fn whoever_flees_leaves_the_room() {
    let (me, foe) = (
        inside("inn", vec2(1.1, 2.6), 0),
        inside("inn", vec2(3.2, 1.9), 0),
    );
    let mut s = fixed::world();
    put(&mut s, 0, me.0, 0.);
    put(&mut s, 1, foe.0, 0.);
    let mut bots = Bots::default();
    let flee = Act(|_: &View, o: &mut Orders| {
        o.circle(1, 60., 90., 0.);
        o.run = true;
    });
    bots.add(0, Temper::default(), 1, Box::new(flee));
    for _ in 0..10 * 60 {
        let pads = bots.pads(s.snapshot());
        s.play_step(pads);
    }
    let a = s.snapshot().actors[0];
    assert!(a.at.distance(foe.0) > 9., "only got to {}", a.at);
}

/// One walk below for somebody whom nothing can kill. Gives what went wrong.
fn below(from: (Vec2, f32), to: (Vec2, f32), most: u32) -> Result<f32, String> {
    let mut w = Trek::new(from.0, from.1, move |o| o.go_up(to.0, to.1, 0.8, false));
    let full = w.s.snapshot().actors[0].hp;
    let (mut last, mut since) = (w.me().0, 0);
    for t in 0..most * 60 {
        w.tick();
        w.s.stage().0[0].hp = full;
        let (at, lift) = w.me();
        if w.news.lock().unwrap().over {
            let there = at.distance(to.0) < 1.5 && (lift - to.1).abs() < 0.6;
            return if there && !w.no_way() {
                Ok(t as f32 / 60.)
            } else {
                Err(format!("{from:?} to {to:?} ended at {at} {lift}"))
            };
        }
        if cave::below(at, lift) && !(cave::PLAN.under(at) && WORLD.room(at, lift)) {
            return Err(format!("{from:?} to {to:?}: in rock at {at} {lift}"));
        }
        if at.distance(last) > 0.5 {
            (last, since) = (at, t);
        } else if t - since > 300 {
            return Err(format!("{from:?} to {to:?}: stuck at {at} {lift}"));
        }
    }
    Err(format!("{from:?} to {to:?}: still at {:?}", w.me()))
}
/// Both ways, along the middle and along both walls.
#[test]
fn bots_walk_every_way_below_and_nobody_gets_stuck() {
    let legs: Vec<_> = cave::legs().collect();
    let quarried = Server::village().snapshot().actors.clone();
    // Not at the very edge of the rock or in a stone to break, where nobody comes to stand.
    let room = |p: Vec2| {
        if quarried.iter().any(|q| q.at.distance(p) < 1.6) {
            return false;
        }
        let mut round = (0..8).map(|i| p + Vec2::from_angle(i as f32 * 0.785) * 0.35);
        round.all(|p| cave::PLAN.under(p) && WORLD.room(p, WORLD.stand(p, cave::FLOOR)))
    };
    let free = |p: Vec2| {
        (0..400)
            .map(|k| p + Vec2::from_angle(k as f32 * 2.4) * (0.12 * (k as f32).sqrt()))
            .find(|p| WORLD.stand(*p, cave::FLOOR) > cave::FLOOR - 0.5 && room(*p))
            .map(|p| (p, WORLD.stand(p, cave::FLOOR)))
    };
    let walks = each(legs.len() * 6, |i| {
        let (a, b, ar, br) = legs[i / 6];
        let side = (b - a).normalize().perp() * [0., 1., -1.][i % 3];
        let from = free(a + side * (ar - 0.7).max(0.));
        let to = free(b + side * (br - 0.7).max(0.));
        let (Some(from), Some(to)) = (from, to) else {
            return Err(format!("no room at {a} or {b}"));
        };
        let (from, to) = if i % 6 < 3 { (from, to) } else { (to, from) };
        below(from, to, 30 + a.distance(b) as u32)
    });
    let wrong: Vec<_> = walks.iter().filter_map(|w| w.as_ref().err()).collect();
    println!("{} walks along {} legs below", walks.len(), legs.len());
    assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
}
/// From ten metres outside to the first hall and out again.
#[test]
fn bots_go_in_and_out_through_every_mouth() {
    let mouths: Vec<Vec2> = cave::mouths().collect();
    let walks = each(mouths.len() * 2, |i| {
        let m = mouths[i / 2];
        let spot = |far: f32, inside: bool| {
            (0..3000)
                .map(|k| {
                    let at = if inside { cave::foot(m) } else { cave::top(m) };
                    at + Vec2::from_angle(k as f32 * 2.4) * (far + 0.002 * k as f32)
                })
                .filter(|p| !inside || cave::PLAN.under(*p))
                .map(|p| (p, WORLD.stand(p, if inside { cave::FLOOR } else { 0. })))
                .find(|(p, lift)| {
                    WORLD.room(*p, *lift) && depth_at(*p, *lift) <= 0. && {
                        inside || foot::walkable(*p)
                    }
                })
                .unwrap()
        };
        let (out, inside) = (spot(9., false), spot(6., true));
        let (from, to) = if i % 2 == 0 {
            (out, inside)
        } else {
            (inside, out)
        };
        below(from, to, 90)
    });
    for (i, w) in walks.iter().enumerate() {
        println!("mouth {} {}: {w:?}", mouths[i / 2], ["in", "out"][i % 2]);
    }
    assert!(walks.iter().all(Result::is_ok));
}
/// Every yard of the island is reached from every other, also over the stones, and nobody falls.
#[test]
fn a_bot_walks_all_over_the_island_in_the_sky() {
    let names = [
        "wake", "garden", "works", "ring", "runes", "bell", "tower", "rest",
    ];
    let all = names.map(|n| {
        foot::nearest(TERRAIN.piece(n).unwrap(), |_| true)
            .unwrap()
            .0
    });
    let wrong = each(all.len() * all.len(), |k| {
        let (from, to) = (all[k / all.len()], all[k % all.len()]);
        let mut w = Trek::new(from, WORLD.stand(from, 0.), move |o| o.go(to, 1., true));
        w.s.stage().1.fighters[0].pupil = Some(bell::Pupil::new(true));
        let fine = w.run(60).is_some() && !w.no_way() && w.me().0.distance(to) < 1.4;
        (!fine).then(|| format!("{from} to {to}: {:?}", w.me()))
    });
    let wrong: Vec<_> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
