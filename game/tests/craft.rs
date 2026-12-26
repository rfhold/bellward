//! Making things at the five kinds of station: what it takes, what it gives and what goes wrong.
mod fixed;

use bellward_effects::sim::{
    Action, BENCHES, Balance, Event, Fighter, Lack, Make, Numbers, Pad, Play, Refusal, Server,
    Skill, Station,
    balance::Mishap,
    items::{self, Thing},
};
use glam::{Vec2, Vec3Swizzles, vec2};
use std::collections::BTreeMap;

fn id(name: &str) -> u16 {
    items::named(name).unwrap_or_else(|| panic!("no {name}"))
}
fn play(s: &Server) -> &Play {
    s.snapshot().play.as_ref().unwrap()
}
fn things(all: &[(&str, u16)]) -> Vec<Thing> {
    let mut out = vec![];
    for (name, count) in all {
        let item = id(name);
        let counted = items::ITEMS[usize::from(item)].kind.counted();
        let (n, count) = if counted { (1, *count) } else { (*count, 1) };
        out.extend((0..n).map(|_| Thing {
            count,
            ..Thing::new(item)
        }));
    }
    out
}
struct Scene {
    s: Server,
    bench: usize,
    seen: Vec<Event>,
}
/// Somebody of level 50 stands at a station with a full belt and an empty pack.
fn scene(station: Station) -> Scene {
    let mut s = fixed::world();
    let bench = BENCHES.iter().position(|b| b.station == station).unwrap();
    let b = &BENCHES[bench];
    let (actors, play) = s.stage();
    (actors[0].at, actors[0].lift) = (b.stands[0], b.at.y);
    actors[0].dir = (b.work.xz() - b.stands[0]).normalize();
    play.items.clear();
    let f = &mut play.fighters[0];
    f.gear = Default::default();
    for (place, tool) in items::BELT.iter().enumerate() {
        f.gear.belt[place] = Some(id(&format!("Bronze {}", tool.0)));
    }
    for skill in Skill::ALL {
        f.skills.set(skill, fixed::numbers().levels.start(50));
    }
    let mut out = Scene {
        s,
        bench,
        seen: vec![],
    };
    out.step(Pad::default(), 2);
    out
}
impl Scene {
    fn me(&self) -> &Fighter {
        &play(&self.s).fighters[0]
    }
    fn change(&mut self) -> &mut Fighter {
        &mut self.s.stage().1.fighters[0]
    }
    fn level(&mut self, skill: Skill, level: u8) {
        let start = fixed::numbers().levels.start(level);
        self.change().skills.set(skill, start);
    }
    fn pack(&mut self, all: &[(&str, u16)]) {
        self.change().gear.pack = things(all);
    }
    fn has(&self, name: &str) -> u16 {
        self.me().gear.count(id(name))
    }
    fn step(&mut self, pad: Pad, ticks: usize) {
        for _ in 0..ticks {
            let p = &self.s.snapshot().actors[0];
            let aim = if pad.aim == Vec2::ZERO {
                p.at + p.dir
            } else {
                pad.aim
            };
            self.s.play_step([Pad {
                aim,
                ground: aim,
                ..pad
            }]);
            let events = play(&self.s).fighters[0].events.clone();
            self.seen.extend(events);
        }
    }
    fn begin(&mut self, name: &str, count: u16) {
        self.seen.clear();
        let at = BENCHES[self.bench].at.xz();
        let make = Some(Make::Begin {
            item: id(name),
            count,
            at,
        });
        self.step(
            Pad {
                make,
                ..Pad::default()
            },
            1,
        );
    }
    /// Until the work is over. Gives the seconds.
    fn wait(&mut self) -> f32 {
        let mut n = 0;
        while self.me().making.is_some() {
            self.step(Pad::default(), 1);
            n += 1;
            assert!(n < 60 * 600, "it never ends");
        }
        n as f32 / 60.
    }
    fn lacks(&self) -> Vec<Lack> {
        let lack = |e: &Event| match e {
            Event::Refused(Refusal::Lacks(why)) => Some(*why),
            _ => None,
        };
        self.seen.iter().filter_map(lack).collect()
    }
    fn count(&self, what: impl Fn(&Event) -> bool) -> usize {
        self.seen.iter().filter(|e| what(e)).count()
    }
    fn made(&self) -> usize {
        self.count(|e| matches!(e, Event::Made { .. }))
    }
}

type Case = (
    Station,
    &'static str,
    Option<usize>,
    &'static [(&'static str, u16)],
    Skill,
    u8,
);
/// What is made where, with which place of the belt, from what, and from which level.
const CASES: [Case; 10] = [
    (
        Station::Furnace,
        "Iron bar",
        None,
        &[("Iron ore", 1)],
        Skill::Smithing,
        10,
    ),
    (
        Station::Furnace,
        "Twin seeds",
        None,
        &[("Bronze bar", 1), ("Hemp", 1)],
        Skill::Goldsmithing,
        5,
    ),
    (
        Station::Anvil,
        "Iron knife",
        Some(3),
        &[("Iron bar", 1)],
        Skill::Smithing,
        10,
    ),
    (
        Station::Workbench,
        "Bone bow",
        Some(4),
        &[("Antler", 2), ("Hemp", 1)],
        Skill::Fletching,
        22,
    ),
    (
        Station::Workbench,
        "Leaf cape",
        Some(5),
        &[("Feather", 2)],
        Skill::Tailoring,
        1,
    ),
    (
        Station::Workbench,
        "Ruby",
        Some(6),
        &[("Pearl", 1)],
        Skill::Goldsmithing,
        10,
    ),
    (
        Station::RuneTable,
        "Arcane rune",
        Some(6),
        &[("Stone", 1)],
        Skill::Enchanting,
        1,
    ),
    (
        Station::RuneTable,
        "Castle teleport tablet",
        Some(6),
        &[("Stone", 1), ("Arcane rune", 10)],
        Skill::Enchanting,
        6,
    ),
    (
        Station::RuneTable,
        "Desert teleport tablet",
        Some(6),
        &[("Stone", 1), ("Arcane rune", 10), ("Wind rune", 10)],
        Skill::Enchanting,
        30,
    ),
    (
        Station::Cauldron,
        "Health potion",
        None,
        &[("Heartleaf", 2)],
        Skill::Alchemy,
        1,
    ),
];

#[test]
fn every_station_works_with_hand_or_belt_and_says_what_is_missing() {
    let n = fixed::numbers();
    for (station, what, tool, needs, skill, level) in CASES {
        println!("{what}");
        let mut s = scene(station);
        let log = ("Log", 1);
        let all: Vec<_> = needs.iter().copied().chain([log]).collect();
        // With everything, the tool on the belt.
        s.pack(&all);
        s.begin(what, 1);
        assert!(s.me().making.is_some(), "{:?}", s.seen);
        s.step(Pad::default(), 100);
        let held = s.me().held(items::MAIN).map(|i| i.kind);
        assert_eq!(held, tool.map(|place| items::BELT[place].1), "in the hand");
        let seconds = 100. / 60. + s.wait();
        let r = n.recipe(id(what)).unwrap();
        assert_eq!(s.made(), 1, "{:?}", s.seen);
        assert!((seconds - n.seconds(r)).abs() < 0.8, "{seconds} seconds");
        assert_eq!(s.has(what), r.count, "in the pack");
        for (item, _) in needs {
            assert_eq!(s.has(item), 0, "{item} is used up");
        }
        let burns = station == Station::Furnace;
        assert_eq!(s.has("Log"), u16::from(!burns));
        assert!(s.me().tool.is_none(), "the tool is back on the belt");
        // The tool in the hand.
        if let Some(place) = tool {
            let held = s.change().gear.belt[place].take().unwrap();
            s.pack(&all);
            s.begin(what, 1);
            s.wait();
            assert_eq!(s.lacks(), [Lack::Tool(place)]);
            assert_eq!((s.made(), s.me().gear.pack.len()), (0, things(&all).len()));
            s.change().gear.equip(held);
            s.begin(what, 1);
            s.wait();
            assert_eq!(s.made(), 1, "{:?}", s.seen);
            s.change().gear.belt[place] = Some(held);
        }
        // One of each material too few.
        for (item, count) in needs {
            let less = all.iter().map(|(name, n)| {
                let short = name == item;
                (*name, n - u16::from(short))
            });
            let less: Vec<_> = less.filter(|m| m.1 > 0).collect();
            s.pack(&less);
            s.begin(what, 1);
            assert_eq!(s.lacks(), [Lack::Item(id(item), *count)]);
        }
        if level > 1 {
            s.pack(&all);
            s.level(skill, level - 1);
            s.begin(what, 1);
            assert_eq!(s.lacks(), [Lack::Level(id(what))]);
            s.level(skill, 50);
        }
        if burns {
            s.pack(needs);
            // Hot from before.
            for _ in 0..n.fuel - 1 {
                s.pack(needs);
                s.begin(what, 1);
                s.wait();
                assert_eq!(s.made(), 1, "{:?}", s.seen);
            }
            s.pack(needs);
            s.begin(what, 1);
            assert_eq!(s.lacks(), [Lack::Fuel]);
        }
        let other = BENCHES.iter().position(|b| b.station != station).unwrap();
        s.pack(&all);
        s.bench = other;
        s.begin(what, 1);
        assert_eq!(s.lacks(), [Lack::Away(station)]);
    }
}

#[test]
fn work_goes_on_piece_by_piece_until_the_material_ends() {
    let mut s = scene(Station::Furnace);
    s.pack(&[("Iron ore", 7), ("Log", 2)]);
    s.begin("Iron bar", 4);
    let mut most = 0;
    while let Some(m) = &s.me().making {
        most = most.max(m.past.len());
        assert_eq!(s.has("Iron bar") as usize, m.made());
        assert_eq!(usize::from(s.has("Iron ore")), 7 - m.past.len());
        s.step(Pad::default(), 1);
    }
    assert_eq!((s.made(), most, s.lacks()), (4, 3, vec![]));
    // It says what is missing for the fourth.
    s.begin("Iron bar", 10);
    s.wait();
    assert_eq!(s.made(), 3);
    assert_eq!(s.lacks(), [Lack::Item(id("Iron ore"), 1)]);
    // Seven pieces took two logs, and the furnace is good for three more.
    assert_eq!((s.has("Log"), play(&s.s).heat(s.bench)), (0, 3));
}

#[test]
fn whoever_is_disturbed_loses_nothing() {
    let moves: [(&str, Pad); 5] = [
        (
            "a step",
            Pad {
                movement: vec2(1., 0.),
                ..Pad::default()
            },
        ),
        (
            "a roll",
            Pad {
                roll: true,
                movement: vec2(1., 0.),
                ..Pad::default()
            },
        ),
        (
            "a stroke",
            Pad {
                action: Some(Action::Punch),
                ..Pad::default()
            },
        ),
        (
            "the panel closes",
            Pad {
                make: Some(Make::Stop),
                ..Pad::default()
            },
        ),
        ("a blow", Pad::default()),
    ];
    for (what, pad) in moves {
        let mut s = scene(Station::Furnace);
        s.pack(&[("Iron ore", 3), ("Log", 1)]);
        s.begin("Iron bar", 3);
        s.step(Pad::default(), 150);
        assert!(s.me().making.as_ref().unwrap().done() > 0.5, "{what}");
        let experience = s.me().skills.clone();
        if what == "a blow" {
            s.s.stage().0[0].hp -= 1.;
        }
        s.step(pad, 1);
        assert!(s.me().making.is_none(), "{what} ends it");
        s.step(Pad::default(), 200);
        assert!(s.me().making.is_none(), "{what} ends it for good");
        assert_eq!((s.has("Iron ore"), s.made()), (3, 0), "{what}");
        assert_eq!(play(&s.s).heat(s.bench), 5, "{what}: the heat stays");
        assert_eq!(
            format!("{experience:?}"),
            format!("{:?}", s.me().skills),
            "{what}"
        );
    }
}

#[test]
fn what_has_no_room_lies_beside_the_station() {
    let mut s = scene(Station::Workbench);
    let mut all = vec![("Feather", 10)];
    all.push(("Stone", items::PACK_SLOTS as u16 - 1));
    s.pack(&all);
    s.begin("Leaf cape", 2);
    s.wait();
    assert_eq!(s.made(), 2);
    assert!(s.count(|e| matches!(e, Event::Made { lies: true, .. })) == 2);
    assert_eq!((s.has("Leaf cape"), s.has("Feather")), (0, 6));
    let lying: Vec<_> = play(&s.s).items.iter().collect();
    assert_eq!(lying.len(), 2);
    for l in lying {
        assert_eq!(l.item, id("Leaf cape"));
        let p = &s.s.snapshot().actors[0];
        assert!(l.at.distance(p.at) < 2.5 && (l.lift - p.lift).abs() < 0.5);
    }
}

/// The fixed numbers, but each piece takes two ticks.
fn quick() -> Numbers {
    let text = include_str!("data/balance.txt");
    let mut inside = false;
    let rows = text.lines().map(|row| {
        if row.starts_with('[') {
            inside = row == "[stations]";
        }
        match row.rsplit_once('|') {
            Some((start, _)) if inside => format!("{start}| 0.03"),
            _ => row.to_owned(),
        }
    });
    Balance::read(&rows.collect::<Vec<_>>().join("\n"))
        .unwrap()
        .into()
}
/// Make a thing over and over from a fresh pack: how many were made, and what was lost.
fn many(
    station: Station,
    what: &str,
    skill: Skill,
    level: u8,
    pieces: usize,
) -> (usize, BTreeMap<u16, usize>) {
    let mut s = scene(station);
    let n = quick();
    s.s.rebalance(n.clone());
    let r = n.recipe(id(what)).unwrap();
    let start = n.levels.start(level);
    let mut fresh = s.me().gear.clone();
    let needs = r.needs.iter().map(|(item, count)| Thing {
        count: *count,
        ..Thing::new(*item)
    });
    fresh.pack = needs
        .flat_map(|t| match t.info().kind.counted() {
            true => vec![t],
            false => vec![Thing::new(t.item); usize::from(t.count)],
        })
        .collect();
    s.change().gear = fresh.clone();
    let (mut made, mut lost) = (0, BTreeMap::new());
    while made + lost.values().sum::<usize>() < pieces {
        if s.me().making.is_none() {
            s.begin(what, 99);
        }
        s.seen.clear();
        // The furnace never gets cold here.
        let bench = s.bench;
        s.s.stage().1.warm(bench, 5);
        s.change().skills.set(skill, start);
        s.step(Pad::default(), 1);
        for e in s.seen.clone() {
            match e {
                Event::Made { item, count, .. } => {
                    assert_eq!((item, count), (r.item, r.count));
                    assert!(r.needs.iter().all(|(i, _)| s.me().gear.count(*i) == 0));
                    made += 1;
                }
                Event::Lost { item, lost: of, .. } => {
                    assert_eq!(item, r.item);
                    for (item, count) in &r.needs {
                        let left = count - u16::from(*item == of);
                        assert_eq!(s.me().gear.count(*item), left, "the rest stays");
                    }
                    assert_eq!(s.me().gear.count(r.item), 0);
                    *lost.entry(of).or_default() += 1;
                }
                _ => panic!("{e:?}"),
            }
            s.change().gear = fresh.clone();
        }
    }
    (made, lost)
}

#[test]
fn ten_thousand_pieces_go_wrong_as_often_as_the_file_says() {
    let of = |lost: &BTreeMap<u16, usize>| lost.values().sum::<usize>() as f32;
    // At the level it needs one in ten.
    let (made, lost) = many(
        Station::Furnace,
        "Twin seeds",
        Skill::Goldsmithing,
        5,
        10_000,
    );
    println!("{made} made, {lost:?} lost");
    assert!((of(&lost) - 1000.).abs() < 100.);
    // Either of the two that the file names, half of the times each.
    assert_eq!(lost.len(), 2);
    assert!(
        lost.values()
            .all(|n| (*n as f32 - of(&lost) / 2.).abs() < 60.)
    );
    // Practice helps, and from ten levels above on nothing goes wrong.
    let (_, lost) = many(
        Station::Cauldron,
        "Health potion",
        Skill::Alchemy,
        7,
        10_000,
    );
    assert!((of(&lost) - 400.).abs() < 65., "{lost:?}");
    assert_eq!(lost.keys().collect::<Vec<_>>(), [&id("Heartleaf")]);
    let (_, lost) = many(Station::Workbench, "Ruby", Skill::Goldsmithing, 20, 2000);
    assert_eq!(lost.len(), 0);
}
#[test]
fn what_is_neither_liquid_nor_fragile_never_goes_wrong() {
    for (station, what, skill) in [
        (Station::Anvil, "Bronze knife", Skill::Smithing),
        (Station::Workbench, "Yew bow", Skill::Fletching),
        (Station::RuneTable, "Arcane rune", Skill::Enchanting),
    ] {
        let (made, lost) = many(station, what, skill, 1, 3000);
        assert_eq!((made, lost.len()), (3000, 0), "{what}");
    }
}
#[test]
fn two_runs_have_the_same_luck() {
    let run = || {
        let mut s = scene(Station::Cauldron);
        s.level(Skill::Alchemy, 1);
        s.s.rebalance(quick());
        s.pack(&[("Heartleaf", 28)]);
        s.begin("Health potion", 99);
        s.wait();
        s.seen
    };
    assert_eq!(run(), run());
}

#[test]
fn better_metal_works_faster_and_teaches_the_same() {
    let run = |hammer: &str| {
        let mut s = scene(Station::Anvil);
        s.level(Skill::Smithing, 1);
        s.pack(&[("Bronze bar", 1)]);
        s.change().gear.belt[3] = Some(id(hammer));
        s.begin("Bronze knife", 1);
        let seconds = s.wait();
        let gain = s.seen.iter().find_map(|e| match e {
            Event::Made { gain, .. } => Some(*gain),
            _ => None,
        });
        (seconds, gain.unwrap())
    };
    let (bronze, adamant) = (run("Bronze hammer"), run("Adamant hammer"));
    assert!(
        (bronze.0 / adamant.0 - 1.8).abs() < 0.25,
        "{bronze:?} {adamant:?}"
    );
    // Two seconds of work at level 1.
    assert_eq!((bronze.1, adamant.1), (20, 20));
}

#[test]
fn two_work_side_by_side_and_share_the_heat() {
    let mut s = scene(Station::Furnace);
    let bench = &BENCHES[s.bench];
    let (actors, play_) = s.s.stage();
    (actors[1].at, actors[1].lift) = (bench.stands[1], bench.at.y);
    let start = fixed::numbers().levels.start(50);
    play_.fighters[1].skills.set(Skill::Smithing, start);
    play_.fighters[1].gear.pack = things(&[("Iron ore", 2)]);
    s.pack(&[("Iron ore", 3), ("Log", 1)]);
    let make = |count| Pad {
        make: Some(Make::Begin {
            item: id("Iron bar"),
            count,
            at: bench.at.xz(),
        }),
        ..Pad::default()
    };
    // The second has no log, so the first lights it.
    let aimed = |s: &Server, i: usize, pad: Pad| Pad {
        aim: s.snapshot().actors[i].at + s.snapshot().actors[i].dir,
        ..pad
    };
    let step = |s: &mut Scene, a: Pad, b: Pad| {
        let pads = [aimed(&s.s, 0, a), aimed(&s.s, 1, b)];
        s.s.play_step(pads);
    };
    step(&mut s, make(3), Pad::default());
    for _ in 0..30 {
        step(&mut s, Pad::default(), Pad::default());
    }
    assert_eq!(play(&s.s).heat(s.bench), 5);
    step(&mut s, Pad::default(), make(2));
    let mut both = 0;
    for _ in 0..60 * 15 {
        step(&mut s, Pad::default(), Pad::default());
        let at_work = |i: usize| {
            let m = play(&s.s).fighters[i].making.as_ref();
            m.is_some_and(|m| m.works())
        };
        both += usize::from(at_work(0) && at_work(1));
    }
    assert!(both > 200, "at the same time");
    let bars = |i: usize| play(&s.s).fighters[i].gear.count(id("Iron bar"));
    assert_eq!((bars(0), bars(1)), (3, 2));
    assert_eq!(play(&s.s).heat(s.bench), 0);
}

#[test]
fn whoever_leaves_the_world_in_the_middle_of_a_piece_leaves_its_heat() {
    let mut a = scene(Station::Furnace);
    a.pack(&[("Log", 1), ("Copper ore", 2), ("Tin ore", 2)]);
    a.begin("Bronze bar", 2);
    while !(a.me().making.as_ref()).is_some_and(|m| m.works() && m.past.len() == 1) {
        a.step(Pad::default(), 1);
    }
    let bench = a.bench;
    let heat = |s: &Server| play(s).heat(bench);
    let had = heat(&a.s);
    // The second piece takes its share as it begins.
    a.step(Pad::default(), 5);
    assert!(had > 0 && a.me().making.as_ref().unwrap().done() > 0.);
    // Only who has come into a world can leave it.
    a.change().life = 1;
    a.s.leave(0);
    assert!(a.me().making.is_none(), "nobody left");
    assert_eq!(heat(&a.s), had);
}
#[test]
fn a_fire_spell_heats_a_furnace_like_a_log() {
    for (spell, ticks) in [
        (bellward_effects::sim::Spell::Fire, 80),
        (bellward_effects::sim::Spell::Spark, 60),
        (bellward_effects::sim::Spell::Inferno, 200),
    ] {
        let mut s = scene(Station::Furnace);
        let b = &BENCHES[s.bench];
        s.change().endless = true;
        s.change().gear.equip(id("Rowan wand"));
        let pad = Pad {
            aim: b.at.xz(),
            action: Some(Action::Cast(spell)),
            power: 1,
            ..Pad::default()
        };
        assert_eq!(play(&s.s).heat(s.bench), 0);
        s.step(pad, ticks);
        s.step(Pad::default(), 60);
        assert_eq!(play(&s.s).heat(s.bench), 5, "{spell:?}");
        s.pack(&[("Iron ore", 1)]);
        s.begin("Iron bar", 1);
        s.wait();
        assert_eq!(s.made(), 1, "{:?}", s.seen);
        // Turned away from it nothing happens.
        let mut s = scene(Station::Furnace);
        s.change().endless = true;
        s.change().gear.equip(id("Rowan wand"));
        let p = s.s.snapshot().actors[0].at;
        s.step(
            Pad {
                aim: p * 2. - b.at.xz(),
                ..pad
            },
            ticks,
        );
        assert_eq!(play(&s.s).heat(s.bench), 0, "{spell:?}");
    }
}

#[test]
fn new_numbers_count_from_the_next_piece_on() {
    let text = include_str!("data/balance.txt");
    let change = |from: &str, to: &str| {
        assert!(text.contains(from));
        Numbers::from(Balance::read(&text.replace(from, to)).unwrap())
    };
    let row = "Iron    | Iron bar    | Iron ore             | spills: Iron ore";
    let mut s = scene(Station::Furnace);
    s.pack(&[("Iron ore", 9), ("Log", 1)]);
    s.begin("Iron bar", 9);
    s.step(Pad::default(), 60);
    s.s.rebalance(change(
        row,
        "Iron | Iron bar | 3 Iron ore | spills: Iron ore",
    ));
    while s.made() == 0 {
        s.step(Pad::default(), 1);
    }
    assert_eq!(s.has("Iron ore"), 8, "the old way");
    while s.made() == 1 {
        s.step(Pad::default(), 1);
    }
    assert_eq!(s.has("Iron ore"), 5, "the new way");
    // Nothing else needs iron bars but the knife.
    let knife = "Knife | 0 | 1 | | 1 | *, *, *, *, *";
    assert!(text.contains(knife));
    let gone = text
        .replace(row, "")
        .replace(knife, "Knife | 0 | 1 | | 1 | *, -, *, *, *");
    let gone = Balance::read(&gone);
    s.step(Pad::default(), 30);
    s.s.rebalance(gone.unwrap().into());
    s.wait();
    assert_eq!(s.has("Iron ore"), 2, "the piece in work is finished");
    assert_eq!(s.lacks(), [Lack::Unknown(id("Iron bar"))]);
    s.s.rebalance(fixed::numbers().clone());
}

#[test]
fn a_walk_of_two_steps_leads_to_the_place_and_things_on_the_ground_come_first() {
    let mut s = scene(Station::Anvil);
    let b = &BENCHES[s.bench];
    let out = (b.stands[0] - b.work.xz()).normalize();
    s.s.stage().0[0].at = b.stands[0] + out * 0.9;
    s.pack(&[("Iron bar", 1)]);
    s.begin("Iron knife", 1);
    s.step(Pad::default(), 70);
    assert!(s.s.snapshot().actors[0].at.distance(b.stands[0]) < 0.12);
    s.wait();
    assert_eq!(s.made(), 1);
    // The key at a station is never the beginning of other work.
    let press = Pad {
        pickup: true,
        hold: true,
        ..Pad::default()
    };
    assert!(play(&s.s).bench(&s.s.snapshot().actors[0]) == Some(s.bench));
    s.step(press, 1);
    assert!(s.me().toil.is_none());
}

#[test]
fn whatever_goes_wrong_is_told_without_a_number_that_could_be_a_chance() {
    for how in Mishap::ALL {
        let text = how.words(id("Gold bar"), id("Gold ore"));
        assert!(text.ends_with(", 1 Gold ore lost"), "{text}");
    }
    let text = Mishap::Spills.words(id("Gold bar"), id("Gold ore"));
    assert_eq!(text, "The gold spilled, 1 Gold ore lost");
    let text = Mishap::Snaps.words(id("Bone bow"), id("Antler"));
    assert_eq!(text, "The bow snapped, 1 Antler lost");
}
