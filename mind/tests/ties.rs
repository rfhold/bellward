//! Who is ally, foe or stranger.
mod common;
use common::*;

fn kinds(play: &Play) -> Vec<String> {
    play.lines()
}
#[test]
fn a_choice_works_at_once_by_person_and_by_name() {
    let mut play = Play::with(
        World::calm(),
        r#"local a = nearest("stranger")
           print(a.name, a.kind, nearest("foe"))
           print(oppose(a), a.kind, nearest("foe") == a, nearest("stranger"))
           print(befriend("p1"), a.kind, #all("ally"))
           print(forget(a), a.kind)
           wait(1)
           print(a.kind, oppose("Somebody"))
           wait(99)"#,
    );
    play.run(3.).fine();
    assert_eq!(
        kinds(&play),
        [
            "p1 stranger nil",
            "true foe true nil",
            "true ally 2",
            "true stranger",
            "stranger true"
        ]
    );
    assert_eq!(play.world.ties["Somebody"], "foe");
    assert_eq!(play.world.ties.len(), 1);
}
#[test]
fn a_choice_goes_before_the_team_and_comes_back_with_the_view() {
    let mut play = Play::with(
        World::calm(),
        "local f = person('p2') print(f.kind) oppose(f) wait(1) print(f.kind) forget(f) \
         print(f.kind) wait(1) print(f.kind) oppose(f) wait(99)",
    );
    play.run(4.).fine();
    assert_eq!(kinds(&play), ["ally", "foe", "ally", "ally"]);
    // A new script finds what the old one chose.
    play.change("print(person('p2').kind) wait(99)");
    play.run(1.).fine();
    assert_eq!(kinds(&play).last().unwrap(), "foe");
}
#[test]
fn bad_choices_say_why() {
    let mut play = Play::with(
        World::calm(),
        "print(befriend(nil)) print(oppose(me)) print(oppose('p0')) print(forget('')) \
         print(oppose(string.rep('x', 99))) wait(99)",
    );
    play.run(1.).fine();
    assert_eq!(
        kinds(&play),
        [
            "false no target",
            "false that is you",
            "false that is you",
            "false no name",
            "false no such name"
        ]
    );
    assert!(play.world.ties.is_empty());
}
#[test]
fn events_and_danger_follow_the_kind() {
    let text = "on('foe_down', function(e) print('foe', e.who.name) end) \
        on('ally_down', function(e) print('ally', e.who.name) end) \
        every(0.1, function() local d = danger(9) if d then state.saw = d.owner.kind end end) \
        wait(99)";
    for (kind, line, saw) in [
        (None, None, "stranger"),
        (Some("foe"), Some("foe p1"), "foe"),
        (Some("ally"), Some("ally p1"), ""),
    ] {
        let mut world = World::calm();
        world.fierce = 1.;
        if let Some(kind) = kind {
            world.ties.insert("p1".into(), kind.into());
        }
        let mut play = Play::with(world, text);
        play.run(3.).fine();
        assert_eq!(play.mind.state()["saw"].as_str().unwrap_or(""), saw);
        play.world.hurt(FOE, FRIEND, 1000.);
        play.run(1.).fine();
        assert_eq!(play.lines(), Vec::from_iter(line));
    }
}
#[test]
fn the_fallen_are_all_but_foes() {
    let text =
        "every(0.5, function() local f = nearest('fallen') print(f and f.name) end) wait(99)";
    for (foe, found) in [(false, "p1"), (true, "nil")] {
        let world = if foe { World::new() } else { World::calm() };
        let mut play = Play::with(world, text);
        play.world.hurt(FOE, FRIEND, 1000.);
        play.run(1.).fine();
        assert_eq!(play.lines().last().unwrap(), found);
    }
}
