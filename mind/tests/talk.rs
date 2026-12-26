//! Words to the party, and letting go of things.
mod common;
use common::*;
use serde_json::json;

fn says(world: World, text: &str, lines: &[&str]) -> Play {
    let mut play = Play::with(world, &format!("{text}\nwait(99)"));
    play.run(4.).fine();
    assert_eq!(play.lines(), lines, "{text}");
    play
}

#[test]
fn the_party_is_told_with_a_place_or_without() {
    let play = says(
        World::new(),
        "print(tell_party('hello'))",
        &["false no party"],
    );
    assert!(play.world.said.is_empty());
    let mut world = World::new();
    world.party = vec!["p1".into()];
    let play = says(
        world,
        "print(tell_party('come here', place(3, 4))) print(tell_party(7))",
        &["true", "true"],
    );
    let party = |text: &str, at| Word::Party {
        text: text.into(),
        at,
    };
    let all = [party("come here", Some(p(3., 4.))), party("7", None)];
    assert_eq!(play.world.said, all);
}
#[test]
fn a_text_too_many_says_so() {
    let mut world = World::new();
    world.party = vec!["p1".into()];
    let play = says(
        world,
        "for i = 1, 5 do print((if i % 2 == 0 then say else tell_party)(i)) wait(0.2) end",
        &["true", "true", "true", "true", "false too much"],
    );
    assert_eq!(play.world.said.len(), 4);
    let mut play = Play::new("for i = 1, 4 do say(i) wait(0.2) end wait(8) print(say(5)) wait(99)");
    play.run(10.).fine();
    assert_eq!(play.lines(), ["true"]);
    assert_eq!(play.world.said.len(), 5);
}
#[test]
fn what_the_party_says_is_marked() {
    let mut world = World::new();
    for word in [
        json!({ "party": { "text": "come", "at": { "x": 3., "y": 4. } } }),
        json!({ "party": { "text": "stay" } }),
        json!({ "text": "good day" }),
    ] {
        let event = json!({ "kind": "said", "by": FRIEND, "word": word });
        world.events.push(event);
    }
    says(
        world,
        "on('said', function(e) print(e.by.name, e.text, e.party, e.place and distance(e.place, place(3, 0))) end)",
        &["p2 come true 4", "p2 stay true nil", "p2 good day nil nil"],
    );
}
#[test]
fn drop_says_what_fell_or_why_not() {
    let play = says(
        World::new(),
        "local ok, what = drop('C02', 5) print(ok, what.item, what.count) print(drop('C02')) \
         ok, what = drop('fire', 20) print(ok, what.item, what.count) \
         print(give(nil, 'I02'))",
        &[
            "true C02 1",
            "false you have none",
            "true R02 20",
            "false no target",
        ],
    );
    assert_eq!(play.world.done.len(), 2);
}
