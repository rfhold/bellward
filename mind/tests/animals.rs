//! Animals are seen, walked to and aimed at like persons, but they are none.
mod common;
use common::*;
use serde_json::json;

const SHEEP: usize = 40;
fn meadow() -> World {
    let mut world = World::new();
    world.animals = vec![
        (SHEEP, "sheep", p(0., 4.), 1.),
        (SHEEP + 1, "sheep", p(0., 7.), 0.4),
        (SHEEP + 2, "stag", p(3., 0.), 0.),
    ];
    world
}
fn says(world: World, text: &str, lines: &[&str]) -> Play {
    let mut play = Play::with(world, &format!("{text}\nwait(99)"));
    play.run(2.).fine();
    assert_eq!(play.lines(), lines, "{text}");
    play
}

#[test]
fn they_have_a_list_of_their_own() {
    says(
        meadow(),
        r#"local a = nearest("animal")
           print(a.kind, a.at, a.distance, a.health, a.doing, a.seen, a.down)
           print(#all("animal"), #view.animals, view.animals[3].kind, view.animals[3].down)
           print(#view.others, #all("person"), nearest("person").animal, #all("fallen"))
           print(person(a.id), a == view.animals[1], distance(a))
           print(#all("animal", 5), nearest("animal", 99, function(b) return b.health < 1 end).id)
           print(a)"#,
        &[
            "sheep (0, 4) 4 1 eating true false",
            "2 3 stag true",
            "2 2 false 0",
            "nil true 4",
            "1 41",
            "sheep at (0, 4)",
        ],
    );
}
#[test]
fn verbs_take_them_but_nobody_makes_friends_with_a_sheep() {
    let play = says(
        meadow(),
        r#"local a = nearest("animal")
           print(befriend(a)) print(invite(a)) print(a.friend, a.party, a.name == "")
           print(follow(a, 3), face(a))
           print(go_to(a, { near = 2, within = 5 }))"#,
        &[
            "false that is an animal",
            "false that is an animal",
            "false false true",
            "true true",
            "true",
        ],
    );
    assert!(play.world.friends.is_empty() && play.world.invited.is_empty());
    let text = "strike(nearest('animal')) wait(99)";
    let mut play = Play::with(meadow(), text);
    play.run(0.1).fine();
    let Hands::Strike { at, .. } = &play.world.orders.hands else {
        panic!("{:?}", play.world.orders.hands);
    };
    assert_eq!(*at, Target::Who(SHEEP));
}
#[test]
fn whoever_is_butted_learns_by_what() {
    let mut world = meadow();
    world.known = vec![json!({"id": 50, "name": "", "animal": "stag"})];
    let text = r#"on("hurt", function(e)
               local by = e.by
               print(by.animal and by.kind, by.seen, by.name == "", by.friend, by.weapons, e.amount)
           end)
           wait(99)"#;
    let mut play = Play::with(world, text);
    play.run(0.5);
    for by in [50, SHEEP, FOE] {
        let hurt = json!({"kind": "hurt", "by": by, "with": "butt", "amount": 14.});
        play.world.events.push(hurt);
        play.run(0.5).fine();
    }
    let lines = play.lines();
    assert_eq!(lines[0], "stag false true false nil 14");
    assert_eq!(lines[1], "sheep true true false nil 14");
    assert!(lines[2].starts_with("false true false false"), "{lines:?}");
}
#[test]
fn a_wrong_field_is_named() {
    let mut play = Play::with(meadow(), "print(nearest('animal').kindd)");
    play.run(1.);
    let said = play.failures[0].to_string();
    assert!(
        said.contains("`kindd` is not a field of an animal"),
        "{said}"
    );
    assert!(said.contains("`kind`"), "{said}");
}
