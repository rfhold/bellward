//! Changing, saving and coming back.
mod common;
use bellward_mind::{Draft, Mind, Saved};
use common::*;
use serde_json::json;

#[test]
fn a_bad_text_leaves_the_old_one_running() {
    let mut play = Play::new("while true do print('old') wait(1) end");
    play.run(0.5);
    assert!(Draft::new("while true do").is_err());
    play.run(1.).fine();
    assert_eq!((play.lines().len(), play.mind.version()), (2, 1));
}
#[test]
fn any_version_can_be_brought_back() {
    let mut play = Play::new("print('one') wait(9)");
    play.change("print('two') wait(9)");
    let old = play.mind.versions()[0].text.clone();
    play.change(&old);
    play.run(0.1).fine();
    assert_eq!(
        (play.mind.version(), play.lines()),
        (3, vec!["one".to_string()])
    );
}
#[test]
fn state_survives_as_it_was() {
    let mut play = Play::new(
        r##"state.list = { 1, 2.5, "three", { x = true } }
           state.by_id = { [3] = "a", [7] = "b" }
           state["#odd"] = 1 state.mixed = { 1, 2, n = 3 } state.empty = {} state.at = me.at wait(9)"##,
    );
    play.run(0.1).fine();
    play.change(
        r##"assert(state.list[3] == "three" and state.list[4].x and #state.list == 4)
           assert(state.by_id[3] == "a" and state.by_id[7] == "b" and #state.by_id == 0)
           assert(state["#odd"] == 1 and state.mixed[2] == 2 and state.mixed.n == 3)
           assert(next(state.empty) == nil and distance(state.at) == 0)
           print("same") wait(9)"##,
    );
    play.run(0.1).fine();
    assert_eq!(play.lines(), ["same"]);
}
#[test]
fn what_cannot_be_kept_is_named() {
    let mut play = Play::new(
        r#"state.good = 1 state.run = print state.foe = nearest("person") state.deep = { bad = 0 / 0 }
           state.loop = {} state.loop.again = state.loop state[me] = 1 wait(9)"#,
    );
    play.run(0.1).fine();
    let saved = play.mind.save(1.);
    assert_eq!(saved.state, json!({"good": 1, "deep": {}, "loop": {}}));
    play.run(0.1);
    let mut said: Vec<_> = play.failures.iter().map(|f| f.message.clone()).collect();
    said.sort();
    assert_eq!(said.len(), 5, "{said:?}");
    assert!(
        said.iter()
            .any(|m| m == "state.run is a function and cannot be kept"),
        "{said:?}"
    );
    let person =
        "state.foe is a person and cannot be kept. Keep its `name` and use `person(name)`.";
    assert!(said.iter().any(|m| m == person), "{said:?}");
    assert!(play.failures.iter().all(|f| f.during == "state"));
    // Saving again does not wake the author again.
    play.mind.save(2.);
    play.run(0.2);
    assert_eq!(play.failures.len(), 5);
}
#[test]
fn state_has_a_size() {
    let mut play = Play::new("for i = 1, 6000 do state[i] = i end wait(9)");
    play.run(0.1).fine();
    play.mind.save(1.);
    play.run(0.1);
    assert!(
        play.failures[0].message.contains("too large"),
        "{}",
        play.failures[0]
    );
    let mut play = Play::new("state = 5 wait(9)");
    play.run(0.1);
    play.change("wait(9)");
    play.run(0.1);
    assert!(play.failures[0].message.contains("no longer a table"));
}
#[test]
fn a_saved_mind_comes_back() {
    let text = "state.n = (state.n or 0) + 1 print(state.n, math.random()) wait(99)";
    let mut play = Play::new("wait(9)");
    play.change(text);
    play.run(0.5).fine();
    let saved = serde_json::to_string(&play.mind.save(0.5)).unwrap();
    let back = |saved: &str| {
        let saved: Saved = serde_json::from_str(saved).unwrap();
        let mut play = Play::new("wait(9)");
        play.mind = Mind::restore(saved, 0.);
        play.run(0.5).fine();
        assert_eq!((play.mind.version(), play.mind.versions().len()), (2, 2));
        play.lines()
    };
    let lines = back(&saved);
    assert!(lines[0].starts_with("2 "), "{lines:?}");
    assert_ne!(
        lines[0][2..],
        play.lines()[0][2..],
        "another life has other luck"
    );
    assert_eq!(lines, back(&saved));
}
#[test]
fn a_mind_without_a_script_leaves_the_body_to_the_game() {
    let mut mind = Mind::new(1);
    let none: [serde_json::Value; 0] = [];
    let t = mind.think::<_, _, Change>(0., &World::new().view(), &none);
    assert!(t.guard && t.orders.is_none() && t.failures.is_empty());
}
#[test]
fn a_view_from_the_game_cannot_break_it() {
    // A game that forgets a part of the view hears about it as a failure, not as a panic.
    let mut mind = Mind::new(1);
    mind.change(Draft::new("wait(9)").unwrap(), "", 0.);
    let none: [serde_json::Value; 0] = [];
    let t = mind.think::<_, _, Change>(0., &json!({}), &none);
    assert_eq!(t.failures[0].during, "view");
}
#[test]
fn the_author_sees_which_branch_waits() {
    let stuck = r#"while true do
  if state.never then
    go_to(place(9, 9))
  else
    print("near")
    wait(0.5)
  end
end"#;
    let mut play = Play::with(World::new(), stuck);
    assert!(play.mind.spent().is_empty());
    play.run(6.).fine();
    let spent = play.mind.spent();
    assert_eq!(spent.len(), 1, "{spent:?}");
    assert_eq!(
        (spent[0].line, spent[0].code.as_str()),
        (6, "5: print(\"near\")\n6: wait(0.5)")
    );
    assert!((5. ..=6.1).contains(&spent[0].seconds), "{spent:?}");

    // One wait behind both branches: each is told by the lines that ran, not by those above it.
    play.change(
        r#"while true do
  if view.time % 6 < 4 then
    face(place(9, 9))
    print("near")
  else
    print("far")
  end
  wait(0.5)
end"#,
    );
    play.run(12.).fine();
    let spent = play.mind.spent();
    let code: Vec<_> = spent.iter().map(|s| s.code.as_str()).collect();
    assert_eq!(
        code,
        [
            "3: face(place(9, 9))\n4: print(\"near\")\n8: wait(0.5)",
            "6: print(\"far\")\n8: wait(0.5)"
        ]
    );
    assert!(spent.iter().all(|s| s.line == 8), "{spent:?}");

    // A new text starts anew, and a verb that walks counts at the author's line.
    play.change("local far = place(400, 0)\ngo_to(far)");
    assert!(play.mind.spent().is_empty());
    play.run(3.).fine();
    let spent = play.mind.spent();
    assert_eq!((spent.len(), spent[0].line), (1, 2), "{spent:?}");
}
#[test]
fn no_line_is_lost_to_a_line_of_ours_with_the_same_number() {
    // Moved down line by line, the text meets every line number of our own Luau.
    let body = "while true do\nface(place(9, 9))\nprint(\"on\")\nwait(0.5)\nend";
    let ours = include_str!("../src/library.luau").lines().count();
    let ours = ours.max(include_str!("../src/prelude.luau").lines().count());
    let mut lost = vec![];
    for down in 0..=ours {
        let mut play = Play::with(World::new(), &format!("{}{body}", "\n".repeat(down)));
        play.run(3.).fine();
        let (a, b, c) = (down + 2, down + 3, down + 4);
        let whole = format!("{a}: face(place(9, 9))\n{b}: print(\"on\")\n{c}: wait(0.5)");
        let spent = play.mind.spent();
        if spent.len() != 1 || spent[0].code != whole {
            lost.push((down, spent));
        }
    }
    assert!(lost.is_empty(), "{} lost, first {:?}", lost.len(), lost[0]);
}
