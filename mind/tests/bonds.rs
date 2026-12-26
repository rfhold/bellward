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

#[test]
fn what_i_do_myself_is_told_apart_without_a_failure() {
    let mut world = World::new();
    (world.friends, world.party) = (vec!["p1".into()], vec!["p1".into()]);
    let text = "print(#me.party, me.party[1], me.friends[1], #view.party) \
        on('other_hurt', function(e) \
          if e.by.animal or e.by.party or e.by.friend then print('not', e.by == me) else print('by', e.by.name) end end)";
    let mut play = says(world, text, &["1 p1 p1 1"]);
    play.world.hurt(FOE, ME, 5.);
    play.run(1.).fine();
    play.world.hurt(FOE, FRIEND, 5.);
    play.run(1.).fine();
    assert_eq!(play.lines()[1..], ["not true", "by p2"]);
}
#[test]
fn a_spell_is_safe_if_nobody_of_mine_is_in_the_way() {
    // I stand at 0, 0, p1 at 9, 0 and p2 at -5, 0.
    let text = r#"print(safe("bolt", person("p2")))
        print(safe("bolt", place(12, 0)))
        print(safe("bolt", place(9, 6)), safe("bolt", place(9, 1)))
        print(safe("strike", place(6, 0)), safe("strike", place(7, 0)), safe("strike", place(-9, 0)))
        print(safe("strike", place(12, 0)))
        print(safe("inferno", place(9, 2.5)))
        print(safe("beam", person("p1")), safe("dome"), safe("heal", place(12, 0)))
        print(safe("nova"), safe("bolt"))"#;
    let lines = [
        "true",
        "false p1",
        "true false p1",
        "true false true",
        "true",
        "false p1",
        "true true true",
        "true false no target",
    ];
    for in_party in [true, false] {
        let mut world = World::new();
        let mine = vec!["p1".to_string()];
        (world.friends, world.party) = if in_party {
            (vec![], mine)
        } else {
            (mine, vec![])
        };
        says(world, text, &lines);
    }
    let mut world = World::new();
    world.friends = vec!["p1".into()];
    world.bodies[1].at = p(3., 0.);
    says(
        world,
        r#"print(safe("nova"), safe("burst"))"#,
        &["false false p1"],
    );
    says(
        World::new(),
        r#"print(safe("bolt", place(12, 0)))"#,
        &["true"],
    );
    fails(r#"safe("bold", me)"#, &["There is no spell", "bolt"]);
}

/// When somebody leaves the world, another one can get the number. A script that still holds the
/// first one must not take the second for it.
#[test]
fn a_number_that_goes_to_somebody_else_is_another_person() {
    let mut play = Play::new(
        r#"local a = person("p1")
           print(a, a.seen)
           wait(1)
           local b = person("Nia")
           print(a.name, a.seen, b.name, b.seen, a == b, a.id == b.id, person("p1"))
           print(all("person", 20)[2] == b)
           print(follow(a))
           face(a)
           wait(99)"#,
    );
    play.run(0.5).fine();
    play.world.renamed = Some((1, "Nia"));
    play.world.bodies[1].at = p(3., 7.);
    play.run(1.).fine();
    let lines = play.lines();
    assert_eq!(lines[1], "p1 false Nia true false true nil");
    assert_eq!(lines[2], "true");
    assert_eq!(lines[3], "false no target");
    // It looks at the place where the first one was, not at the second one.
    let last = play.log.last().unwrap();
    assert!(last.contains("place"), "{last}");
}
/// No look tells of the second one while they are out of sight, but the game knows it.
#[test]
fn a_number_given_away_out_of_sight_is_nobody() {
    let mut play = Play::new(
        r#"local a = person("p1")
           follow(a)
           wait(1)
           while true do
             print(a.name, a.seen, person("p1"), follow(a), flee(a), circle(a, 4),
               keep_distance(a, 4), call_out("attack", a))
             face(a)
             wait(1)
           end"#,
    );
    play.run(0.5).fine();
    play.world.renamed = Some((1, "Nia"));
    play.world.bodies[1].at = p(40., 0.);
    play.mind.forget(1);
    let said = play.log.len();
    play.run(2.).fine();
    let nothing = "false false false false false no target";
    let lines = play.lines();
    assert_eq!(lines, vec![format!("p1 false nil {nothing}"); 2]);
    // And once they are here they are somebody else.
    play.world.bodies[1].at = p(5., 0.);
    play.run(1.).fine();
    assert_eq!(play.lines().last().unwrap(), &lines[0]);
    let orders = play.log[said..].join(" ");
    assert!(
        !orders.contains("who") && orders.contains("place"),
        "{orders}"
    );
}
/// Friends are kept by name, also those who left the world.
#[test]
fn whoever_left_can_still_be_a_friend() {
    let mut play = Play::new(
        r#"local a = person("p1")
           wait(1)
           print(befriend(a), unfriend(a), invite(a), join(a))
           wait(9)"#,
    );
    play.run(0.5).fine();
    play.world.bodies[1].at = p(40., 0.);
    play.mind.forget(1);
    play.run(1.).fine();
    assert_eq!(play.lines(), ["true true false false no invitation"]);
}
/// Whoever comes back into the world has another number than before.
#[test]
fn a_name_finds_whoever_came_back() {
    let mut play = Play::new(
        r#"local a = person("p1")
           wait(1)
           print(person("p1").id, person("p1") == a)
           wait(9)"#,
    );
    play.run(0.5).fine();
    play.world.bodies[1].at = p(40., 0.);
    play.world.renamed = Some((2, "p1"));
    play.mind.forget(2);
    play.run(0.2).fine();
    // And out of sight again, like the first one.
    play.world.bodies[2].at = p(40., 0.);
    play.run(1.).fine();
    assert_eq!(play.lines(), ["2 false"]);
}
/// Only the last hundred are remembered, but a script may keep somebody for longer.
#[test]
fn whoever_a_script_keeps_comes_back_as_the_same_person() {
    let mut play = Play::new(
        r#"local a = person("p1")
           while true do
             wait(1)
             print(a.seen, follow(a), person("p1") == a)
           end"#,
    );
    play.run(0.5).fine();
    let other = play.world.bodies[2].clone();
    play.world.bodies[1].at = p(40., 0.);
    play.world.bodies.extend(vec![other; 110]);
    play.run(1.).fine();
    play.world.bodies.truncate(3);
    play.world.bodies[1].at = p(9., 0.);
    play.run(1.).fine();
    assert_eq!(play.lines(), ["false false false", "true true true"]);
    // Unless another one has got the number in the meantime.
    play.world.bodies[1].at = p(40., 0.);
    let other = play.world.bodies[2].clone();
    play.world.bodies.extend(vec![other; 110]);
    play.run(0.5).fine();
    play.world.bodies.truncate(3);
    play.world.renamed = Some((1, "Nia"));
    play.world.bodies[1].at = p(9., 0.);
    play.run(1.).fine();
    assert_eq!(play.lines().last().unwrap(), "false false false");
}
