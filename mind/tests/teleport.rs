//! Teleports, as a script sees them.
mod common;
use common::*;
use serde_json::json;

/// I have stood in the circle of the Castle and have its tablet, and that of the Abbey.
fn world() -> World {
    let mut w = World::new();
    w.pack = vec!["S01".into(), "S05".into()];
    w.circles = vec!["Castle".into()];
    w.party = vec!["p2".into()];
    w
}
fn run(world: World, text: &str, seconds: f64) -> Play {
    let mut play = Play::with(world, &format!("{text}\nwait(999)"));
    play.run(seconds);
    play
}
fn lines(world: World, text: &str, seconds: f64) -> Vec<String> {
    let play = run(world, text, seconds);
    assert!(play.failures.is_empty(), "{}", play.failures[0]);
    play.lines()
}

#[test]
fn it_is_true_when_i_stand_in_the_circle() {
    for (call, left) in [
        ("teleport(\"Castle\")", 59),
        ("teleport(\"Castle\", \"party\")", 53),
    ] {
        let text = format!(
            "local from = view.time\nprint({call})\n\
             print(me.at.x, me.at.y, me.runes.arcane, me.runes.wind, me.teleporting, view.time - from > 3)"
        );
        let hope = [
            String::from("true"),
            format!("40 40 {left} {left} nil true"),
        ];
        assert_eq!(lines(world(), &text, 6.), hope, "{call}");
    }
}
#[test]
fn it_says_in_plain_words_why_not() {
    let poor = |rune: &str, n: u64| {
        let mut w = world();
        w.runes[rune] = n.into();
        w
    };
    let mut alone = world();
    alone.party.clear();
    let mut empty = world();
    empty.pack.clear();
    let mut dead = world();
    dead.bodies[ME].health = 0.;
    (dead.bodies[ME].ghost, dead.bodies[ME].body) = (Some("free"), Some(FURNACE));
    let cases = [
        (
            world(),
            "\"Abbey\"",
            "you have never stood in the Abbey circle",
        ),
        (empty, "\"Castle\"", "needs a Castle teleport tablet"),
        (alone, "\"Castle\", \"party\"", "you are in no party"),
        (
            poor("arcane", 6),
            "\"Castle\", \"party\"",
            "needs 7 Arcane runes and 7 Wind runes",
        ),
        (
            poor("wind", 0),
            "\"Castle\"",
            "needs 1 Arcane rune and 1 Wind rune",
        ),
        (dead, "\"Castle\"", "you are a ghost"),
    ];
    for (w, how, why) in cases {
        let text = format!("local ok, why = teleport({how})\nprint(ok, why, me.at.x < 9)");
        assert_eq!(lines(w, &text, 2.), [format!("false {why} true")], "{how}");
    }
}
#[test]
fn a_cast_that_breaks_says_what_broke_it() {
    // Something else that the script does in the middle of it.
    let begin = |then: &str| {
        format!(
            "local once = true\nwhen(function() return once and me.teleporting and me.teleporting.share > 0.3 end, \
             function() once = false {then} end)\nprint(teleport(\"Castle\"))\n"
        )
    };
    let cases = [
        ("go_to(nearest(\"person\"))", ["you moved", "interrupted"]),
        ("roll(place(3, 0))", ["you moved", "interrupted"]),
        (
            "cast(\"bolt\", nearest(\"person\"))",
            ["you did something else", "interrupted"],
        ),
    ];
    for (text, hope) in cases {
        let said = lines(world(), &begin(text), 6.);
        assert_eq!(said.len(), 1, "{text}: {said:?}");
        assert!(
            hope.iter().any(|h| said[0] == format!("false {h}")),
            "{text}: {said:?}"
        );
    }
    let text = "print(teleport(\"Castle\"))\nprint(me.at.x)\nwait(999)";
    let mut play = Play::with(world(), text);
    play.run(1.);
    play.world.hurt(ME, FOE, 5.);
    play.run(1.);
    assert_eq!(play.lines(), ["false you were hit", "0"]);
}
/// The cast before it can go on for a look, and that is not the one that this call waits for.
#[test]
fn a_refusal_is_heard_although_an_older_cast_goes_on() {
    let text = "print(teleport(\"Abbey\"))\nwait(999)";
    let mut play = Play::with(world(), text);
    play.world.teleporting = Some(("Castle".into(), false, 1.));
    // Two looks before the world has done anything.
    play.think();
    play.think();
    play.run(1.);
    assert_eq!(
        play.lines(),
        ["false you have never stood in the Abbey circle"]
    );
}
/// Somebody of the party was faster.
#[test]
fn whoever_is_taken_along_meanwhile_is_told_where() {
    for (to, hope) in [
        ("Castle", "true nil"),
        ("Abbey", "false you were taken along to the Abbey circle"),
    ] {
        let text = "on(\"teleported\", function(e) print(e.to, e.by and e.by.name) end)\n\
                    local ok, why = teleport(\"Castle\")\nprint(ok, why)";
        let mut play = Play::with(world(), &format!("{text}\nwait(999)"));
        play.run(1.);
        play.world.teleporting = None;
        play.world.orders.hands = Hands::Free;
        let taken = json!({"kind": "teleported", "to": to, "by": FRIEND});
        play.world.events.push(taken);
        play.run(1.);
        assert_eq!(play.lines(), [format!("{to} p2"), hope.into()]);
    }
}
#[test]
fn circles_and_casts_are_seen() {
    let mut w = world();
    w.events
        .push(json!({"kind": "new_circle", "circle": "Castle"}));
    let text = r#"
on("new_circle", function(e) print("new", e.circle) end)
print(table.concat(me.circles, " "), me.teleporting)
local once = true
when(function() return once and me.teleporting and me.teleporting.share > 0.3 end, function()
    once = false
    local t = me.teleporting
    print(t.to, t.party, t.share < 0.7)
end)
teleport("Castle", "party")"#;
    let said = lines(w, text, 4.);
    let hope = ["Castle nil", "new Castle", "Castle true true"];
    assert!(hope.iter().all(|h| said.iter().any(|s| s == h)), "{said:?}");
}
#[test]
fn a_wrong_word_stops_the_script_with_a_hint() {
    for (call, hope) in [
        ("teleport(\"Castel\")", "Did you mean `Castle`?"),
        ("teleport()", "teleport needs the name of a circle"),
        (
            "teleport(\"Castle\", \"all\")",
            "\"party\" or nothing after the circle",
        ),
    ] {
        let play = run(world(), call, 1.);
        let said = play.failures.first().map(ToString::to_string);
        assert!(
            said.as_ref().is_some_and(|s| s.contains(hope)),
            "{call}: {said:?}"
        );
    }
}
