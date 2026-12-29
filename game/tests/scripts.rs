//! Scripts in the real simulation: the handbook, the price, and the same course twice.
#![cfg(feature = "minds")]
use bellward_effects::{
    bots::{
        Bots,
        arena::{self, Entrant, stage},
    },
    link::{
        World,
        script::{Script, Shared},
        sheet::{self, Folder, Ground, Sheet},
    },
    sim::Server,
};
use bellward_mind::{Draft, Mind, TOPICS, guide};
use std::time::{Duration, Instant};

/// Topic, words behind `lua`, text.
fn programs() -> Vec<(&'static str, String, String)> {
    let mut found = vec![];
    for (topic, _) in TOPICS {
        for part in guide(topic).unwrap().split("```lua").skip(1) {
            let (words, rest) = part.split_once('\n').unwrap();
            let text = rest.split("```").next().unwrap();
            found.push((topic, words.trim().to_string(), text.to_string()));
        }
    }
    found
}
/// The example that chooses whom it fights, here these.
fn fighter(names: &[String]) -> String {
    let all = programs().into_iter();
    let text = all.map(|p| p.2).find(|t| t.contains("state.fight"));
    let names: Vec<_> = names.iter().map(|n| format!("[\"{n}\"] = true")).collect();
    let text = text.unwrap();
    let text = text.replace("[\"THEIR NAME\"] = true", &names.join(", "));
    text.replace("or p == sparring()", "")
}
fn led(text: &str, seed: u32, side: u8, kit: &str) -> (Entrant, Shared) {
    let mut mind = Mind::new(u64::from(seed));
    mind.change(Draft::new(text).unwrap(), "", 0.);
    let lead = Shared::new(mind, 0.);
    let mut e = Entrant::named("fighter", side).unwrap();
    e.name = "Ash".into();
    e.kit = arena::kit(kit);
    e.brain = Some(Box::new(Script::new(lead.clone())));
    (e, lead)
}
fn play(server: &mut Server, bots: &mut Bots, ticks: u32) {
    for _ in 0..ticks {
        let pads = bots.pads(server.snapshot());
        server.play_step(pads);
    }
}

#[test]
fn every_program_of_the_handbook_runs_in_the_game() {
    let all = programs();
    assert_eq!(all.len(), 40);
    for (topic, words, text) in all {
        // One fight against odds, and a quiet place with somebody who has fallen.
        for quiet in [false, true] {
            let (ash, lead) = led(&text, 5, 1, "healer");
            let friend = Entrant::named("healer", 1).unwrap();
            let mut foe = Entrant::named("fighter", 2).unwrap();
            if quiet {
                foe.brain = None;
            }
            let (mut server, mut bots) = stage(11, vec![ash, friend, foe]);
            if quiet {
                server.stage().0[1].hp = 0.;
            }
            play(&mut server, &mut bots, 2400);
            let failures: Vec<_> = (lead.lock().failures.drain(..))
                .filter(|f| !f.message.contains("reached its end"))
                .map(|f| f.to_string())
                .collect();
            match words.strip_prefix("fails: ") {
                Some(hope) => assert!(
                    failures.iter().any(|f| f.contains(hope)),
                    "{topic}: {hope}: {failures:?}\n{text}"
                ),
                None => assert!(failures.is_empty(), "{topic}: {failures:?}\n{text}"),
            }
            if text.contains("cast(\"revive\", who)") && quiet {
                assert!(server.snapshot().actors[1].hp > 0., "nobody was raised");
            }
        }
    }
}
#[test]
fn ghost_verbs_say_no_and_do_nothing() {
    let text = "print(give_up()) print(stay_bound()) print(rise()) while true do wait(1) end";
    let (ash, lead) = led(text, 1, 1, "fighter");
    let (mut server, mut bots) = stage(1, vec![ash]);
    play(&mut server, &mut bots, 120);
    let lead = lead.lock();
    let lines: Vec<_> = lead.mind.lines().map(|l| l.text.as_str()).collect();
    assert_eq!(lines.len(), 3, "{lines:?} {:?}", lead.failures);
    assert!(lines.iter().all(|l| l.starts_with("false ")), "{lines:?}");
}

/// Runs this test again as a process with a data folder of its own, and there gives true.
fn apart(name: &str) -> bool {
    if std::env::var_os("LINK_APART").is_some() {
        return true;
    }
    let data = format!("/tmp/opencode/bellward-apart-{}", std::process::id());
    std::fs::create_dir_all(&data).unwrap();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture", "--include-ignored"])
        .env("LINK_APART", "1")
        .env("XDG_DATA_HOME", &data)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&data).unwrap();
    print!("{}", String::from_utf8_lossy(&out.stdout));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    false
}
fn found(world: &str, people: usize, text: &str) {
    let folder = Folder::open(world, "test", true).unwrap();
    folder
        .save_ground(&Ground {
            seed: 77,
            ..Ground::default()
        })
        .unwrap();
    for i in 0..people {
        let kit = arena::kit("fighter").into_iter().map(String::from);
        let mut one = Sheet::new(&format!("Ash{i}"), i, kit.collect());
        let mut mind = Mind::new(i as u64);
        mind.change(Draft::new(text).unwrap(), "", 0.);
        one.script = Some(mind.save(0.));
        folder.save(&one).unwrap();
    }
}
fn tick(world: &mut World, server: &mut Server) {
    let pads = world.before(server);
    server.play_step(pads);
    world.after(server);
}
fn port(n: u16) -> u16 {
    // Below the ports that Linux gives to outgoing connections, above those of tests/link.rs.
    31300 + (std::process::id() % 350) as u16 * 4 + n
}

#[test]
fn two_saved_worlds_take_the_same_course() {
    if !apart("two_saved_worlds_take_the_same_course") {
        return;
    }
    // Wandering by chance until they meet, then a fight.
    let text = "while true do local foe = nearest(\"person\") if foe then keep_distance(foe, 6) \
        cast(\"bolt\", foe) else go_to(place(math.random(-6, 6), math.random(2, 9)), { within = 3 }) \
        end wait(0.1) end";
    let mut worlds: Vec<_> = (["one", "two"].iter().enumerate())
        .map(|(i, name)| {
            found(name, 4, text);
            World::open(name, "test", port(i as u16), false).unwrap()
        })
        .collect();
    let mut blows = 0;
    for t in 0..7200 {
        for (world, server) in &mut worlds {
            tick(world, server);
        }
        let [a, b] = [0, 1].map(|i| worlds[i].1.snapshot());
        blows += a.play.as_ref().unwrap().touches.len();
        if t % 20 == 0 {
            assert_eq!(format!("{a:?}"), format!("{b:?}"), "tick {t}");
        }
    }
    assert!(blows > 20, "nothing happened: {blows}");
}

#[test]
#[ignore = "a table for people"]
fn the_handbook_fighter_against_the_yardsticks() {
    for foe in ["beam_holder", "quiet_fighter", "fighter"] {
        let text = fighter(&[Entrant::named(foe, 2).unwrap().name]);
        let (mut wins, mut losses, mut failed, mut seconds) = (0, 0, 0, 0.);
        for seed in 0..200 {
            let (ash, lead) = led(&text, seed, 1, "fighter");
            let mut both = vec![ash, Entrant::named(foe, 2).unwrap()];
            if seed % 2 == 1 {
                both.reverse();
            }
            let o = arena::fight(9000 + seed, 60., both);
            wins += u32::from(o.winner == Some(1));
            losses += u32::from(o.winner == Some(2));
            seconds += o.seconds;
            failed += lead.lock().failures.len();
        }
        let draws = 200 - wins - losses;
        let mean = seconds / 200.;
        println!(
            "{foe}: {wins} won, {losses} lost, {draws} undecided, {mean:.1} s, {failed} failures"
        );
    }
}

fn worst(mut all: Vec<Duration>) -> String {
    all.sort();
    let sum: Duration = all.iter().sum();
    let us = |d: Duration| d.as_secs_f64() * 1e6;
    let at = |share: f64| us(all[((all.len() - 1) as f64 * share) as usize]);
    let mean = us(sum) / all.len() as f64;
    format!(
        "mean {mean:.0}, 99 % {:.0}, longest {:.0} microseconds",
        at(0.99),
        at(1.)
    )
}
fn memory() -> u64 {
    let all = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = all.lines().find(|l| l.starts_with("VmRSS")).unwrap();
    line.split_whitespace().nth(1).unwrap().parse().unwrap()
}
#[test]
#[ignore = "a table for people"]
fn what_scripts_cost() {
    if !apart("what_scripts_cost") {
        return;
    }
    let names: Vec<_> = (0..12).map(|i| format!("Ash{i}")).collect();
    let text = fighter(&names);
    // Everybody fights everybody, and nobody falls, so that the work stays the same.
    let heal = |server: &mut Server| {
        let (actors, play) = server.stage();
        for (a, f) in actors.iter_mut().zip(&mut play.fighters) {
            (a.hp, f.stamina) = (100., 100.);
            for bag in f.gear.pack.iter_mut().filter(|t| t.runes != [0; 7]) {
                bag.runes = [100; 7];
            }
        }
    };
    for people in [2, 6, 12] {
        for scripts in [false, true] {
            let all = (0..people).map(|i| match scripts {
                true => Entrant {
                    name: names[i as usize].clone(),
                    ..led(&text, i, i as u8 + 1, "fighter").0
                },
                false => Entrant::named("fighter", i as u8 + 1).unwrap(),
            });
            let (mut server, mut bots) = stage(3, all.collect());
            bots.spread();
            let (mut minds, mut whole) = (vec![], vec![]);
            for _ in 0..3600 {
                let began = Instant::now();
                let pads = bots.pads(server.snapshot());
                minds.push(began.elapsed());
                server.play_step(pads);
                whole.push(began.elapsed());
                heal(&mut server);
            }
            let kind = if scripts { "scripts" } else { "Rust" };
            println!(
                "{people} {kind}: minds {}; whole tick {}",
                worst(minds),
                worst(whole)
            );
        }
    }
    let before = memory();
    let minds: Vec<_> = (0..200).map(|i| led(&text, i, 1, "fighter")).collect();
    let mut servers = vec![];
    println!("a new script: {} kB", (memory() - before) / 200);
    for (e, _) in minds {
        servers.push(stage(3, vec![e]).1);
    }
    drop(servers);

    for (n, name) in [(11, "yard"), (100, "town")] {
        found(name, n, &text);
        let (mut world, mut server) =
            World::open_to(name, "test", port(2), false, Some(1000)).unwrap();
        // Once, because `stage` makes the world forget who is near whom.
        for id in 0..n {
            server.endless(id, true);
            server.stage().0[id].hp = 1e6;
        }
        let mut times: [Vec<Duration>; 4] = Default::default();
        for _ in 0..3600 {
            let mut began = Instant::now();
            let whole = began;
            let mut lap = |i: usize| {
                times[i].push(began.elapsed());
                began = Instant::now();
            };
            let pads = world.before(&server);
            lap(0);
            server.play_step(pads);
            lap(1);
            world.after(&mut server);
            lap(2);
            times[3].push(whole.elapsed());
        }
        println!("a world with {n} scripts, saving");
        for (what, times) in ["minds", "rules", "after", "whole"].iter().zip(times) {
            println!("  {what}: {}", worst(times));
        }
        drop(world);
        assert_eq!(sheet::peek(name).unwrap().len(), n);
    }
}
