//! Friends, party, and that nobody is marked in any other way.
mod common;
use common::*;

fn says(world: World, text: &str, lines: &[&str]) -> Play {
    let mut play = Play::with(world, &format!("{text}\nwait(99)"));
    play.run(2.).fine();
    assert_eq!(play.lines(), lines, "{text}");
    play
}
fn fails(text: &str, words: &[&str]) {
    let mut play = Play::new(text);
    play.run(1.5);
    let all: Vec<_> = play.failures.iter().map(|f| f.to_string()).collect();
    let good = all.iter().any(|f| words.iter().all(|w| f.contains(w)));
    assert!(good, "{text}: {all:?}");
}

#[test]
fn friends_are_known_at_once_and_after_a_new_script() {
    let mut play = says(
        World::new(),
        r#"local a = person("p1")
           print(a.friend, a.party, nearest("friend"), nearest("party"))
           print(befriend(a), a.friend, nearest("friend") == a)
           print(unfriend("p1"), a.friend)
           print(befriend("p2"), befriend("Somebody"))
           wait(1)
           print(person("p2").friend, a.friend, #view.friends)"#,
        &[
            "false false nil nil",
            "true true true",
            "true false",
            "true true",
            "true false 2",
        ],
    );
    assert_eq!(play.world.friends, ["p2", "Somebody"]);
    play.change("print(#all('friend')) wait(99)");
    play.run(1.).fine();
    assert_eq!(play.lines().last().unwrap(), "1");
}
#[test]
fn a_party_is_asked_for_and_joined() {
    let play = says(
        World::new(),
        "print(leave_party()) print(join('p1')) print(invite('p1')) print(invite('p1')) \
         print(invite('Nobody')) print(invite(nil)) print(invite(me))",
        &[
            "false no party",
            "false no invitation",
            "true",
            "false already invited",
            "false not in sight",
            "false no target",
            "false that is you",
        ],
    );
    assert_eq!(play.world.invited, ["p1"]);
    let mut world = World::new();
    world.invited_by = vec!["p2".into()];
    let event = serde_json::json!({"kind": "invited", "by": FRIEND});
    world.events.push(event);
    says(
        world,
        "on('invited', function(e) \
           print(e.by.name, view.invited_by[1], join(e.by)) wait(0.5) \
           print(e.by.party, nearest('party').name, view.party[1], invite(e.by)) \
           print(leave_party(), e.by.party) end)",
        &[
            "p2 p2 true",
            "true p2 p2 false already in your party",
            "true false",
        ],
    );
}
#[test]
fn nearest_takes_a_function() {
    says(
        World::new(),
        "local function far(p) return distance(p) > 6 end \
         print(nearest('person').name, nearest('person', 20, far).name, nearest('person', 7, far)) \
         print(#all('person'), #all('person', 7), #all('item', nil, function(i) return i.id == 'A03' end))",
        &["p2 p1 nil", "2 1 1"],
    );
    fails(
        "nearest('person', 5, 3)",
        &["third value of nearest", "function"],
    );
}
#[test]
fn events_and_danger_treat_everybody_the_same() {
    let text = "on('other_hurt', function(e) print('hurt', e.who.name, e.by.name) end) \
        on('other_down', function(e) print('down', e.who.name) end) \
        every(0.1, function() local d = danger(9) if d then state.saw = d.owner.name end end) \
        every(0.5, function() local f = nearest('fallen') state.fallen = f and f.name end)";
    for (friends, party) in [(vec![], vec![]), (vec!["p1".into()], vec!["p1".into()])] {
        let mut world = World::new();
        (world.fierce, world.friends, world.party) = (1., friends, party);
        let mut play = Play::with(world, &format!("{text}\nwait(99)"));
        play.run(2.).fine();
        assert_eq!(play.mind.state()["saw"], "p1");
        play.world.hurt(FOE, FRIEND, 1000.);
        play.run(1.).fine();
        assert_eq!(play.lines(), ["hurt p1 p2", "down p1"]);
        assert_eq!(play.mind.state()["fallen"], "p1");
    }
}
#[test]
fn only_a_practice_fight_has_an_opponent() {
    says(World::new(), "print(sparring())", &["nil"]);
    let mut world = World::new();
    world.sparring = Some(FOE);
    says(world, "print(sparring().name)", &["p1"]);
    // Out of sight there is nobody to aim at, as with `nearest`.
    let mut world = World::new();
    world.sparring = Some(FOE);
    world.bodies[FOE].at = p(50., 0.);
    says(world, "print(sparring())", &["nil"]);
}
#[test]
fn old_words_name_the_new_ones() {
    let new = "nearest(\"person\", 20, function(p) return state.fight[p.name] end)";
    fails("oppose('p1')", &["`oppose` is gone", new]);
    fails("forget('p1')", &["`forget` is gone", "unfriend(who)"]);
    fails("nearest('foe')", &[new, "sparring()"]);
    fails("nearest('ally')", &["\"friend\"", "\"party\""]);
    fails("all('stranger')", &["\"person\"", "not p.friend"]);
    for old in ["ally_hurt", "ally_down", "foe_down"] {
        let new = if old == "ally_hurt" {
            "`other_hurt`"
        } else {
            "`other_down`"
        };
        fails(&format!("on('{old}', print)"), &[old, new]);
    }
    for (who, old) in [
        ("nearest('person')", "kind"),
        ("nearest('person')", "team"),
        ("me", "team"),
        ("me", "kind"),
        ("view.wards[1]", "team"),
        ("view.wards[1]", "kind"),
    ] {
        fails(
            &format!("print({who}.{old})"),
            &[&format!("`{old}` is gone"), "party"],
        );
    }
    // An event still has its own name in `kind`, and the old words are free for others.
    let mut play = Play::new(
        "on('hurt', function(e) print(e.kind) end) function forget() return 7 end print(forget()) wait(9)",
    );
    play.world.hurt(ME, FOE, 1.);
    play.run(1.).fine();
    assert_eq!(play.lines(), ["7", "hurt"]);
}
