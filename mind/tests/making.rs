//! Making things at a station, as a script sees it.
mod common;
use common::*;

fn world(ores: usize) -> World {
    let mut w = World::new();
    w.pack = vec!["Y01".into(); ores];
    w
}
fn lines(world: World, text: &str, seconds: f64) -> Vec<String> {
    let mut play = Play::with(world, &format!("{text}\nwait(999)"));
    play.run(seconds);
    assert!(play.failures.is_empty(), "{}", play.failures[0]);
    play.lines()
}
const MAKE: &str = r#"
local ok, why, done = make("Iron bar", COUNT)
print(ok, why, done.made, done.lost, me.counts.V04 or 0, me.counts.Y01 or 0, me.making)
"#;

#[test]
fn only_who_gets_something_has_gathered() {
    let text = "print(gather(nearest(\"spot\", 9, function(s) return s.can end)))\nwait(999)";
    for (taken, hope) in [(false, "true nil"), (true, "false somebody else took it")] {
        let mut play = Play::new(text);
        for _ in 0..80 {
            if !play.world.working {
                play.run(0.1);
            }
        }
        assert!(play.world.working);
        if taken {
            play.world.spots[0].ripe = false;
        }
        play.run(3.).fine();
        assert_eq!(play.lines(), [hope]);
        assert_eq!(play.world.pack.iter().any(|i| i == "Z05"), !taken);
    }
}
#[test]
fn it_walks_to_the_station_and_makes_as_many_as_asked() {
    for (count, ores, hope) in [
        ("2", 7, "true nil 2 0 2 3 nil"),
        ("nil", 7, "true nil 1 0 1 5 nil"),
        ("\"all\"", 7, "true nil 3 0 3 1 nil"),
    ] {
        let text = MAKE.replace("COUNT", count);
        assert_eq!(lines(world(ores), &text, 8.), [hope], "{count}");
    }
}
#[test]
fn what_goes_wrong_is_counted_and_told() {
    let mut w = world(8);
    w.unlucky = 1;
    let text = format!("on(\"lost\", function(e) print(e.how) end)\n{MAKE}").replace("COUNT", "3");
    let said = lines(w, &text, 9.);
    let hope = ["The iron spilled, 1 Iron ore lost", "true nil 2 1 2 3 nil"];
    assert_eq!(said, hope);
}
#[test]
fn only_a_shortage_sends_the_recipe_for_checking() {
    let mut play = Play::with(
        world(1),
        r#"make("Iron bar")
           make("Gold bar")
           make("Sun ring")
           make("Iron ore")
           wait(999)"#,
    );
    play.run(2.).fine();
    let checked: Vec<_> = play
        .log
        .iter()
        .filter_map(|row| {
            let (_, json) = row.split_once(' ').unwrap();
            serde_json::from_str::<Change>(json).unwrap().check_recipe
        })
        .collect();
    assert_eq!(checked, ["V04", "P01"]);
}
#[test]
fn it_says_in_plain_words_why_it_cannot() {
    let cases = [
        (world(1), "make(\"Iron bar\")", "false needs 2 Iron ore"),
        (world(5), "make(\"Gold bar\")", "false needs Smithing 25"),
        (world(5), "make(\"Sun ring\")", "false needs a chisel"),
        (
            world(5),
            "make(\"Iron ore\")",
            "false nobody knows how to make that",
        ),
        // It asks for more than there is.
        (world(5), "make(\"Iron bar\", 3)", "false needs 2 Iron ore"),
    ];
    for (w, call, hope) in cases {
        let from = w.bodies[ME].at;
        let mut play = Play::with(
            w,
            &format!("local ok, why = {call}\nprint(ok, why)\nwait(999)"),
        );
        play.run(8.);
        assert_eq!(play.lines(), [hope], "{call}");
        assert!(
            call.contains('3') || play.world.bodies[ME].at == from,
            "it stays"
        );
    }
    let mut w = world(0);
    w.belt.insert("chisel".into(), "I26".into());
    w.runes["fire"] = 24.into();
    let text = "local ok, why = make(\"Sun ring\")\nprint(ok, why)";
    assert_eq!(
        lines(w, text, 1.),
        ["false needs 25 Fire rune"],
        "runes are not in the pack"
    );
}
#[test]
fn a_blow_ends_it_and_it_can_go_on() {
    let text = r#"
local ok, why, done = make("Iron bar", 4)
print(ok, why, done.made)
print(make("Iron bar", "all"))
"#;
    let mut play = Play::with(world(8), &format!("{text}\nwait(999)"));
    while play.world.making.as_ref().is_none_or(|m| m.2 < 1) {
        play.run(0.1);
    }
    play.run(0.3);
    play.world.hurt(ME, FOE, 5.);
    play.run(8.);
    let said = play.lines();
    assert_eq!(said[0], "false you were hit 1");
    assert!(said[1].starts_with("true nil"), "{said:?}");
    assert_eq!(play.world.pack, ["V04"; 4]);
}
#[test]
fn wrong_names_and_counts_are_faults_that_help() {
    for (call, hope) in [
        (
            "make(\"Iron beer\")",
            "There is no thing called `Iron beer`",
        ),
        ("make(\"Iron bar\", 0)", "from 1 to 99"),
        ("make(\"Iron bar\", 1, { fast = true })", "fast"),
        ("recipe(5)", "needs the name or the id"),
    ] {
        let mut play = Play::with(world(4), call);
        play.run(1.);
        let said = play.failures.first().map(|f| f.to_string());
        assert!(
            said.as_ref().is_some_and(|s| s.contains(hope)),
            "{call}: {said:?}"
        );
    }
}
#[test]
fn stations_are_seen_and_recipes_are_read() {
    let text = r#"
local s = nearest("station")
print(s.kind, s.at.y, s.heat, #view.stations, distance(s))
local r = recipe("V04")
print(r.name, r.station, r.needs[1].name, r.needs[1].count, r.tool, recipe("Iron ore"))
"#;
    let hope = ["furnace -5 3 1 5", "Iron bar furnace Iron ore 2 nil nil"];
    assert_eq!(lines(world(0), text, 1.), hope);
}
