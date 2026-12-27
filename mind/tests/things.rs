//! Drinking, changing and picking up: each verb says whether it worked.
mod common;
use common::*;

fn world(pack: &[&str], worn: &[&str]) -> World {
    let mut w = World::new();
    w.pack = pack.iter().map(|i| i.to_string()).collect();
    w.worn = worn.iter().map(|i| i.to_string()).collect();
    w
}
fn run(world: World, text: &str, seconds: f64) -> Play {
    let mut play = Play::with(world, &format!("{text}\nwait(999)"));
    play.run(seconds);
    play.fine();
    play
}
fn lines(world: World, text: &str) -> Vec<String> {
    run(world, text, 12.).lines()
}

#[test]
fn a_drink_is_one_potion_and_says_when_there_is_none() {
    let hurt = |pack: &[&str]| {
        let mut w = world(pack, &[]);
        w.bodies[ME].health = 40.;
        w
    };
    let left = "print(me.counts.T01 or 0, me.counts.T02 or 0)";
    let one = |w, verb: &str| lines(w, &format!("print({verb}) {left}"));
    let all = ["T01", "T01", "T02"];
    assert_eq!(one(hurt(&all), "drink()"), ["true", "1 1"]);
    assert_eq!(one(hurt(&all), "drink(\"T02\")"), ["true", "2 0"]);
    assert_eq!(one(world(&all, &[]), "drink()"), ["true", "2 0"]);
    assert_eq!(one(hurt(&["T02"]), "drink()"), ["true", "0 0"]);
    let none = "false you have none";
    assert_eq!(one(hurt(&[]), "drink()"), [none, "0 0"]);
    assert_eq!(one(hurt(&["T02"]), "drink(\"T01\")"), [none, "0 1"]);
    let whole = "false you are not hurt";
    assert_eq!(one(world(&["T01"], &[]), "drink()"), [whole, "1 0"]);
    assert_eq!(one(world(&all, &[]), "drink(\"T01\")"), [whole, "2 1"]);
    let not = one(hurt(&all), "drink(\"A03\")");
    assert_eq!(not, ["false that is no drink", "2 1"]);
}
#[test]
fn drink_removes_poison_first() {
    let mut w = world(&["T04", "T01", "T04"], &[]);
    w.bodies[ME].health = 55.;
    w.poisoned = 4.;
    let result = lines(
        w,
        r#"print(drink()) print(me.poisoned, me.counts.T01, me.counts.T04) print(drink("T04"))"#,
    );
    assert_eq!(result, ["true", "0 1 1", "false you are not poisoned"]);
}
#[test]
fn a_drink_for_a_long_way_is_taken_once_at_a_time() {
    let left = "print(me.counts.T02 or 0, me.counts.T03 or 0, me.enduring)";
    let text = |verbs: &str| format!("{verbs} {left}");
    let mut weary = world(&["T02", "T03"], &[]);
    weary.stamina = 20.;
    let both = lines(weary, &text("print(drink()) print(drink())"));
    assert_eq!(both, ["true", "true", "0 0 180"]);
    let fresh = || world(&["T02", "T03", "T03"], &[]);
    let twice = lines(
        fresh(),
        &text("print(drink()) print(drink()) print(drink())"),
    );
    assert_eq!(twice, ["true", "true", "false one is at work", "0 1 180"]);
    let chosen = lines(fresh(), &text("drink(\"T03\") print(drink(\"T03\"))"));
    assert_eq!(chosen, ["true", "1 0 180"]);
}
#[test]
fn putting_on_and_taking_off_is_checked() {
    let text = r#"print(put_on("C02"), #me.pack, me.worn[1])
        print(put_on("C02"))
        print(put_on("Y01"))
        print(take_off("C02"), #me.pack, #me.worn)
        print(take_off("C02"))
        print(take_off("A07"))"#;
    let hope = [
        "true 1 C02",
        "false not in the pack",
        "false it cannot be worn, or not while you swim",
        "true 2 0",
        "false you do not wear that",
        "false you do not wear that",
    ];
    assert_eq!(lines(world(&["C02", "Y01"], &[]), text), hope);
    let full = lines(world(&["Y01"; 28], &["A03"]), "print(take_off(\"A03\"))");
    assert_eq!(full, ["false the pack is full"]);
    let mut w = world(&[], &[]);
    w.belt.insert("pickaxe".into(), serde_json::json!("I02"));
    let off = lines(w, "print(take_off(\"I02\"), me.belt.pickaxe, me.pack[1])");
    assert_eq!(off, ["true nil I02"]);
}
#[test]
fn a_page_goes_from_the_pack_into_the_book() {
    let text = r#"print(put_page("X05"), #me.pages) print(put_page("X04"), #me.pages)
        print(put_page("X04")) print(put_page("A03"))"#;
    let hope = [
        "true 3",
        "false 3",
        "false no book with room in your hand",
        "false that is no page",
    ];
    assert_eq!(lines(world(&["X05", "X04"], &[]), text), hope);
}
#[test]
fn picking_up_tells_what_it_replaced() {
    let text = "local ok, left = pick_up(\"A03\") print(ok, left and table.concat(left, \" \"))";
    assert_eq!(lines(world(&[], &[]), text), ["true nil"]);
    assert_eq!(lines(world(&[], &["A05", "C02"]), text), ["true A05"]);
}
#[test]
fn what_somebody_else_takes_is_not_mine() {
    let mut play = Play::with(
        world(&[], &[]),
        "print(pick_up(\"A03\")) print(time() < 3) wait(999)",
    );
    play.run(0.3);
    play.world.items.clear();
    play.run(4.);
    play.fine();
    assert_eq!(play.lines(), ["false not in view", "true"]);
}
#[test]
fn a_drink_in_an_event_breaks_off_no_walk() {
    let mut w = world(&["T01"], &[]);
    w.bodies[ME].health = 50.;
    let text = r#"on("hurt", function() print("drink", drink()) end)
        print("sword", pick_up("A03"))
        print("walk", go_to(place(9, 3)))
        wait(999)"#;
    let mut play = Play::with(w, text);
    play.run(0.2);
    play.world.hurt(ME, FOE, 5.);
    play.run(8.);
    play.fine();
    assert_eq!(play.lines(), ["drink true", "sword true", "walk true"]);
}
