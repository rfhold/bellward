//! One test for each rule of guide/basics.md and guide/events.md.
mod common;
use common::*;

fn lines(text: &str, seconds: f64) -> Vec<String> {
    let mut play = Play::new(text);
    play.run(seconds).fine();
    play.lines()
}
fn hurt() -> serde_json::Value {
    serde_json::json!({"kind": "hurt", "by": FOE, "with": "bolt", "amount": 1.})
}

#[test]
fn the_design_example_runs() {
    let text = r#"
state.wins = state.wins or 0
on("hurt", function(e) foe = e.by end)
every(20, function() say("Quiet night.") end)
when(function() return me.health < 35 end, function()
  roll_away(foe)
  cast("mend", me, { hold = 1.5 })
end)
while true do
  foe = nearest("person")
  if foe then
    keep_distance(foe, 7)
    cast("bolt", foe, { runes = 2 })
  elseif me.runes.arcana < 5 then
    ask("out of runes")
    wait(30)
  end
  wait(0.1)
end"#;
    let mut play = Play::new(text);
    play.world.fierce = 1.5;
    play.world.runes["arcane"] = 0.into();
    play.run(1.);
    play.world.me().health = 40.;
    play.run(20.).fine();
    assert_eq!(play.world.bodies[FOE].ghost, Some("bound"));
    assert!(
        play.world.casts.iter().any(|c| c == "mend"),
        "{:?}",
        play.world.casts
    );
    assert!(play.world.done.iter().any(|o| matches!(o, Once::Roll(_))));
    assert_eq!(play.asks, ["out of runes"]);
    assert_eq!(play.world.said, [Word::Text("Quiet night.".into())]);
}
#[test]
fn wait_takes_its_time_and_zero_is_the_next_look() {
    let out = lines(
        "print(time()) wait(0.5) print(time()) wait(0) print(time()) wait(9)",
        2.,
    );
    assert_eq!(out, ["0", "0.5", "0.6"]);
}
#[test]
fn a_walk_waits_for_the_end_of_a_talk() {
    let mut play = Play::new("print(go_to(place(6, 0), { within = 3 }), me.talking) wait(99)");
    play.run(0.5);
    play.world.talking = Some("p2".into());
    play.run(6.);
    assert!(play.lines().is_empty(), "{:?}", play.lines());
    play.world.talking = None;
    play.run(3.).fine();
    assert_eq!(play.lines(), ["true nil"]);
    let mut play = Play::new("wait(1) print(me.talking) wait(99)");
    play.world.talking = Some("p2".into());
    play.run(2.).fine();
    assert_eq!(play.lines(), ["p2"]);
}
#[test]
fn every_begins_after_its_first_gap() {
    assert_eq!(
        lines("every(0.5, function() print(time()) end)", 1.7),
        ["0.5", "1", "1.5"]
    );
}
#[test]
fn when_fires_once_for_each_time_it_becomes_true() {
    let out = lines(
        "local n = 0
         when(function() return n > 2 and n < 6 or n > 8 end, function() print(n) end)
         while true do n += 1 wait(0.1) end",
        2.,
    );
    assert_eq!(out, ["3", "9"]);
}
#[test]
fn when_that_is_busy_fires_later_if_it_still_holds() {
    let mut play = Play::new(
        "when(function() return me.health < 50 end, function() print(time()) wait(1) end) wait(99)",
    );
    play.world.me().health = 40.;
    play.run(0.3);
    play.world.me().health = 90.;
    play.run(0.3);
    play.world.me().health = 40.;
    play.run(1.);
    assert_eq!(play.fine().lines(), ["0", "1.1"]);
}
#[test]
fn a_handler_interrupts_the_main_loop_which_goes_on_where_it_was() {
    let mut play = Play::new(
        r#"on("hurt", function() print("hurt") wait(1) print("over") end)
           print("a") wait(0.5) print("b") wait(1) print("c", time()) wait(99)"#,
    );
    play.run(0.2);
    play.world.events.push(hurt());
    play.run(3.).fine();
    // The time of a wait goes on meanwhile.
    assert_eq!(play.lines(), ["a", "hurt", "over", "b", "c 2.2"]);
}
#[test]
fn the_newest_handler_runs_and_the_older_one_waits_for_it() {
    let mut play = Play::new(
        r#"on("hurt", function() print("hurt") wait(0.2) print("hurt over") end)
           on("healed", function() print("healed") wait(0.5) print("healed over") end)
           wait(99)"#,
    );
    play.world.events.push(hurt());
    play.run(0.1);
    play.world
        .events
        .push(serde_json::json!({"kind": "healed", "by": 2, "amount": 1.}));
    play.run(2.).fine();
    assert_eq!(play.lines(), ["hurt", "healed", "healed over", "hurt over"]);
}
#[test]
fn a_busy_handler_gets_the_last_event_it_missed() {
    let mut play = Play::new(r#"on("hurt", function(e) print(e.amount) wait(0.5) end) wait(99)"#);
    for n in 1..5 {
        let mut e = hurt();
        e["amount"] = n.into();
        play.world.events.push(e);
    }
    play.run(2.).fine();
    assert_eq!(play.lines(), ["1", "4"]);
}
#[test]
fn a_verb_goes_on_unless_the_handler_needs_the_same_part() {
    let script = |verb: &str| {
        format!(
            r#"on("hurt", function() {verb} wait(1) end)
               print(cast("mend", me, {{ hold = 0.5 }})) wait(99)"#
        )
    };
    let after = |verb: &str| {
        let mut play = Play::new(&script(verb));
        play.run(0.2);
        play.world.events.push(hurt());
        play.run(4.).fine();
        play.lines()
    };
    assert_eq!(after("keep_distance(e, 5)"), ["true"]);
    assert_eq!(
        after("cast(\"bolt\", nearest(\"person\"))"),
        ["false interrupted"]
    );
}
#[test]
fn verbs_that_wait_say_whether_it_worked() {
    let out = lines(
        r#"print(cast("bolt", nil))
           print(cast("inferno", nearest("person")))
           print(go_to(place(2, 0)))
           print(go_to(place(200, 0), { within = 1 }))
           print(roll_away(nearest("person")))
           print(pick_up())
           print(give_up())
           wait(99)"#,
        20.,
    );
    let hope = [
        "false no target",
        "false no page",
        "true",
        "false took too long",
        "true",
        "true",
    ];
    assert_eq!(out[..6], hope);
    assert_eq!(out[6], "false you are alive");
}
#[test]
fn a_walk_without_a_way_ends_at_once() {
    let out = lines(
        r#"print(go_to(place(900, 0), { within = 60 }))
           print(time() < 1, me.height)
           print(go_to({ x = 3, y = 0, height = 6 }))
           print(go_to(place(3, 0)))
           wait(99)"#,
        20.,
    );
    let hope = ["false no way there", "true 0", "false no way there", "true"];
    assert_eq!(out, hope);
}
#[test]
fn a_walk_goes_to_the_storey_of_whom_or_what_it_is_for() {
    let walk = |text: &str| {
        let mut play = Play::new(text);
        play.run(0.2).fine();
        let Walk::To { near, height, .. } = play.world.orders.walk else {
            panic!()
        };
        (near, height)
    };
    assert_eq!(walk("go_to(place(5, 0))"), (0.5, None));
    assert_eq!(walk(r#"go_to(person("p1"))"#), (0.5, Some(0.)));
    assert_eq!(walk("go_to(view.items[1])"), (0.95, Some(0.8)));
    assert_eq!(walk("go_to(view.items[1], { near = 2 })"), (2., Some(0.8)));
}
#[test]
fn a_loop_of_verbs_that_fail_never_hangs() {
    let mut play = Play::new(r#"while true do cast("bolt", nil) end"#);
    play.run(5.).fine();
}
#[test]
fn what_lasts_stays_until_something_else_is_said() {
    let mut play = Play::new(r#"keep_distance(person("p1"), 4) wait(3) stop() wait(99)"#);
    play.run(2.9);
    let Walk::Around { who, .. } = play.world.orders.walk else {
        panic!()
    };
    assert_eq!(who, FOE);
    play.run(0.3).fine();
    assert_eq!(play.world.orders.walk, Walk::Stay);
    let far = play.world.bodies[ME].at.far(play.world.bodies[FOE].at);
    assert!((3.2..4.8).contains(&far), "{far}");
}
#[test]
fn a_new_script_begins_with_a_body_at_rest_and_the_old_state() {
    let mut play = Play::new(r#"state.n = 5 walk(place(1, 0)) block() wait(99)"#);
    play.run(1.);
    assert_ne!(play.world.orders.walk, Walk::Stay);
    play.change("print(state.n) wait(99)");
    play.run(0.2).fine();
    assert_eq!(play.lines(), ["5"]);
    assert_eq!(
        (play.world.orders.walk, play.world.orders.hands.clone()),
        (Walk::Stay, Hands::Free)
    );
}
#[test]
fn only_so_many_handlers() {
    let mut play = Play::new("while true do every(1, function() end) end");
    play.run(0.2);
    assert!(
        play.failures[0].message.contains("not into a loop"),
        "{}",
        play.failures[0]
    );
}
#[test]
fn the_same_seed_gives_the_same_orders() {
    let text = r#"while true do
        walk(place(math.random() - 0.5, math.random() - 0.5))
        if math.random() < 0.3 then cast("bolt", nearest("person")) end
        wait(math.random())
    end"#;
    let logs = [0, 1].map(|_| {
        let mut play = Play::new(text);
        play.world.fierce = 1.;
        play.run(30.).fine();
        play.log.clone()
    });
    assert!(logs[0].len() > 40);
    assert_eq!(logs[0], logs[1]);
}
