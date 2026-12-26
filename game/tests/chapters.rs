//! The made chapters of the handbook in the real simulation: every program runs, and what claims
//! to win, to teach, to heal or to dodge does it.
#![cfg(feature = "minds")]
use bellward_effects::{
    bots::{
        Bonds, Bots, Temper,
        arena::{self, Entrant, stage},
        way,
    },
    link::{
        script::{Script, Shared},
        shelves::{self, handbook},
    },
    sim::{Part, Server, Skill, Skills, foot, items},
    terrain::TERRAIN,
};
use bellward_mind::{Draft, Mind, TOPICS};
use glam::Vec2;
use std::collections::BTreeMap;

/// Chapter, heading before it, words behind `lua`, text.
fn programs() -> Vec<(String, String, String)> {
    let mut found = vec![];
    for t in handbook().0 {
        if TOPICS.iter().any(|(name, _)| *name == t.name) {
            continue;
        }
        let mut heading = String::new();
        for (i, part) in t.text.split("```").enumerate() {
            if i % 2 == 0 {
                let last = part.lines().rfind(|l| l.starts_with('#'));
                heading = last.map_or(heading, |l| l.trim_start_matches(['#', ' ']).into());
            } else if let Some(text) = part.strip_prefix("lua\n") {
                found.push((t.name.clone(), heading.clone(), text.into()));
            }
        }
    }
    found
}
fn program(chapter: &str, part: &str) -> String {
    let all = programs().into_iter();
    let mut fits = all
        .filter(|p| p.0 == chapter && p.2.contains(part))
        .map(|p| p.2);
    let one = fits.next().unwrap_or_else(|| panic!("{chapter}: {part}"));
    assert!(fits.next().is_none(), "{chapter}: {part} is there twice");
    one
}
/// Verbs that another part of the game brings. Without them their programs wait.
fn missing(text: &str) -> bool {
    ["tell_party", "drop", "give"].into_iter().any(|verb| {
        let mut mind = Mind::new(1);
        let ask =
            format!("print(pcall(function() return {verb} ~= nil end)) while true do wait(1) end");
        mind.change(Draft::new(&ask).unwrap(), "", 0.);
        let view = bellward_effects::bots::View::default();
        let _ = mind.think::<_, _, bellward_effects::bots::Change>(0.1, &view, &view.events);
        let there = mind.lines().next().is_some_and(|l| l.text == "true true");
        text.contains(&format!("{verb}(")) && !there
    })
}
fn led(name: &str, text: &str, side: u8, kit: &[&'static str], seed: u32) -> (Entrant, Shared) {
    let mut mind = Mind::new(u64::from(seed));
    mind.change(Draft::new(text).unwrap(), "", 0.);
    let lead = Shared::new(mind, 0.);
    let mut e = Entrant::named("fighter", side).unwrap();
    e.name = name.into();
    e.kit = kit.to_vec();
    e.runes = 999;
    e.brain = Some(Box::new(Script::new(lead.clone())));
    (e, lead)
}
fn play(server: &mut Server, bots: &mut Bots, seconds: f32) {
    for _ in 0..(seconds * 60.) as u32 {
        let pads = bots.pads(server.snapshot());
        server.play_step(pads);
    }
}
fn failures(lead: &Shared) -> Vec<String> {
    let all = lead.lock().failures.drain(..).collect::<Vec<_>>();
    (all.iter()
        .filter(|f| !f.message.contains("reached its end")))
    .map(|f| f.to_string())
    .collect()
}
fn learned(server: &Server, id: usize, skill: Skill) -> f64 {
    server.snapshot().play.as_ref().unwrap().fighters[id]
        .skills
        .experience(skill)
}
fn friends(text: &str) -> String {
    // The arena has no parties; whoever stands there is meant.
    text.replace("p.party", "true")
        .replace("nearest(\"party\"", "nearest(\"person\"")
}

#[test]
fn every_program_of_the_chapters_runs_in_the_game() {
    let all = programs();
    assert!(all.len() >= 14, "{}", all.len());
    let mut waiting = vec![];
    for (chapter, heading, text) in all {
        if missing(&text) {
            waiting.push(format!("{chapter}: {heading}"));
            continue;
        }
        for quiet in [false, true] {
            let kit = arena::kit("healer");
            let (ash, lead) = led("Ash", &text, 1, &kit, 5);
            let friend = Entrant::named("healer", 1).unwrap();
            let mut foe = Entrant::named("fighter", 2).unwrap();
            if quiet {
                foe.brain = None;
            }
            let (mut server, mut bots) = stage(11, vec![ash, friend, foe]);
            if quiet {
                server.stage().0[1].hp = 0.;
            }
            play(&mut server, &mut bots, 40.);
            let failed = failures(&lead);
            assert!(
                failed.is_empty(),
                "{chapter}, {heading}: {failed:?}\n{text}"
            );
        }
    }
    println!("waiting for their verbs: {waiting:?}");
}
#[test]
fn the_whole_fight_wins_more_than_it_loses() {
    let text = program("fighting", "state.fight = state.fight");
    let text = text.replace("p == sparring()", "p.name ~= \"Ash\"");
    let mut won = BTreeMap::<_, (u32, u32)>::new();
    for foe in [
        "fighter",
        "quiet_fighter",
        "healer",
        "guard",
        "grazer",
        "beam_holder",
    ] {
        for seed in 0..12 {
            let (mut ash, _) = led("Ash", &text, 1, &arena::kit("fighter"), seed);
            ash.runes = arena::RUNES;
            let out = arena::fight(seed, 90., vec![ash, Entrant::named(foe, 2).unwrap()]);
            let w = won.entry(foe).or_insert((0, 0));
            match out.winner {
                Some(1) => w.0 += 1,
                Some(_) => w.1 += 1,
                None => {}
            }
        }
    }
    println!("won and lost of 12: {won:?}");
    let (a, b) = won.values().fold((0, 0), |s, w| (s.0 + w.0, s.1 + w.1));
    assert!(a > b, "{won:?}");
}

#[test]
fn a_pair_raises_strength_arcana_devotion_and_health_and_nobody_dies() {
    let text = friends(&program("levels", "local function mate"));
    for (kit, skill) in [
        (vec!["A01"], Skill::Strength),
        (vec!["F01"], Skill::Strength),
        (vec![], Skill::Arcana),
    ] {
        let (a, la) = led("Ash", &text, 1, &kit, 1);
        let (b, lb) = led("Wren", &text, 1, &kit, 2);
        let (mut s, mut bots) = stage(3, vec![a, b]);
        for _ in 0..60 {
            play(&mut s, &mut bots, 1.);
            let hp: Vec<_> = s.snapshot().actors[..2].iter().map(|a| a.hp).collect();
            assert!(hp.iter().all(|h| *h > 0.), "{skill:?} {hp:?}");
        }
        assert!(failures(&la).is_empty() && failures(&lb).is_empty());
        let got = |skill| learned(&s, 0, skill) + learned(&s, 1, skill);
        println!(
            "{kit:?}: {skill:?} {:.0}, devotion {:.0}, health {:.0} a minute",
            got(skill),
            got(Skill::Devotion),
            got(Skill::Health)
        );
        assert!(got(skill) > 200. && got(Skill::Devotion) > 200. && got(Skill::Health) > 100.);
    }
}
#[test]
fn the_shield_raises_defense() {
    let shield = friends(&program("levels", "-- Defense."));
    let strike = friends(&program("levels", "local function mate"));
    let (a, la) = led("Ash", &shield, 1, &["A01", "H02", "K02"], 1);
    let (b, _) = led("Wren", &strike, 1, &["A01"], 2);
    let (mut s, mut bots) = stage(3, vec![a, b]);
    play(&mut s, &mut bots, 60.);
    println!(
        "defense {:.0} in a minute, health left {}",
        learned(&s, 0, Skill::Defense),
        s.snapshot().actors[0].hp
    );
    assert!(failures(&la).is_empty());
    assert!(s.snapshot().actors[0].hp > 0.);
    assert!(learned(&s, 0, Skill::Defense) > 300.);
}
#[test]
fn healing_whoever_needs_it_raises_devotion() {
    let text = program("levels", "-- Devotion.");
    let (a, la) = led("Ash", &text, 1, &[], 1);
    let mut b = Entrant::named("fighter", 1).unwrap();
    b.brain = None;
    let (mut s, mut bots) = stage(3, vec![a, b]);
    s.stage().0[1].hp = 20.;
    play(&mut s, &mut bots, 8.);
    assert!(failures(&la).is_empty());
    assert!(s.snapshot().actors[1].hp >= 80.);
    assert!(learned(&s, 0, Skill::Devotion) > 100.);
}
/// Who casts Strike at a script again and again, and how much of it falls on them.
fn struck(text: &str, seed: u32) -> f32 {
    let caster = "while true do local who = nearest(\"person\") if who then keep_distance(who, 6) cast(\"strike\", who) wait(0.6) else go_to(place(0, 6), { near = 1, within = 0.5 }) end wait(0.1) end";
    let kit = ["G02", "X02", "X02", "X02", "X02", "X02", "X02"];
    let (a, _) = led("Ash", text, 1, &["G02", "X03", "X03", "X03"], seed);
    let (b, _) = led("Wren", caster, 2, &kit, seed + 9);
    let (mut s, mut bots) = stage(seed, vec![a, b]);
    s.stage().0[0].hp = 10_000.;
    play(&mut s, &mut bots, 15.);
    10_000. - s.snapshot().actors[0].hp
}
#[test]
fn whoever_keeps_turning_is_struck_less() {
    let still = "while true do wait(1) end";
    let straight = "while true do walk(place(1, 0)) wait(1.5) walk(place(-1, 0)) wait(1.5) end";
    let react = "on(\"cast_at_me\", function(e) roll_away(e.by) end) while true do wait(1) end";
    let guide = program("fighting", "e.spell ~= \"strike\"");
    let sum = |text: &str| (0..6).map(|seed| struck(text, seed)).sum::<f32>() / 6.;
    let zigzag = "local l = false while true do l = not l local w = nearest(\"person\") if w then circle(w, 9, { left = l, run = true }) end wait(0.3) end";
    let rolls = "while true do local w = nearest(\"person\") if w and me.can_roll then roll(place(math.random() - 0.5, math.random() - 0.5)) end wait(0.1) end";
    let far = "while true do local w = nearest(\"person\") if w then flee(w) end wait(0.1) end";
    let dome = "while true do cast(\"dome\", me, { hold = 3 }) end";
    for (name, text) in [
        ("still", still),
        ("straight", straight),
        ("rolls at the cast", react),
        ("guide", &*guide),
        ("zigzag", zigzag),
        ("rolls always", rolls),
        ("flees", far),
        ("dome", dome),
    ] {
        println!("{name}: {:.0} health in 15 s", sum(text));
    }
    assert!(sum(&guide) < 0.6 * sum(still));
}
/// Ash alone in the real world, led by this script.
fn abroad(text: &str, at: Vec2, kit: &[&'static str], seconds: f32) -> (Server, Shared) {
    way::prepare();
    let mut s = Server::river(&[Part {
        name: "Ash".into(),
        at: foot::nearest(at, |_| true).unwrap().0,
        dir: Vec2::X,
        human: 0,
        kit: kit.to_vec(),
        runes: 100,
        skills: Skills::default(),
    }]);
    let mut mind = Mind::new(1);
    mind.change(Draft::new(text).unwrap(), "", 0.);
    let lead = Shared::new(mind, 0.);
    let mut bots = Bots::default();
    bots.add(0, Temper::default(), 1, Box::new(Script::new(lead.clone())));
    play(&mut s, &mut bots, seconds);
    assert!(failures(&lead).is_empty());
    (s, lead)
}
#[test]
fn work_that_needs_nobody_teaches_two_at_once() {
    let text = program("levels", "-- Works at all it finds");
    way::prepare();
    for (tools, least) in [(false, 150.), (true, 1500.)] {
        let part = |name: &str, x: f32| Part {
            name: name.into(),
            at: foot::nearest(Vec2::new(x, -5.6), |_| true).unwrap().0,
            dir: Vec2::X,
            human: 0,
            kit: vec!["A03", "G02"],
            runes: 100,
            skills: Skills::default(),
        };
        let mut s = Server::river(&[part("Ash", 37.4), part("Wren", 40.)]);
        for f in s.stage().1.fighters.iter_mut().take(2).filter(|_| tools) {
            for (place, id) in ["I01", "I02", "I11"].into_iter().enumerate() {
                f.gear.belt[place] = items::index(id);
            }
        }
        let mut bots = Bots::default();
        let mut leads = vec![];
        for id in 0..2 {
            let mut mind = Mind::new(id as u64);
            mind.change(Draft::new(&text).unwrap(), "", 0.);
            let lead = Shared::new(mind, 0.);
            bots.add(
                id,
                Temper::default(),
                1,
                Box::new(Script::new(lead.clone())),
            );
            leads.push(lead);
        }
        play(&mut s, &mut bots, 600.);
        for (id, lead) in leads.iter().enumerate() {
            assert_eq!(failures(lead), Vec::<String>::new());
            let got: Vec<_> = (Skill::ALL.into_iter())
                .map(|k| (k, learned(&s, id, k).round()))
                .filter(|g| g.1 > 0.)
                .collect();
            println!("work, tools {tools}, {id}: {got:?}");
            assert!(got.iter().map(|g| g.1).sum::<f64>() > least);
        }
    }
}
#[test]
fn the_hunter_learns_and_takes_what_an_animal_leaves() {
    let text = program("fighting", "-- Hunts");
    for (kit, skill) in [
        (vec![], Skill::Arcana),
        (vec!["C01", "D01"], Skill::Archery),
        (vec!["A01"], Skill::Strength),
    ] {
        // Only the first one shoots with spells.
        let text = match skill {
            Skill::Arcana => text.clone(),
            _ => text.replace("can_cast(\"bolt\")", "false"),
        };
        let (_, _, at, _) = TERRAIN
            .herds
            .iter()
            .find(|h| h.0.name() == "chicken")
            .unwrap();
        let (s, _) = abroad(&text, *at, &kit, 90.);
        let feather = items::index("Z14").unwrap();
        let gear = &s.snapshot().play.as_ref().unwrap().fighters[0].gear;
        println!(
            "{skill:?}: {:.0}, {} feathers",
            learned(&s, 0, skill),
            gear.count(feather)
        );
        assert!(
            learned(&s, 0, skill) > 0. && gear.count(feather) > 0,
            "{skill:?}"
        );
    }
}
/// Name, storey, spot and ids, as the chapter on the world gives them.
fn heaps() -> Vec<(String, usize, Vec2, Vec<String>)> {
    let all = handbook().0.into_iter();
    let world = all.into_iter().find(|t| t.name == "world").unwrap().text;
    let table = world.split("| Things |").nth(1).unwrap();
    let rows = table.lines().skip(2).take_while(|l| l.starts_with('|'));
    rows.flat_map(|l| {
        let cells: Vec<_> = l.split('|').map(str::trim).collect();
        let heaps = cells[3].split("; ").map(|heap| {
            let (way, ids) = heap.split_once(": ").unwrap();
            let (storey, spot) = match way.strip_prefix("floor +") {
                Some(way) => way.split_once(" at ").unwrap(),
                None => ("0", way),
            };
            let (x, y) = spot.split_once(',').unwrap();
            let spot = Vec2::new(x.parse().unwrap(), y.parse().unwrap());
            let ids = ids.split(' ').map(String::from).collect();
            (cells[1].to_string(), storey.parse().unwrap(), spot, ids)
        });
        heaps.collect::<Vec<_>>()
    })
    .collect()
}
#[test]
fn whoever_goes_where_the_world_says_sees_what_lies_there() {
    let heaps = heaps();
    assert!(heaps.iter().filter(|h| h.1 > 0).count() > 15, "{heaps:?}");
    assert!(heaps.iter().filter(|h| h.1 == 0).count() > 10, "{heaps:?}");
    for (name, storey, at, ids) in heaps {
        let height = storey * 3;
        let mut text = format!(
            "print(go_to({{ x = {}, y = {}, height = {height} }}, {{ within = 60 }}))\nwait(0.5)\n",
            at.x, at.y,
        );
        for id in &ids {
            text += &format!(
                "print(nearest(\"item\", 15, function(i) return i.id == \"{id}\" end) ~= nil, \"{id}\")\n"
            );
        }
        let (_, lead) = abroad(
            &(text + "while true do wait(1) end"),
            at + Vec2::new(0., 14.),
            &[],
            50.,
        );
        let lead = lead.lock();
        let lines: Vec<_> = lead.mind.lines().map(|l| l.text.clone()).collect();
        println!("{name} +{storey} {at}: {lines:?}");
        assert_eq!(lines.len(), ids.len() + 1, "{name}: {lines:?}");
        assert!(
            lines.iter().all(|l| l.starts_with("true")),
            "{name}: {lines:?}"
        );
    }
}

/// All are alike to each other: no text tells of one led in another way.
#[test]
fn no_text_speaks_of_a_player() {
    let eyes = shelves::Eyes {
        me: "Ash",
        met: &BTreeMap::new(),
        bonds: &Bonds::default(),
        now: 0,
    };
    let mut told = vec![
        ("the look".into(), shelves::look().to_string()),
        (
            "the verbs".into(),
            include_str!("../../mind/src/prelude.luau").into(),
        ),
    ];
    for t in handbook().0 {
        told.push((t.name, t.about + "\n" + &t.text));
    }
    for s in shelves::shelves() {
        let things = shelves::look_up(&s.name, None, &eyes).unwrap();
        told.push((s.name, format!("{} {} {things}", s.about, s.schema)));
    }
    for (name, text) in told {
        let mut words = text.split(|c: char| !c.is_alphanumeric());
        let found = words.find(|w| ["player", "players"].contains(&w.to_lowercase().as_str()));
        assert_eq!(found, None, "{name}");
    }
}
