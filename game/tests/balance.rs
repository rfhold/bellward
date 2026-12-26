//! The file that balances the game: what a wrong line says, and that the real one makes sense.
use bellward_effects::sim::{Balance, Skill, Sort, balance::Yield, items::ITEMS};

const REAL: &str = include_str!("../assets/balance.txt");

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
const WRONG: [(&str, &str, &str, &str); 63] = [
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
        "Goat | 40 | 8 | 14",
        "the game has no animal Goat",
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
        "Goat | Fleece | 2 | 100",
        "Goat is not in [animals]",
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
        "no station Anvil for Smithing",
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
        "Iron | Iron bar | Iron ore | spills: Coal",
        "can lose Coal, but is not",
    ),
    (
        "[make Smithing at Furnace]",
        "Iron ",
        "Iron | Iron bar | Dragonhide",
        "nothing gives Dragonhide",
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
    for skill in Skill::ALL.into_iter().skip(9) {
        let first = b
            .recipes
            .iter()
            .filter(|r| r.skill == skill)
            .map(|r| r.level);
        assert!(first.min().is_some_and(|l| l <= 10), "{}", skill.name());
    }
    assert!(b.recipes.iter().all(|r| usize::from(r.item) < ITEMS.len()));
}
