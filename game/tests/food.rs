use bellward_effects::{
    build::TOWN,
    sim::{food::SHOALS, *},
    terrain::{TERRAIN, cave, lava},
};
use glam::{Vec2, Vec3Swizzles};
fn bank(t: food::Harvest) -> Option<Vec2> {
    (0..48)
        .flat_map(|i| {
            [2., 2.5, 3., 3.5, 4., 4.4]
                .map(|r| t.at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 48.) * r)
        })
        .find(|&at| {
            land::depth_at(at, t.lift) == 0.
                && lava(at) < 0.
                && WORLD.room(at, t.lift)
                && WORLD.clear(at, t.at, t.lift)
                && (t.lift == cave::FLOOR || foot::walkable(at))
        })
}
#[test]
fn all_waters_have_a_bank() {
    let mut bad = vec![];
    for &t in SHOALS.iter() {
        let depth = land::depth_at(t.at, t.lift);
        let salt = TERRAIN.salt(t.at);
        let pool = TERRAIN.by_pool(t.at);
        let from = bank(t);
        let fits = match food::source(t.item).unwrap() {
            "Sea" => salt > 0.5 && depth > 0.,
            "Lava" => lava(t.at) > 0.,
            "Ice" | "Swamp" => pool && depth > 0.,
            "River" => !pool && salt < 0.5 && depth > 0.,
            "Cave" => cave::depth(t.at) > 0.,
            _ => false,
        };

        if !fits || from.is_none() {
            bad.push(t);
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
#[test]
fn every_ingredient_has_a_source_on_the_island_and_a_use() {
    use balance::Yield;
    let s = world();
    let state = s.snapshot();
    let p = state.play.as_ref().unwrap();
    let n = state.balance();
    let mut sources = std::collections::HashSet::new();
    for a in &state.actors {
        if let Body::Beast(kind) = a.kind {
            for d in &n.animal(kind).drops {
                if d.percent > 0. {
                    sources.insert(d.item);
                }
            }
        }
    }
    for plant in &p.plants {
        if let Yield::Sure(item) = n.work(plant.sort).yields {
            sources.insert(item);
        }
    }
    sources.extend(n.harvest.keys().copied());
    sources.insert(id("Z39"));
    let mut used = std::collections::HashSet::new();
    for r in n.recipes.iter().filter(|r| r.skill == Skill::Cooking) {
        for &(item, _) in &r.needs {
            assert!(
                sources.contains(&item),
                "{} has no source",
                items::ITEMS[usize::from(item)].name
            );
            used.insert(item);
        }
    }
    for code in (10..=25)
        .map(|i| format!("T{i}"))
        .chain((38..=48).map(|i| format!("Z{i}")))
    {
        assert!(used.contains(&id(&code)), "no recipe uses {code}");
    }
}
#[test]
fn kitchens() {
    let mut s = Server::world();
    let (actors, p) = s.stage();
    for (i, b) in BENCHES.iter().enumerate().filter(|(_, b)| {
        matches!(
            b.station,
            Station::Millstones | Station::Stove | Station::LogFire
        )
    }) {
        let a = &mut actors[0];

        assert!(b.stands.iter().any(|&at| {
            a.at = at;
            a.lift = b.at.y;
            a.dir = (b.work.xz() - at).normalize();
            p.bench(a) == Some(i)
        }));
    }
}

fn part() -> Part {
    Part {
        name: "Ash".into(),
        at: start::START,
        dir: Vec2::X,
        human: 0,
        kit: vec![],
        runes: 100,
        skills: Default::default(),
    }
}
fn world() -> Server {
    Server::river(&[part()])
}
fn me(s: &Server) -> &Fighter {
    &s.snapshot().play.as_ref().unwrap().fighters[0]
}
fn id(code: &str) -> u16 {
    items::index(code).unwrap()
}
fn give(s: &mut Server, item: u16) {
    s.stage().1.fighters[0]
        .gear
        .stow(items::Thing::new(item))
        .unwrap()
}
fn hp(s: &Server) -> f32 {
    s.snapshot().actors[0].hp
}
fn eat(s: &mut Server, code: &str) {
    s.play_step([Pad {
        pick: Some(items::Pick::Drink(id(code))),
        ..Default::default()
    }]);
}
fn step(s: &mut Server, pad: Pad, ticks: usize) {
    for _ in 0..ticks {
        s.play_step([pad]);
    }
}
fn hold(s: &mut Server, ticks: usize) {
    step(
        s,
        Pad {
            hold: true,
            pickup: true,
            ..Default::default()
        },
        1,
    );
    step(
        s,
        Pad {
            hold: true,
            ..Default::default()
        },
        ticks - 1,
    );
}
#[test]
fn only_a_better_meal_counts_and_the_extra_health_fades() {
    let mut s = world();
    let n = Numbers::default();
    let cap = me(&s).most_health(&n);
    s.stage().0[0].hp = 20.;
    for code in ["T10", "T30", "T30", "T45", "T01", "T46"] {
        give(&mut s, id(code))
    }
    eat(&mut s, "T10");
    assert_eq!(hp(&s), 16.);
    eat(&mut s, "T30");
    assert_eq!(hp(&s), 26.);
    assert_eq!(me(&s).most_health(&n), cap + 10.);
    assert_eq!(me(&s).meal.left, 4 * 60 * 60);
    s.stage().1.fighters[0].meal.left = food::LASTS / 2 + 1;
    eat(&mut s, "T30");
    assert_eq!(hp(&s), 26.);
    assert_eq!(me(&s).most_health(&n), cap + 5.);
    assert_eq!(me(&s).gear.count(id("T30")), 1);
    eat(&mut s, "T45");
    assert_eq!(hp(&s), 66.);
    assert_eq!(me(&s).most_health(&n), cap + 50.);
    eat(&mut s, "T30");
    assert_eq!(hp(&s), 66.);
    eat(&mut s, "T01");
    assert_eq!(hp(&s), 66. + n.potions.health / 2.);
    eat(&mut s, "T46");
    assert_eq!(me(&s).gear.count(id("T46")), 1);
    let (a, p) = s.stage();
    a[0].hp = cap + 50.;
    p.fighters[0].meal.left = 1;
    step(&mut s, Pad::default(), 1);
    assert_eq!(hp(&s), cap);
    assert_eq!(me(&s).meal.peak, 0);
}

#[cfg(feature = "minds")]
#[test]
fn reopening_keeps_the_remaining_meal_and_the_pack() {
    use bellward_effects::link::moment::Moment;
    let mut s = world();
    give(&mut s, id("T45"));
    give(&mut s, id("T20"));
    eat(&mut s, "T45");
    step(&mut s, Pad::default(), 120);
    let save = Moment::of(s.snapshot(), &Default::default(), &Default::default());
    let saved: Moment = serde_json::from_slice(&serde_json::to_vec(&save).unwrap()).unwrap();
    let (mut restored, _, _, _) = saved.wake(vec![part()], 1);
    assert_eq!(me(&restored).meal.left, food::LASTS - 120);
    assert_eq!(me(&restored).meal.peak, 50);
    assert_eq!(me(&restored).gear.count(id("T20")), 1);
    assert_eq!(hp(&restored), hp(&s));
    step(&mut restored, Pad::default(), 1);
    assert_eq!(me(&restored).meal.left, food::LASTS - 121);
}

fn beside(s: &mut Server, t: food::Harvest) {
    let a = &mut s.stage().0[0];
    a.at = bank(t).unwrap();
    a.lift = t.lift;
    a.dir = (t.at - a.at).normalize();
    step(s, Pad::default(), 2);
}
#[test]
fn reloading_an_older_balance_cancels_a_catch_without_a_source() {
    let mut s = world();
    beside(&mut s, SHOALS[0]);
    s.stage().1.fighters[0].gear.equip(id("I31"));
    hold(&mut s, 1);
    assert!(me(&s).gathering.is_some());
    let old = Balance::read(include_str!("data/balance.txt")).unwrap();
    assert!(!old.harvest.contains_key(&SHOALS[0].item));
    s.rebalance(old.into());
    assert!(me(&s).gathering.is_none());
    hold(&mut s, 10);
    assert!(me(&s).gathering.is_none());
    assert_eq!(me(&s).skills.experience(Skill::Fishing), 0.);
}
#[test]
fn hold_for_a_catch_with_a_rod_in_each_water() {
    let mut s = world();
    beside(&mut s, SHOALS[0]);
    hold(&mut s, 1);
    assert!(me(&s).events.contains(&Event::Refused(Refusal::Rod)));
    s.stage().1.fighters[0].gear.equip(id("I31"));
    hold(&mut s, 30);
    assert!(me(&s).gathering.is_some());
    step(&mut s, Pad::default(), 1);
    assert!(me(&s).gathering.is_none());
    assert_eq!(me(&s).skills.experience(Skill::Fishing), 0.);
    for code in ["T18", "T19", "T20", "T21", "T22", "T23", "T24"] {
        let t = *SHOALS
            .iter()
            .find(|t| t.item == id(code) && (code != "T23" || t.at.x < -390.))
            .unwrap();
        // A blow cancels a cast. Clear the guarded banks before fishing there.
        if matches!(code, "T23" | "T24") {
            for a in s.stage().0.iter_mut().skip(1) {
                if matches!(a.kind, Body::Beast(_)) && a.at.distance(t.at) < 24. {
                    a.hp = 0.;
                }
            }
        }
        beside(&mut s, t);
        let before = me(&s).skills.experience(Skill::Fishing);
        hold(&mut s, 1);
        let g = me(&s).gathering.unwrap_or_else(|| {
            panic!("{code} {:?} {:?}", s.snapshot().actors[0].at, me(&s).events)
        });
        step(
            &mut s,
            Pad {
                hold: true,
                ..Default::default()
            },
            g.span as usize - 1,
        );
        assert_eq!(
            me(&s).gear.count(t.item),
            1,
            "{code} {:?} {:?}",
            s.snapshot().actors[0].at,
            me(&s).events
        );
        assert!(me(&s).skills.experience(Skill::Fishing) > before);
    }
}
#[test]
fn a_live_cow_gives_milk() {
    let mut s = world();
    let cow = s
        .snapshot()
        .actors
        .iter()
        .find(|a| a.kind == Body::Beast(Beast::Cow))
        .unwrap()
        .at;

    s.stage().0[0].at = cow + Vec2::X * 1.5;
    step(&mut s, Pad::default(), 2);
    hold(&mut s, 120);
    assert_eq!(me(&s).gear.count(id("Z41")), 1, "{:?}", me(&s).events);
    assert!(me(&s).skills.experience(Skill::Foraging) > 0.);
}
fn stand(s: &mut Server, station: Station) -> &'static Bench {
    let b = BENCHES
        .iter()
        .find(|b| {
            b.station == station
                && (station != Station::Millstones
                    || TOWN
                        .get(b.house)
                        .is_some_and(|h| h.label.to_lowercase().contains("wind")))
        })
        .unwrap();
    let a = &mut s.stage().0[0];
    a.at = b.stands[0];
    a.lift = b.at.y;
    a.dir = (b.work.xz() - a.at).normalize();
    step(s, Pad::default(), 2);
    b
}
fn begin(s: &mut Server, b: &Bench, item: u16) {
    step(
        s,
        Pad {
            make: Some(Make::Begin {
                item,
                count: 1,
                at: b.at.xz(),
            }),
            ..Default::default()
        },
        1,
    );
}
fn make(s: &mut Server, b: &Bench, item: u16) {
    begin(s, b, item);
    assert!(me(s).making.is_some(), "{item} {:?}", me(s).events);
    for _ in 0..500 {
        if me(s).making.is_none() {
            return;
        }
        step(s, Pad::default(), 1);
    }
    panic!("still making {item}")
}
#[test]
fn a_beginner_can_make_a_rod_at_the_workbench() {
    let mut s = world();
    let b = stand(&mut s, Station::Workbench);
    for ingredient in ["Hemp rope", "Log"] {
        give(&mut s, items::named(ingredient).unwrap())
    }
    begin(&mut s, b, id("I31"));
    assert!(me(&s).making.is_none());
    s.stage().1.fighters[0].gear.equip(id("B01"));
    make(&mut s, b, id("I31"));
    assert_eq!(me(&s).gear.count(id("I31")), 1);
    assert!(me(&s).skills.experience(Skill::Fletching) > 0.);
}
#[test]
fn the_windmill_and_stove_make_all_dishes() {
    let mut s = world();
    let b = stand(&mut s, Station::Millstones);
    give(&mut s, id("Z38"));
    make(&mut s, b, id("Z39"));
    assert_eq!(me(&s).gear.count(id("Z39")), 1);
    assert_eq!(me(&s).gear.count(id("Z38")), 0);
    assert!(me(&s).skills.experience(Skill::Cooking) > 0.);
    let n = Numbers::default();
    let b = stand(&mut s, Station::Stove);
    assert_eq!(n.meals.len(), 16);
    for (&item, &amount) in &n.meals {
        let f = &mut s.stage().1.fighters[0];
        f.gear.pack.clear();
        f.meal = Default::default();
        f.skills.set(Skill::Cooking, n.levels.start(50));
        let before = f.skills.experience(Skill::Cooking);
        for &(i, count) in &n.recipe(item).unwrap().needs {
            for _ in 0..count {
                give(&mut s, i)
            }
        }
        make(&mut s, b, item);
        assert_eq!(me(&s).gear.pack.len(), 1);
        assert_eq!(me(&s).gear.count(item), 1);
        assert!(me(&s).skills.experience(Skill::Cooking) > before);
        s.stage().0[0].hp = 30.;
        eat(&mut s, items::ITEMS[usize::from(item)].id);
        assert_eq!(hp(&s), 30. + f32::from(amount));
        assert_eq!(me(&s).meal.peak, amount);
    }
}

#[cfg(feature = "minds")]
fn script(s: &mut Server, text: &str, ticks: usize) {
    use bellward_effects::{
        bots::{Bots, Temper},
        link::script::{Script, Shared},
    };
    use bellward_mind::{Draft, Mind};
    let mut mind = Mind::new(1);
    mind.change(Draft::new(text).unwrap(), "", 0.);
    let lead = Shared::new(mind, 0.);
    let mut bots = Bots::default();
    bots.add(0, Temper::default(), 1, Box::new(Script::new(lead.clone())));
    for _ in 0..ticks {
        let pads = bots.pads(s.snapshot());
        s.play_step(pads);
    }
    let l = lead.lock();
    assert!(
        l.failures.is_empty(),
        "{:?}",
        l.failures.first().map(|f| (&f.message, &f.line))
    );
    let lines: Vec<_> = l.mind.lines().map(|l| l.text.clone()).collect();
    assert!(lines.iter().any(|l| l == "done"), "{lines:?}");
}
#[cfg(feature = "minds")]
#[test]
fn a_script_milks_a_live_cow() {
    let mut s = world();
    let cow = s
        .snapshot()
        .actors
        .iter()
        .find(|a| a.kind == Body::Beast(Beast::Cow))
        .unwrap()
        .at;
    s.stage().0[0].at = cow + Vec2::X * 1.5;
    step(&mut s, Pad::default(), 2);
    script(
        &mut s,
        r#"print(milk())
if me.counts.Z41 == 1 then print("done") end
wait(99)"#,
        240,
    );
}
#[cfg(feature = "minds")]
#[test]
fn a_script_fishes_cooks_and_eats_through_the_pad() {
    let mut s = world();
    beside(&mut s, SHOALS[0]);
    s.stage().1.fighters[0].gear.equip(id("I31"));
    script(
        &mut s,
        r#"local t = nearest("shoal")
print(t.item, t.can)
print(fish(t))
if me.counts.T18 == 1 then print("done") end
wait(99)"#,
        360,
    );
    stand(&mut s, Station::LogFire);
    give(&mut s, id("U05"));
    s.stage().1.fighters[0]
        .skills
        .set(Skill::Cooking, Numbers::default().levels.start(50));
    script(
        &mut s,
        r#"print(make("Fried perch", { fire = true }))
print(eat("Fried perch"))
if me.fortified > 0 and me.meal == recipe("Fried perch").health then print("done") end
wait(99)"#,
        540,
    );
    assert_eq!(me(&s).gear.count(id("U05")), 0);
    assert_eq!(me(&s).meal.peak, 12);
}

#[test]
fn log_fire_needs_fuel_and_burns_more_often_than_a_stove() {
    let mut s = world();
    let mut n = Balance::read(&include_str!("../assets/balance.txt").replace(
        "Stove      | Cooking      | -      | 4",
        "Stove | Cooking | - | 0.05",
    ))
    .unwrap();
    n.failing.at_need = 50.;
    s.rebalance(n.into());
    let b = stand(&mut s, Station::LogFire);
    give(&mut s, id("T10"));
    begin(&mut s, b, id("T30"));
    assert!(
        me(&s)
            .events
            .contains(&Event::Refused(Refusal::Lacks(Lack::Item(id("U05"), 1))))
    );
    give(&mut s, id("U05"));
    begin(&mut s, b, id("T30"));
    step(
        &mut s,
        Pad {
            make: Some(Make::Stop),
            ..Default::default()
        },
        1,
    );
    for code in ["T10", "U05"] {
        assert_eq!(me(&s).gear.count(id(code)), 1)
    }
    make(&mut s, b, id("T30"));
    assert_eq!(me(&s).gear.count(id("T46")), 1);
    assert_eq!(me(&s).skills.experience(Skill::Cooking), 0.);
    for code in ["T10", "T30", "U05"] {
        assert_eq!(me(&s).gear.count(id(code)), 0)
    }
    let b = stand(&mut s, Station::Stove);
    let mut burnt = 0;
    for _ in 0..30 {
        let f = &mut s.stage().1.fighters[0];
        f.gear.pack.clear();
        f.skills.set(Skill::Cooking, 0.);
        give(&mut s, id("T10"));
        make(&mut s, b, id("T30"));
        let bad = me(&s).gear.count(id("T46"));
        assert_eq!(me(&s).gear.count(id("T30")) + bad, 1);
        burnt += bad;
    }
    assert!((1..30).contains(&burnt));
}
