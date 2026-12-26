//! What an author reads has to be enough to repair the script.
mod common;
use bellward_mind::{Draft, Failure};
use common::*;

fn fails(text: &str) -> Failure {
    let mut play = Play::new(text);
    play.run(1.);
    assert!(!play.failures.is_empty(), "{text}");
    play.failures.remove(0)
}
/// Text, line, and what the whole report has to say.
fn says(text: &str, line: u32, words: &[&str]) {
    reads(&fails(text), line, words);
}
fn reads(f: &Failure, line: u32, words: &[&str]) {
    let all = f.to_string();
    println!("{all}\n");
    assert_eq!(f.line, Some(line), "{all}");
    for w in words {
        assert!(all.contains(w), "`{w}` is missing in:\n{all}");
    }
    assert!(
        !all.contains("prelude") && !all.contains("library") && !all.contains("0x"),
        "{all}"
    );
}
#[test]
fn a_misspelled_verb() {
    says(
        "wait(0)\nkeep_distanse(nearest('person'), 5)",
        2,
        &["Did you mean `keep_distance`?"],
    );
    says("print(string.fnd('a', 'a'))", 1, &["Did you mean `find`?"]);
    says(
        "local mode = 1\nmaxx = 3\nprint(mxx + 1)",
        3,
        &["Did you mean `maxx`?"],
    );
}
#[test]
fn a_misspelled_field() {
    says(
        "print(me.helth)",
        1,
        &["`helth` is not a field of me", "Did you mean `health`?"],
    );
    says(
        "local foe = nearest('person')\nprint(foe.facin)",
        2,
        &["Did you mean `facing`?"],
    );
    says("print(me.runes.fir)", 1, &["Did you mean `fire`?"]);
    says("print(view.other)", 1, &["Did you mean `others`?"]);
    says("print(me.belt.pikaxe)", 1, &["Did you mean `pickaxe`?"]);
    says(
        "print(me.skills.minning.level)",
        1,
        &["Did you mean `mining`?"],
    );
}
#[test]
fn misspelled_names_in_quotes() {
    says(
        "cast('blot', nearest('person'))",
        1,
        &["Did you mean `bolt`?"],
    );
    says("nearest('persn')", 1, &["Did you mean `person`?"]);
    says(
        "on('hrt', print)",
        1,
        &["Did you mean `hurt`?", "cast_at_me"],
    );
    says(
        "cast('bolt', nearest('person'), { rune = 2 })",
        1,
        &["Did you mean `runes`?"],
    );
}
#[test]
fn a_person_that_is_nil() {
    let text = "local foe = nearest('person', 1)\nprint(1)\nprint(foe.at.x)";
    says(
        text,
        3,
        &["`foe` is nil here", "if foe then", "> print(foe.at.x)"],
    );
}
#[test]
fn a_loop_without_wait() {
    // On a busy computer the time can be over before the loop has begun.
    let text = "local n = 0\nwhile true do\n  n += 1\nend";
    let f = (0..60).map(|_| fails(text)).find(|f| f.line == Some(3));
    let f = f.expect("the loop is stopped in its line");
    reads(&f, 3, &["without a `wait`", "wait(0.1)"]);
}
#[test]
fn values_of_the_wrong_kind() {
    says(
        "cast('bolt', 5)",
        1,
        &["needs a person or a place", "got 5"],
    );
    says(
        "keep_distance(nearest('person'), 'far')",
        1,
        &["needs a distance in metres, got \"far\""],
    );
    says(
        "cast('bolt', nearest('person'), { runes = 9 })",
        1,
        &["is 1, 2 or 3, got 9"],
    );
    says(
        "cast('bolt', { runes = 2 })",
        1,
        &["The second value of cast is the target"],
    );
    says(
        "wait('long')",
        1,
        &["wait needs seconds as a number, got a string"],
    );
    says("go_to(place(0 / 0, 1))", 1, &["place needs two numbers"]);
    says(
        "every(3, say('x'))",
        1,
        &["needs a function as its last value"],
    );
    says(
        "when(me.health < 3, print)",
        1,
        &["needs a function as its first value"],
    );
    says(
        "print(me.health + nil)",
        1,
        &["One of the values on this line is nil"],
    );
    says("task.wait(1)", 1, &["There are no coroutines"]);
    says("me.health = 5", 1, &["cannot be changed"]);
    says("cast = 5", 1, &["`cast` is built in"]);
    says(
        "when(function() wait(1) end, print) wait(9)",
        1,
        &["cannot wait"],
    );
    says(
        "table.sort({ 1, 2 }, function() wait(1) end)",
        1,
        &["cannot be used inside"],
    );
    says(
        "local t = {}\nlocal function f() t.f() end\nt.f = f\nf()",
        2,
        &["itself"],
    );
}
#[test]
fn the_trace_holds_the_lines_of_the_author() {
    let f = fails("local function hunt(foe)\n  cast('nothing', foe)\nend\n\nhunt(nil)");
    assert_eq!(
        f.trace,
        ["line 2 in hunt: cast('nothing', foe)", "line 5: hunt(nil)"]
    );
    assert_eq!((f.during.as_str(), f.version, f.count), ("main loop", 1, 1));
    assert_eq!(f.code.as_deref(), Some("cast('nothing', foe)"));
    assert_eq!(f.view["me"]["health"], 100.);
}
#[test]
fn the_record_holds_the_last_orders() {
    let mut play = Play::new("walk(place(1, 0)) wait(0.5) error('over')");
    play.run(1.);
    let f = &play.failures[0];
    assert_eq!(
        (f.message.as_str(), f.orders["walk"]["way"]["x"].as_f64()),
        ("over", Some(1.))
    );
}
#[test]
fn an_error_in_a_handler_ends_that_call_only() {
    let mut play = Play::new(
        "every(0.5, function() print('a') local x = nil + 1 end)\nwhile true do print('m') wait(1) end",
    );
    play.run(2.4);
    assert!(!play.guard);
    assert_eq!(play.failures.len(), 1);
    assert_eq!(play.failures[0].during, "every 0.5");
    assert_eq!(play.failures[0].restart, None);
    let known: Vec<_> = play.mind.failures().map(|f| f.count).collect();
    assert_eq!(known, [4]);
    assert_eq!(play.lines(), ["m", "a", "a", "m", "a", "a", "m"]);
}
#[test]
fn the_pause_grows_and_the_author_wakes_once() {
    let mut play = Play::new("state.n = (state.n or 0) + 1 print(time()) wait(0.1) error('no')");
    play.run(95.);
    let times: Vec<f64> = play
        .lines()
        .iter()
        .map(|l| l.parse::<f64>().unwrap().floor())
        .collect();
    assert_eq!(times, [0., 1., 3., 7., 15., 31., 61., 91.]);
    assert_eq!(
        (play.failures.len(), play.mind.state()["n"].as_f64()),
        (1, Some(8.))
    );
    assert!(play.guard);
    // A new version wakes again.
    play.change("wait(0.1) error('no')");
    play.run(0.5);
    assert_eq!(
        (
            play.failures.len(),
            play.failures[1].version,
            play.failures[1].restart
        ),
        (2, 2, Some(1.))
    );
}
#[test]
fn after_a_calm_minute_the_pause_is_short_again() {
    let mut play = Play::new(
        "state.n = (state.n or 0) + 1 print(time()) if state.n > 4 then wait(70) end error('no')",
    );
    play.run(100.);
    let last: f64 = play.lines()[5].parse().unwrap();
    assert!((86. ..87.).contains(&last), "{last}");
}
#[test]
fn a_script_that_ends_says_so() {
    let mut play = Play::new("say('hello')");
    play.run(1.);
    assert!(play.guard && play.failures[0].message.contains("reached its end"));
    assert_eq!(play.world.said.len(), 1);
    let mut play = Play::new("on('hurt', print)");
    play.run(1.).fine();
    assert!(!play.guard);
}
#[test]
fn a_text_that_does_not_compile_is_explained() {
    for (text, line, word) in [
        ("print(1)\nif me.health != 3 then end", 2, "`~=`"),
        ("while true do\n  wait(1)\n", 3, "needs its own `end`"),
        ("local a = 1\nif a = 1 then end", 2, "write `==`"),
        ("if a && b then end", 1, "`and`"),
        ("// hello", 1, "`--`"),
        ("if a then\nelse if b then\nend", 3, "end"),
    ] {
        let p = Draft::new(text).unwrap_err();
        println!("{p}\n");
        assert_eq!(p.line, Some(line), "{p}");
        assert!(p.to_string().contains(word), "{p}");
    }
}
#[test]
fn tables_and_people_print_what_they_hold() {
    let mut play = Play::new(
        r#"print({ 1, 2, a = { b = true } }, person("p1"), me.at, 1 / 3)
           print(tostring(person("p1")), string.format("%s", me)) wait(9)"#,
    );
    play.run(0.1).fine();
    assert_eq!(
        play.lines(),
        [
            "{ 1, 2, a = { b = true } } p1 at (9, 0) (0, 0) 0.3333",
            "p1 at (9, 0) me at (0, 0)"
        ]
    );
}
