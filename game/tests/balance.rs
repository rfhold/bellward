//! The file that balances the game: what a wrong line says, and that the real one makes sense.
use bellward_effects::sim::{
    Balance, Beast, Skill, Sort,
    balance::Yield,
    items::{self, ITEMS},
};

const REAL: &str = include_str!("../assets/balance.txt");

#[test]
fn only_skeletons_zombies_and_vampires_supply_old_world_coins() {
    let b = Balance::read(REAL).unwrap();
    let coin = items::index("Z49").unwrap();
    assert!(b.recipe(coin).is_none());
    assert!(!b.goods.iter().any(|g| g.item == coin));
    assert!(!b.harvest.contains_key(&coin));
    for &kind in Beast::ALL {
        let drops = b
            .animal(kind)
            .drops
            .iter()
            .any(|d| d.item == coin && d.percent > 0.);
        assert_eq!(
            drops,
            matches!(kind, Beast::Skeleton | Beast::Zombie | Beast::Vampire)
        );
    }
}

#[test]
fn island_foraging_keeps_the_two_mussel_beds_distinct() {
    for text in [REAL, include_str!("data/balance.txt")] {
        let b = Balance::read(text).unwrap();
        for (slug, id, level, tool, pieces) in [
            ("mussels", "Z10", 15, None, 1),
            ("sea-mussels", "T25", 3, None, 2),
            ("shell", "Z31", 1, None, 1),
            ("coconut-palm", "Z43", 5, None, 2),
            ("wheat", "Z38", 5, Some(2), 3),
            ("hive", "Z40", 10, None, 1),
            ("mushrooms", "Z42", 12, None, 2),
            ("swamp-herbs", "Z46", 20, Some(2), 2),
            ("lichen", "Z47", 22, Some(2), 2),
            ("nightshade", "Z48", 25, Some(2), 2),
        ] {
            let sort = Sort::named(slug).unwrap();
            assert_eq!(sort.gives(), Some(id));
            let w = b.work(sort);
            assert_eq!(
                (w.skill, w.level, w.tool, w.pieces),
                (Skill::Foraging, level, tool, pieces),
                "{slug}"
            );
            assert!(matches!(w.yields, Yield::Sure(i) if ITEMS[usize::from(i)].id == id));
        }
    }
}

#[test]
fn desert_gathering_requirements() {
    for text in [REAL, include_str!("data/balance.txt")] {
        let b = Balance::read(text).unwrap();
        for (sort, item, level, tool, pieces) in [
            (Sort::DatePalm, "Z44", 15, None, 3),
            (Sort::Cactus, "Z45", 18, Some(2), 2),
        ] {
            let work = b.work(sort);
            assert_eq!(
                (work.skill, work.level, work.tool),
                (Skill::Foraging, level, tool)
            );
            assert_eq!((work.seconds, work.pieces, work.back), (4., pieces, 480));
            assert!(matches!(work.yields, Yield::Sure(i) if ITEMS[usize::from(i)].id == item));
        }
    }
}

#[test]
fn teleport_tablet_requirements() {
    let id = |name| items::named(name).unwrap();
    for text in [REAL, include_str!("data/balance.txt")] {
        let b = Balance::read(text).unwrap();
        for (i, level) in [6, 10, 14, 18, 22, 26, 28, 30, 33, 36, 40]
            .into_iter()
            .enumerate()
        {
            // The small test balance has its own Castle recipe and omits S02 through S05.
            if text != REAL && i < 5 {
                continue;
            }
            let tablet = b
                .recipe(items::index(&format!("S{:02}", i + 1)).unwrap())
                .unwrap();
            assert_eq!(
                (tablet.skill, tablet.level, tablet.count),
                (Skill::Enchanting, level, 1)
            );
            assert_eq!(
                tablet.needs,
                [
                    (id("Stone"), 1),
                    (id("Arcane rune"), 10),
                    (id("Wind rune"), 10)
                ]
            );
        }
    }
}

/// The real file with the first row that starts like this one replaced, and the number of its line.
fn with(section: &str, row: &str, new: &str) -> (String, usize) {
    let mut lines: Vec<_> = REAL.lines().map(str::to_owned).collect();
    let from = lines.iter().position(|l| l == section).expect(section);
    let at = from
        + lines[from..]
            .iter()
            .position(|l| l.starts_with(row))
            .expect(row);
    lines[at] = new.into();
    (lines.join("\n"), at + 1)
}
/// Section, start of the row, what stands there instead, and what has to be said about it.
const WRONG: [(&str, &str, &str, &str); 72] = [
    (
        "[levels]",
        "top level",
        "top level | fifty",
        "\"fifty\" should be a number",
    ),
    (
        "[levels]",
        "top level",
        "top level | 400",
        "it has to lie from 2 to 200",
    ),
    (
        "[levels]",
        "each level",
        "each level needs this much more experience | 0",
        "more than 0",
    ),
    (
        "[failing]",
        "percent at",
        "percent at the level a thing needs | -1",
        "0 is the least",
    ),
    (
        "[fuel]",
        "pieces",
        "pieces that 1 Log heats | nan",
        "should be a number",
    ),
    (
        "[fighting]",
        "level for two",
        "level for two runes | 10.5",
        "a whole number from 1 on",
    ),
    (
        "[fighting]",
        "level for three",
        "level for three runes | 51",
        "level 51 is needed, the top is 50",
    ),
    (
        "[fighting]",
        "level for two",
        "level for two runes | Tin",
        "no metal Tin",
    ),
    (
        "[fighting]",
        "percent less",
        "percent less suffered at the top level | 95",
        "90 is the most",
    ),
    ("[lessons]", "Arcana", "Arcana | much", "should be a number"),
    ("[casting]", "runes", "runes | 1 | 3", "3 columns, 4 needed"),
    (
        "[casting]",
        "runes",
        "runes | 1 | 3 | 7.5",
        "a whole number from 0 on",
    ),
    (
        "[casting]",
        "strength",
        "strength | 1 | 0 | 2",
        "more than 0",
    ),
    (
        "[holding]",
        "seconds until a Push",
        "seconds until a Push is full | 0",
        "more than 0",
    ),
    (
        "[stamina]",
        "needed again",
        "needed again after it ran out | 120",
        "there is only 100",
    ),
    ("[spells]", "Bolt", "Bolt | -4", "-4 is too little"),
    ("[spells]", "Inferno", "Inferno | 18", "2 columns, 3 needed"),
    (
        "[spells]",
        "Bolt",
        "Bolts | 17",
        "[spells] has no use for \"Bolts\"",
    ),
    (
        "[healing]",
        "health after a Revive",
        "health after a Revive | 0",
        "more than 0",
    ),
    (
        "[weapons]",
        "Staff",
        "Staff | big",
        "\"big\" should be a number",
    ),
    (
        "[weapons]",
        "Knife",
        "Sword | 14",
        "\"Sword\" is there twice",
    ),
    (
        "[tiers]",
        "damage",
        "damage | 1 | 1.15 | 1.3 | 1.45",
        "5 columns, 6 needed",
    ),
    ("[armor]", "chest", "chest | 30", "18 is the most"),
    (
        "[armor]",
        "raised shield",
        "raised shield against spells | 101",
        "100 is the most",
    ),
    ("[wear]", "Orb", "Orb | 25", "2 columns, 3 needed"),
    (
        "[burning]",
        "seconds",
        "seconds a burning tree stands | 0",
        "more than 0",
    ),
    (
        "[potions]",
        "seconds",
        "seconds of a Stamina potion | x",
        "\"x\" should be a number",
    ),
    ("[pages]", "Dome page", "Dome page | 300", "250 is the most"),
    (
        "[necklaces]",
        "Threefold",
        "Threefold pendant | 0",
        "more than 0",
    ),
    (
        "[necklaces]",
        "Threefold",
        "Moon pendant | 3",
        "[necklaces] has no use for \"Moon pendant\"",
    ),
    (
        "[metals]",
        "Steel",
        "Steel | 60 | 1.4",
        "Steel needs level 60, the top is 50",
    ),
    ("[metals]", "Steel", "Steel | 20 | 0", "more than 0"),
    (
        "[rocks]",
        "Slate",
        "Slate | ten | 5 | 4 | 4 | -",
        "\"ten\" should be a number",
    ),
    (
        "[rocks]",
        "Slate",
        "Marble | 10 | 5 | 4 | 4 | -",
        "the game has no rock Marble",
    ),
    (
        "[rocks]",
        "Quartz",
        "Slate | 15 | 7 | 4 | 6 | -",
        "Slate is already on line",
    ),
    (
        "[rocks]",
        "Boulder",
        "Boulder | 1 | 3.5 | 4 | 5 | Gravel",
        "the game has no item \"Gravel\"",
    ),
    (
        "[ores]",
        "Jade",
        "Jadeite | 25",
        "the game has no item \"Jadeite\"",
    ),
    ("[ores]", "Iron ore", "Iron ore | Irn", "no metal Irn"),
    (
        "[finds]",
        "Slate      | Iron ore",
        "Slate | Iron ore | 42 | 35",
        "it has to grow",
    ),
    (
        "[finds]",
        "Slate      | Iron ore",
        "Slate | Iron ore | 90 | 101",
        "between 0 and 100",
    ),
    (
        "[finds]",
        "Slate      | Iron ore",
        "Slate | Iron ore | 90 | 95",
        "the ores of Slate come to more than 100 percent",
    ),
    (
        "[finds]",
        "Slate      | Coal",
        "Slate | Iron ore | 22 | 32",
        "Slate has Iron ore twice",
    ),
    (
        "[finds]",
        "Slate      | Coal",
        "Slate | Log | 22 | 32",
        "Log is not in [ores]",
    ),
    (
        "[finds]",
        "Slate      | Coal",
        "Chalk | Coal | 22 | 32",
        "Chalk is not in [rocks]",
    ),
    (
        "[finds]",
        "Basalt     | Rough diamond",
        "",
        "no rock holds Rough diamond",
    ),
    (
        "[gather]",
        "Hemp",
        "Hemp | Farming | 1 | sickle | 2 | 2 | 4",
        "no skill Farming",
    ),
    (
        "[gather]",
        "Hemp",
        "Hemp | Foraging | 1 | scythe | 2 | 2 | 4",
        "no tool scythe",
    ),
    (
        "[gather]",
        "Hemp",
        "Hemp | Foraging | 1 | sickle | 2 | 0 | 4",
        "a whole number from 1 on",
    ),
    (
        "[gather]",
        "Hemp",
        "Linen | Foraging | 1 | sickle | 2 | 2 | 4",
        "nothing in the world gives Linen",
    ),
    (
        "[gather]",
        "Hemp",
        "Hemp | Foraging | 1 | sickle",
        "4 columns, 7 needed",
    ),
    ("[animals]", "Stag", "Stag | 0 | 8 | 14", "more than 0"),
    (
        "[animals]",
        "Stag",
        "Yak | 40 | 8 | 14",
        "the game has no animal Yak",
    ),
    (
        "[animals]",
        "Chicken",
        "Sheep | 8 | 4 | 1",
        "Sheep is already on line",
    ),
    (
        "[drops]",
        "Sheep",
        "Yak | Fleece | 2 | 100",
        "Yak is not in [animals]",
    ),
    (
        "[stations]",
        "Anvil",
        "Anvil | Smithing | tongs | 2",
        "no tool tongs",
    ),
    (
        "[stations]",
        "Anvil",
        "Bench | Smithing | hammer | 2",
        "the game has no station Bench",
    ),
    (
        "[stations]",
        "Furnace",
        "Anvil | Goldsmithing | - | 3",
        "no station Furnace for Smithing",
    ),
    (
        "[stations]",
        "Furnace",
        "Anvil | Smithing | - | 3",
        "Smithing at Anvil stands twice",
    ),
    (
        "[fuel]",
        "pieces",
        "pieces that 1 Log heats | 2.5",
        "a whole number from 1",
    ),
    (
        "[anvil]",
        "Helm",
        "Helm | 4 | 2 | | 1 | -, *, *",
        "Helm needs 5 names",
    ),
    (
        "[anvil]",
        "Cuirass",
        "Cuirass | 20 | 5 | Stag leather | 1 | *, *, *, *, *",
        "level 60, the top is 50",
    ),
    (
        "[make Smithing at Furnace]",
        "Iron ",
        "Iron | Iron bar | Iron ore | spills",
        "write it as",
    ),
    (
        "[make Smithing at Furnace]",
        "Iron ",
        "Iron | Iron bar | Iron ore | sings: Iron ore",
        "nothing in the game sings",
    ),
    (
        "[make Smithing at Furnace]",
        "Iron ",
        "Iron | Iron bar | Iron ore | spills: Coal",
        "can lose Coal, but is not",
    ),
    (
        "[make Smithing at Furnace]",
        "Iron ",
        "Iron | Iron bar | Threefold pendant",
        "nothing gives Threefold pendant",
    ),
    (
        "[make Smithing at Furnace]",
        "Iron ",
        "Iron | Iron bar | Iron bar",
        "is made from itself",
    ),
    (
        "[make Smithing at Furnace]",
        "Iron ",
        "Iron | Bronze bar | Iron ore",
        "Bronze bar is made twice",
    ),
    (
        "[goods]",
        "Hemp rope",
        "Hemp roap | 2 | 20",
        "the game has no item \"Hemp roap\"",
    ),
    (
        "[goods]",
        "Hemp rope",
        "Hemp rope | 0 | 20",
        "a whole number from 1",
    ),
    (
        "[goods]",
        "Hemp rope",
        "Hemp rope | 21 | 20",
        "21 Hemp rope are too many, 20 is the most",
    ),
    (
        "[goods]",
        "Hemp rope",
        "Hemp rope | 2 | 0",
        "it has to be more than 0",
    ),
    (
        "[goods]",
        "Hemp rope",
        "Bronze axe | 2 | 20",
        "Bronze axe lies about twice",
    ),
];
#[test]
fn a_wrong_line_is_named_with_its_number() {
    for (section, row, new, what) in WRONG {
        let (text, line) = with(section, row, new);
        let said = Balance::read(&text).expect_err(new);
        let fits = |l: &str| {
            let (at, why) = l.split_once(": ").unwrap_or_default();
            at.starts_with("line ") && why.contains(what)
        };
        assert!(said.lines().any(fits), "{new}\n{said}");
        // What is wrong in one row stands on it, or on the row that needs it.
        let elsewhere = [
            "is there twice",
            "no rock holds",
            "no station",
            "stands twice",
            "made twice",
            "come to more than 100",
        ];
        if !elsewhere.iter().any(|w| what.contains(w)) {
            let here = format!("line {line}: ");
            assert!(
                said.lines().any(|l| l.starts_with(&here) && fits(l)),
                "{new}\n{said}"
            );
        }
    }
}
#[test]
fn what_is_missing_is_named_and_so_is_every_wrong_line_at_once() {
    let without = |section: &str| REAL.replace(section, "[other]");
    let said = Balance::read(&without("[stamina]")).unwrap_err();
    assert!(said.contains("[stamina] has no \"a roll\""), "{said}");
    assert!(
        said.contains("[other] is not a section the game knows"),
        "{said}"
    );
    let said = Balance::read(&with("[animals]", "Stag", "").0).unwrap_err();
    assert!(said.contains("[animals] has no stag"), "{said}");
    let said = Balance::read(&format!("a | 1\n{REAL}")).unwrap_err();
    assert_eq!(said, "line 1: a row before the first [section]");
    let (text, first) = with("[spells]", "Beam", "Beam | a");
    let (_, second) = with("[pages]", "Dome page", "");
    let mut lines: Vec<_> = text.lines().collect();
    lines[second - 1] = "Dome page | b";
    let said = Balance::read(&lines.join("\n")).unwrap_err();
    let want = [(first, "a"), (second, "b")];
    let want = want.map(|(line, text)| format!("line {line}: \"{text}\" should be a number"));
    assert_eq!(said, want.join("\n"));
}
/// Wide bounds only: the person who balances the game must not have to ask a test.
#[test]
fn the_file_of_the_game_makes_sense() {
    let b = Balance::read(REAL).unwrap_or_else(|e| panic!("{e}"));
    let [_, two, three] = b.fighting.runes;
    assert!(1 < two && two < three && three <= b.levels.top);
    for m in b.metals.windows(2) {
        assert!(m[0].level < m[1].level && m[0].speed <= m[1].speed);
    }
    assert_eq!(b.metals[0].level, 1, "bronze is for beginners");
    let mut open = vec![];
    for sort in Sort::ALL {
        let work = b.work(sort);
        assert!((0.5..120.).contains(&work.seconds), "{}", sort.name());
        assert!((30..7200).contains(&work.back), "{}", sort.name());
        assert!((1..=12).contains(&work.pieces), "{}", sort.name());
        if work.level == 1 {
            open.push(work.skill);
        }
        if let Yield::Luck { finds, .. } = &work.yields {
            for level in work.level..=b.levels.top {
                let sum: f32 = finds.iter().map(|f| f.chance(level, b.levels.top)).sum();
                assert!(sum <= 100.0001, "{} at level {level}", sort.name());
            }
        }
    }
    for skill in [Skill::Mining, Skill::Forestry, Skill::Foraging] {
        assert!(
            open.contains(&skill),
            "{} has nothing for level 1",
            skill.name()
        );
    }
    // An hour of work must be worth something, and the top must not come in one.
    let hour = 3600. * b.levels.worth(1);
    assert!((5..b.levels.top).contains(&b.levels.of(hour)));
    // What is made is in the game, and a beginner can start each craft early.
    for skill in Skill::RACE.into_iter().skip(9) {
        let first = b
            .recipes
            .iter()
            .filter(|r| r.skill == skill)
            .map(|r| r.level);
        assert!(first.min().is_some_and(|l| l <= 10), "{}", skill.name());
    }
    assert!(b.recipes.iter().all(|r| usize::from(r.item) < ITEMS.len()));
}
/// The script tells the person who balances the game what its numbers come to, so it has to be right.
#[test]
fn the_script_and_the_game_work_out_the_same_for_every_recipe() {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/balance.py");
    let run = std::process::Command::new("python3")
        .args(["-I", script, "--list"])
        .output()
        .expect("python3 runs the script");
    let said = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let b = Balance::read(REAL).unwrap();
    for line in said.lines() {
        let c: Vec<_> = line.split(" | ").collect();
        let number = |i: usize| c[i].parse::<f64>().expect(line);
        let r = b.recipe(items::named(c[0]).expect(line)).expect(line);
        assert_eq!(f64::from(r.level), number(1), "{line}");
        assert!(
            (f64::from(b.seconds(r)) - number(2)).abs() < 0.001,
            "{line}"
        );
        let gain = b.gain(r);
        assert!(
            (gain - number(3)).abs() < 0.001 + gain * 1e-6,
            "{line}, not {gain}"
        );
    }
    assert_eq!(said.lines().count(), b.recipes.len());
}
/// It is there to find a wrong line without the game, so it has to find the same ones.
#[test]
fn the_script_refuses_what_the_game_refuses_about_animals() {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/balance.py");
    let path = std::env::temp_dir().join(format!("bellward-balance-{}.txt", std::process::id()));
    let wrong = [
        ("[harvest]", "River | Perch", "Sea | Perch | 3"),
        ("[harvest]", "Cow   | Milk", "Cow | Milk | 0"),
        ("[harvest]", "Lava  | Lava eel", ""),
        ("[meals]", "Skewer ", "Skewer | 51"),
        ("[meals]", "Skewer ", "Roast | 10"),
        ("[meals]", "Skewer ", "Skewer | 9"),
        (
            "[make Cooking at Millstones]",
            "1 | Flour",
            "1 | Flour | Milk",
        ),
        (
            "[make Cooking at Stove]",
            "1  | Skewer",
            "1 | Skewer | Tough meat",
        ),
        (
            "[make Cooking at Stove]",
            "1  | Skewer",
            "1 | Skewer | Tough meat, Tough meat | burns: Tough meat",
        ),
        (
            "[make Cooking at Stove]",
            "1  | Skewer",
            "1 | Skewer | Tough meat, Log | burns: Tough meat",
        ),
        (
            "[make Cooking at Stove]",
            "1  | Skewer",
            "1 | Skewer | Tough meat | burns: Honey",
        ),
        ("[animals]", "Wolf ", "Wulf | 60 | 12"),
        ("[animals]", "Wolf ", "Wolf | 0 | 12"),
        ("[moves]", "Wolf      | bite ", "Wolf | bark | 11 | 0 | 0"),
        ("[moves]", "Wolf      | bite ", "Wulf | bite | 11 | 0 | 0"),
        ("[moves]", "Wolf      | howl ", "Wolf | bite | 11 | 0 | 0"),
        ("[moves]", "Wolf      | howl ", ""),
        (
            "[moves]",
            "Wolf      | pounce ",
            "Wolf | pounce | 17 | much | 2",
        ),
        (
            "[moves]",
            "Wolf      | pounce ",
            "Wolf | pounce | -1 | 30 | 2",
        ),
        (
            "[leaves]",
            "Spider | bite ",
            "Spider | bite | hunger | 6 | 2.5",
        ),
        ("[leaves]", "Spider | web ", "Spider | net | hold | 2.5 | 0"),
        ("[leaves]", "Spider | web ", "Spider | web | hold | 0 | 0"),
        ("[drops]", "Sheep   | Fleece ", "Yak | Fleece | 1 | 100"),
        ("[drops]", "Sheep   | Fleece ", "Sheep | Fleece | 2 | 101"),
        ("[drops]", "Sheep   | Fleece ", "Stag | Antler | 1 | 80"),
        ("[drops]", "Sheep   | Fleece ", "Ogre | Breath page | 1 | 1"),
    ];
    let run = |text: &str| {
        std::fs::write(&path, text).unwrap();
        let mut python = std::process::Command::new("python3");
        let run = python.args(["-I", script, path.to_str().unwrap(), "--dry"]);
        run.output().expect("python3 runs the script")
    };
    assert!(run(REAL).status.success());
    let mut higher = REAL.to_owned();
    for dish in ["Skewer", "Fried perch", "Bread"] {
        higher = higher.replace(&format!("1  | {dish}"), &format!("2  | {dish}"));
    }
    assert!(Balance::read(&higher).is_err());
    assert!(!run(&higher).status.success());
    for (section, row, new) in wrong {
        let (text, _) = with(section, row, new);
        assert!(Balance::read(&text).is_err(), "the game takes {new:?}");
        assert!(!run(&text).status.success(), "the script takes {new:?}");
    }
    std::fs::remove_file(&path).unwrap();
}
/// Follows every recipe down to what is gathered, dropped by animals or lies about.
#[test]
fn everything_in_the_game_can_be_made_or_found() {
    let b = Balance::read(REAL).unwrap();
    let mut have = vec![false; ITEMS.len()];
    for sort in Sort::ALL {
        match &b.work(sort).yields {
            Yield::Sure(item) => have[usize::from(*item)] = true,
            Yield::Luck { miss, finds } => {
                let all = finds.iter().map(|f| f.item).chain(*miss);
                all.for_each(|item| have[usize::from(item)] = true);
            }
        }
    }
    let mut sources = vec![vec![]; ITEMS.len()];
    for kind in Beast::ALL {
        for d in &b.animal(*kind).drops {
            let i = usize::from(d.item);
            assert!(d.percent > 0.);
            sources[i].push(*kind);
            if !ITEMS[i].rare() {
                have[i] = true;
            }
        }
    }
    // Food gathered by hand or rod and the byproduct of a failed cook.
    assert_eq!(b.harvest.len(), 8);
    for item in b.harvest.keys() {
        assert!(bellward_effects::sim::food::source(*item).is_some());
        have[usize::from(*item)] = true;
    }
    assert!(b.recipes.iter().any(|r| matches!(
        r.risk,
        Some((bellward_effects::sim::Mishap::Burns, _))
    ) && b.can_fail(r, r.level)));
    have[usize::from(items::index("T46").unwrap())] = true;
    let names = |miss: &dyn Fn(usize) -> bool| -> Vec<&str> {
        let all = (0..ITEMS.len()).filter(|i| miss(*i));
        all.map(|i| ITEMS[i].name).collect()
    };
    let made = |i: usize| b.recipe(i as u16).is_some();
    let nowhere = names(&|i| !have[i] && !made(i));
    println!("no recipe makes, no work gives and no animal drops: {nowhere:?}");
    for good in &b.goods {
        have[usize::from(good.item)] = true;
    }
    // Only `world give` brings the pendant. The bell on the island gives soul runes, and whoever jumps
    // off it before has its tablet.
    for name in ["Threefold pendant", "Soul rune", "Island teleport tablet"] {
        have[usize::from(items::named(name).unwrap())] = true;
    }
    for id in items::RELICS.into_iter().chain([items::SEAL]) {
        let item = usize::from(items::index(id).unwrap());
        assert!(
            !have[item] && !made(item),
            "{id} needs the mark of the world or a place in the watch"
        );
        have[item] = true;
    }
    // Each has a single source. Breath comes inside the book.
    let rare: Vec<_> = ITEMS
        .iter()
        .filter(|item| item.rare())
        .map(|item| item.id)
        .collect();
    use Beast::*;
    let expected = [
        ("A06", Vampire),
        ("A07", Ogre),
        ("A08", Troll),
        ("B06", Wolf),
        ("B07", Scorpion),
        ("C04", Skeleton),
        ("E05", SpiderQueen),
        ("F04", Unicorn),
        ("G05", Dragon),
        ("H06", Crab),
        ("J08", Owl),
        ("J09", Bull),
        ("K08", Crocodile),
        ("K09", Dragon),
        ("K10", SpiderQueen),
        ("M06", Goblin),
        ("M07", Ibex),
        ("N04", Zombie),
        ("O05", Bear),
        ("O06", Ghost),
        ("O07", Dracula),
        ("P09", Spider),
        ("P10", Werewolf),
        ("P11", Imp),
        ("P12", Dracula),
        ("Q09", Raven),
        ("Q10", Troll),
    ];
    assert_eq!(rare.len(), expected.len() + 1);
    for (id, source) in expected {
        let i = usize::from(items::index(id).unwrap());
        assert!(ITEMS[i].rare());
        assert_eq!(sources[i], [source], "{id}");
    }
    assert!(sources[usize::from(items::index(items::BREATH_PAGE).unwrap())].is_empty());
    for id in rare {
        let i = usize::from(items::index(id).unwrap());
        assert!(!have[i] && !made(i), "{id} has an ordinary source");
        assert!(
            b.recipes
                .iter()
                .all(|r| r.needs.iter().all(|&(item, _)| usize::from(item) != i))
        );
        have[i] = true;
    }
    for name in nowhere {
        let item = items::named(name).unwrap();
        assert!(have[usize::from(item)], "{name} has to be among the goods");
    }
    // Everybody starts with these. All other tools need one of them.
    for item in items::first_belt() {
        have[usize::from(item.expect("a bronze tool"))] = true;
    }
    loop {
        let before = have.clone();
        for r in &b.recipes {
            let tool = b.trade(r.station, r.skill).unwrap().tool;
            let kind = tool.map(|place| items::BELT[place].1);
            let tool = kind.is_none_or(|k| (0..ITEMS.len()).any(|i| have[i] && ITEMS[i].kind == k));
            let needs = r.needs.iter().all(|(i, _)| have[usize::from(*i)]);
            have[usize::from(r.item)] |= needs && tool;
        }
        if have == before {
            break;
        }
    }
    let lost = names(&|i| !have[i]);
    assert!(lost.is_empty(), "cannot be reached: {lost:?}");
}
