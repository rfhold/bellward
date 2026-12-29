//! Every block of the handbook runs.
mod common;
use bellward_mind::{TOPICS, guide};
use common::*;

/// Heading, words behind `lua`, text.
fn blocks(topic: &str) -> Vec<(String, String, String)> {
    let mut found = vec![];
    let mut heading = String::new();
    let mut open: Option<(String, String)> = None;
    for line in guide(topic).unwrap().lines() {
        if let Some((words, text)) = &mut open {
            if line == "```" {
                found.push((heading.clone(), words.clone(), text.clone()));
                open = None;
            } else {
                text.push_str(line);
                text.push('\n');
            }
        } else if let Some(words) = line.strip_prefix("```") {
            let words = words.strip_prefix("lua").expect("only Luau in the guide");
            open = Some((words.trim().into(), String::new()));
        } else if let Some(h) = line.strip_prefix('#') {
            heading = h.trim_start_matches('#').trim().into();
        }
    }
    assert!(open.is_none());
    found
}
#[test]
fn every_block_does_what_the_guide_says() {
    let mut count = 0;
    for (topic, _) in TOPICS {
        for (heading, words, text) in blocks(topic) {
            count += 1;
            let mut world = World::new();
            world.fierce = 2.;
            let mut play = Play::with(world, &text);
            play.run(3.);
            play.world.hurt(FRIEND, FOE, 1000.);
            play.run(5.);
            if topic != "examples" {
                play.world.hurt(ME, FOE, 1000.);
            }
            play.run(40.);
            // A few lines shown alone may end.
            play.failures
                .retain(|f| !f.message.contains("reached its end"));
            match words.strip_prefix("fails: ") {
                Some(hope) => {
                    let said: Vec<_> = play.failures.iter().map(|f| f.to_string()).collect();
                    assert!(
                        said.iter().any(|s| s.contains(hope)),
                        "{topic}, {heading}: {said:?}"
                    );
                }
                None => {
                    assert!(words.is_empty());
                    assert!(
                        play.failures.is_empty(),
                        "{topic}, {heading}: {}",
                        play.failures[0]
                    );
                }
            }
        }
    }
    assert_eq!(count, 40);
}
#[test]
fn practice_stops_when_sparring_ends() {
    let mut world = World::new();
    world.sparring = Some(FOE);
    let mut play = example("Spar at sword range", world);
    play.run(4.).fine();
    assert!(play.world.casts.iter().any(|c| c == "sword"));
    play.world.sparring = None;
    play.run(0.5).fine();
    assert_eq!(play.world.orders.walk, Walk::Stay);
    assert_eq!(play.world.orders.hands, Hands::Free);
    assert_eq!(play.world.orders.face, Target::Ahead);
}
fn example(heading: &str, world: World) -> Play {
    let found = blocks("examples").into_iter().find(|b| b.0 == heading);
    Play::with(world, &found.expect(heading).2)
}
#[test]
fn the_chosen_one_is_beaten_with_and_without_runes() {
    for runes in [60, 5] {
        let mut world = World::new();
        world.runes["fire"] = runes.into();
        world.bodies[ME].at = p(-4., 0.);
        let chosen = blocks("examples").into_iter();
        let chosen = chosen.filter(|b| b.0 == "Choose whom you fight and whom you help");
        let text = chosen
            .last()
            .unwrap()
            .2
            .replace("THEIR NAME", &format!("p{FOE}"));
        let mut play = Play::with(world, &text);
        play.run(40.).fine();
        assert_eq!(play.world.bodies[FOE].ghost, Some("bound"), "{runes}");
        assert!(play.world.casts.iter().any(|c| c == "bolt"));
        assert_eq!(play.world.casts.iter().any(|c| c == "sword"), runes == 5);
    }
}
#[test]
fn the_dodger_rolls_and_is_hurt_less() {
    let hurt = |text: Option<&str>| {
        let mut world = World::new();
        world.fierce = 4.;
        let mut play = match text {
            Some(t) => Play::with(world, t),
            None => example("Dodge and mend", world),
        };
        let mut sum = 0.;
        for _ in 0..200 {
            let before = play.world.bodies[ME].health;
            play.run(0.1).fine();
            sum += (before - play.world.bodies[ME].health).max(0.);
        }
        (
            sum,
            play.world
                .done
                .iter()
                .filter(|o| matches!(o, Once::Roll(_)))
                .count(),
        )
    };
    let (still, dodging) = (hurt(Some("wait(99)")), hurt(None));
    assert!(
        dodging.1 >= 1 && dodging.0 < still.0,
        "{still:?} {dodging:?}"
    );
}
#[test]
fn the_healer_raises_the_bound_and_leaves_the_free() {
    let mut play = example("Raise the fallen", World::new());
    play.run(1.);
    play.world.hurt(FRIEND, FOE, 1000.);
    // The ghost has drifted as far as it can.
    play.world.bodies[FRIEND].at = p(-5., 3.);
    play.run(10.).fine();
    assert_eq!(play.world.bodies[FRIEND].ghost, None);
    assert_eq!(play.lines(), ["revive: true nil"]);
    assert_eq!(play.world.said, [Word::Coming(FRIEND)]);

    let mut play = example("Raise the fallen", World::new());
    play.world.hurt(FRIEND, FOE, 1000.);
    play.world.bodies[FRIEND].ghost = Some("free");
    play.run(10.).fine();
    assert!(play.world.casts.is_empty() && play.world.said.is_empty());
}
#[test]
fn the_dead_give_up_and_come_back() {
    let found = blocks("verbs").into_iter().find(|b| b.0 == "Dying");
    let text = found.unwrap().2;
    let mut play = Play::new(&text);
    play.run(2.);
    play.world.hurt(ME, FOE, 1000.);
    play.run(15.);
    assert_eq!(play.world.bodies[ME].ghost, Some("bound"));
    play.run(20.);
    assert_eq!(play.world.bodies[ME].ghost, None);
}
#[test]
fn the_gatherer_carries_things() {
    let mut play = example("Pick things up", World::new());
    play.run(20.).fine();
    assert_eq!((play.world.items.len(), play.world.pack.len()), (0, 4));
    assert_eq!(play.mind.state()["found"], 2);
}
#[test]
fn the_worker_works_what_it_can_and_goes_on_after_a_blow() {
    let mut world = World::new();
    world.level = 10;
    let mut play = example("Gather with tools", world);
    for _ in 0..100 {
        if !play.world.working {
            play.run(0.1).fine();
        }
    }
    assert!(play.world.working);
    play.world.hurt(ME, FOE, 5.);
    play.run(20.).fine();
    assert!(play.world.spots.iter().all(|s| !s.ripe));
    for id in ["Z05", "Y01"] {
        assert!(play.world.pack.iter().any(|i| i == id), "{id}");
    }
    assert_eq!(play.world.belt["pickaxe"], "I02");
}
#[test]
fn only_who_hits_is_hit_back() {
    let mut play = example("Defend yourself", World::new());
    play.run(10.).fine();
    assert!(play.world.casts.is_empty());
    play.world.bodies[ME].at = p(0., 0.);
    play.world.hurt(ME, FOE, 5.);
    play.run(1.).fine();
    assert_eq!(
        play.mind.state()["hit_me"],
        serde_json::json!({ "p1": true })
    );
    play.run(30.).fine();
    assert_eq!(play.world.bodies[FOE].ghost, Some("bound"));
    assert_eq!(play.world.bodies[FRIEND].health, 100.);
    assert_eq!(play.mind.state()["hit_me"], serde_json::json!({}));
}
#[test]
fn a_script_alone_decides_whom_it_fights_and_helps() {
    let found = blocks("examples").into_iter();
    let text = found.map(|b| b.2).find(|t| t.contains("ANOTHER NAME"));
    // A friend on the list is fought, and somebody who is none is healed.
    let text = text.unwrap().replace("THEIR NAME", "p2");
    let mut play = Play::with(World::new(), &text.replace("ANOTHER NAME", "p1"));
    play.world.friends = vec!["p2".into()];
    play.world.bodies[FOE].health = 50.;
    play.run(3.).fine();
    assert_eq!(play.world.casts[0], "heal");
    play.world.bodies[FOE].health = 100.;
    play.run(30.).fine();
    assert_eq!(play.world.bodies[FRIEND].ghost, Some("bound"));
    assert_eq!(play.world.bodies[FOE].health, 100.);
    // Those on neither list are left alone, except in a practice fight.
    for (sparring, casts) in [(None, false), (Some(FOE), true)] {
        let mut world = World::new();
        world.sparring = sparring;
        let mut play = Play::with(world, &text);
        play.world.bodies[FRIEND].at = p(-50., 0.);
        play.run(20.).fine();
        assert_eq!(!play.world.casts.is_empty(), casts);
    }
}
#[test]
fn the_author_hears_once_of_company_and_nobody_is_hurt() {
    let mut play = example("Look for people and keep company", World::new());
    play.run(60.).fine();
    let mut asks = play.asks.clone();
    assert!((1..=2).contains(&asks.len()), "{asks:?}");
    asks.dedup();
    assert_eq!(asks.len(), play.asks.len(), "{asks:?}");
    // Talking is left to the author.
    assert!(play.world.said.is_empty(), "{:?}", play.world.said);
    assert!(play.world.casts.is_empty());
}
#[test]
fn everybody_is_asked_once_into_the_party() {
    let mut play = example("Go with a party", World::new());
    play.run(60.).fine();
    let mut asked = play.world.invited.clone();
    asked.sort();
    assert_eq!(asked, ["p1", "p2"]);
    let mut play = example("Go with a party", World::new());
    play.world.invited_by = vec!["p2".into()];
    play.world
        .events
        .push(serde_json::json!({"kind": "invited", "by": FRIEND}));
    play.run(2.).fine();
    assert_eq!(play.world.party, ["p2"]);
    assert_eq!(play.mind.state()["lead"], "p2");
}
#[test]
fn a_friend_is_helped_against_whoever_hurts_them() {
    let found = blocks("examples").into_iter();
    let text = found.map(|b| b.2).find(|t| t.contains("befriend("));
    let text = text.unwrap().replace("THEIR NAME", "p2");
    for (hurt, by, casts) in [(FRIEND, FOE, true), (FOE, FRIEND, false)] {
        let mut play = Play::new(&text);
        play.run(1.);
        play.world.hurt(hurt, by, 10.);
        play.run(6.).fine();
        assert_eq!(play.world.casts.iter().any(|c| c == "heal"), casts);
    }
}
