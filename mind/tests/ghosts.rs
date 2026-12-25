//! Dying: bound to the body, then free, then risen.
mod common;
use common::*;

fn killed(text: &str) -> Play {
    let mut play = Play::new(text);
    play.run(0.5);
    play.world.hurt(ME, FOE, 1000.);
    play
}
#[test]
fn a_script_sees_what_it_is_and_where_its_body_lies() {
    let mut play = Play::new(
        r#"print(me.ghost, me.body)
           on("died", function() print("died", me.ghost, me.body.x) end)
           on("risen", function(e) print("risen", e.by, me.ghost) end) wait(99)"#,
    );
    play.run(0.5);
    play.world.hurt(ME, FOE, 1000.);
    play.run(0.5);
    play.world.raise(ME, 50., Some("Anna"));
    play.run(0.5).fine();
    assert_eq!(play.lines(), ["nil nil", "died bound 0", "risen Anna nil"]);
}
#[test]
fn verbs_of_the_living_say_why_and_are_no_failure() {
    let mut play = killed(
        r#"on("died", function()
             print(cast("bolt", nearest("person")))
             print(strike(nearest("person")))
             print(block())
             print(cast_on_me("life"))
             print(pick_up())
             print(put_on("C02"))
             print(drink())
             print(roll_away(nearest("person")))
             print(can_cast("bolt"))
             print(go_to(place(1, 0)))
           end) wait(99)"#,
    );
    play.run(5.).fine();
    let lines = play.lines();
    assert!(
        lines[..9].iter().all(|l| l == "false you are a ghost"),
        "{lines:?}"
    );
    assert_eq!(lines[9], "true");
}
#[test]
fn a_cast_ends_when_its_caster_dies() {
    let mut play = Play::new(r#"print(cast("mend", me, { hold = 5 })) wait(99)"#);
    play.run(1.);
    play.world.hurt(ME, FOE, 1000.);
    play.run(0.5).fine();
    assert_eq!(play.lines(), ["false you are a ghost"]);
}
#[test]
fn giving_up_and_walking_back() {
    let mut play = killed(
        r#"on("died", function()
             print(rise())
             print(stay_bound())
             print(give_up(), me.ghost)
             print(give_up())
             print(stay_bound())
             print(rise(), me.ghost)
             print(rise())
           end)
           on("risen", function(e) print("risen", e.by) end) wait(99)"#,
    );
    play.run(20.).fine();
    let hope = [
        "false give up first",
        "true",
        "true free",
        "false you have already given up",
        "false you have already given up",
        "risen nil",
        "true nil",
        "false you are alive",
    ];
    assert_eq!(play.lines(), hope);
    assert!(play.world.bound);
    assert_eq!(play.world.bodies[ME].health, 40.);
}
#[test]
fn being_revived_ends_the_wish_to_give_up() {
    let mut play = killed(r#"on("died", function() print(give_up()) end) wait(99)"#);
    play.run(1.);
    play.world.raise(ME, 50., Some("Anna"));
    play.run(1.).fine();
    assert_eq!(play.lines(), ["false you were revived"]);
}
#[test]
fn others_show_whether_they_can_be_saved() {
    let mut play = Play::new(
        r#"while true do
             local f = nearest("fallen")
             print(person(2).ghost, f and f.id) wait(1)
           end"#,
    );
    play.run(0.5);
    play.world.hurt(FRIEND, FOE, 1000.);
    play.run(1.);
    play.world.bodies[FRIEND].ghost = Some("free");
    play.run(1.).fine();
    assert_eq!(play.lines(), ["nil nil", "bound 2", "free nil"]);
}
