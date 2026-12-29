//! Two scripts settle a trade by a duel, with the steward, the herald and the guards around them.
#![cfg(feature = "minds")]
use bellward_effects::{
    link::{
        World, folk,
        sheet::{Folder, Sheet},
    },
    sim::{Server, items},
};
use bellward_mind::{Draft, Mind};
use glam::Vec2;
use std::{env, fs, process::Command};

/// Runs the test of this name again in a process with a folder of its own.
fn alone(test: &str) -> bool {
    if env::var_os("BELLWARD_RING_TEST").is_some() {
        return true;
    }
    let root = env::temp_dir().join(format!("bellward-{test}-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let result = Command::new(env::current_exe().unwrap())
        .args(["--include-ignored", "--exact", test, "--nocapture"])
        .env("XDG_DATA_HOME", &root)
        .env("BELLWARD_RING_TEST", &root)
        .status();
    fs::remove_dir_all(root).unwrap();
    assert!(result.unwrap().success());
    false
}
fn guest(folder: &Folder, name: &str, at: Vec2, kit: &[&str], script: &str) {
    let mut mind = Mind::new(7);
    mind.change(Draft::new(script).unwrap(), "", 0.);
    let mut sheet = Sheet::new(name, 0, kit.iter().map(|s| s.to_string()).collect());
    sheet.start = Some(at);
    sheet.script = Some(mind.save(0.));
    folder.save(&sheet).unwrap();
}
fn open(name: &str) -> (World, Server) {
    let (mut world, server) = World::open_to(name, "test", 0, false, Some(200)).unwrap();
    world.bots.hands = 4;
    (world, server)
}
fn id(server: &Server, name: &str) -> usize {
    let play = server.snapshot().play.as_ref().unwrap();
    play.fighters.iter().position(|f| f.name == name).unwrap()
}
fn count(server: &Server, name: &str, item: &str) -> u16 {
    let play = server.snapshot().play.as_ref().unwrap();
    let f = &play.fighters[id(server, name)];
    f.gear.owned(items::index(item).unwrap())
}
/// Until `done`, at most so many seconds. Tells whether it came to that, and prints all that is said.
fn run(
    world: &mut World,
    server: &mut Server,
    said: &mut Vec<String>,
    most: u32,
    done: impl Fn(&Server) -> bool,
) -> bool {
    let mut told = server.snapshot().tick;
    let mut health: Vec<_> = server.snapshot().actors.iter().map(|a| a.hp).collect();
    for _ in 0..most * 60 {
        let pads = world.before(server);
        server.play_step(pads);
        world.after(server);
        for w in world.bots.spoken.iter().filter(|w| w.tick >= told) {
            let play = server.snapshot().play.as_ref().unwrap();
            let line = format!("{}: {}", play.fighters[w.by].name, w.text);
            println!("{:6} {line}", w.tick);
            said.push(line);
        }
        let play = server.snapshot().play.as_ref().unwrap();
        for (i, f) in play
            .fighters
            .iter()
            .enumerate()
            .filter(|(_, f)| f.beast.is_none())
        {
            let hp = server.snapshot().actors[i].hp;
            if hp < health[i] {
                println!("{told:6} {} falls to {hp:.0}", f.name);
            }
            health[i] = hp;
        }
        told = server.snapshot().tick;
        if done(server) {
            return true;
        }
    }
    false
}

/// Each puts up the first thing in the pack. Rowan asks and chooses the rules.
const DUELIST: &str = r#"
local first = ASKS
local fighting, over = false, false
on("duel", function(e)
  print(e.turn)
  fighting = e.turn == "begun"
  over = over or e.turn == "won" or e.turn == "lost" or e.turn == "drawn"
end)
while true do
  local t, other = me.trade, person(OTHER)
  local d = t.deal
  if fighting then
    if other and distance(other) > 1.6 then follow(other, 1.3) elseif other then stop() strike(other) end
  elseif not over and other and not d then
    if first and distance(other) < 3.5 and t.at_table then trade(t.revision, "invite", other) end
  elseif d and d.incoming and not d.active then trade(t.revision, "accept")
  elseif d and d.active then
    if #d.mine.offer == 0 then trade(t.revision, "offer", t.pack[1].slot, 1)
    elseif #d.theirs.offer > 0 and not d.terms then
      if first then trade(t.revision, "terms", { minutes = 2 }) end
    elseif d.terms and not d.mine.agreed then
      assert(d.theirs.worn, "nobody tells me what I would fight against")
      trade(t.revision, "duel")
    end
  end
  wait(0.2)
end
"#;

#[test]
fn a_trade_becomes_a_duel_and_the_winner_takes_both_stakes() {
    if !alone("a_trade_becomes_a_duel_and_the_winner_takes_both_stakes") {
        return;
    }
    let folder = Folder::open("ring", "test", true).unwrap();
    folk::plant(&folder, 200).unwrap();
    let script = |asks: &str, other: &str| {
        DUELIST
            .replace("ASKS", asks)
            .replace("OTHER", &format!("{other:?}"))
    };
    let armed = ["A04", "H04", "J04", "K04", "L04", "M04", "V04"];
    let table = Vec2::new(-169., 158.4);
    guest(
        &folder,
        "Rowan",
        table - Vec2::X,
        &["A01", "U05"],
        &script("true", "Ash"),
    );
    guest(
        &folder,
        "Ash",
        table + Vec2::X,
        &armed,
        &script("false", "Rowan"),
    );
    drop(folder);
    let (mut world, mut server) = open("ring");
    let mut said = vec![];
    let health = |s: &Server, name: &str| s.snapshot().actors[id(s, name)].hp;
    let before = health(&server, "Rowan");
    assert!(
        run(&mut world, &mut server, &mut said, 40, |s| s
            .snapshot()
            .play
            .as_ref()
            .unwrap()
            .duel
            .is_some()),
        "nobody fights: {}",
        ["Rowan", "Ash"]
            .map(|name| {
                let i = id(&server, name);
                let snapshot = server.snapshot();
                let f = &snapshot.play.as_ref().unwrap().fighters[i];
                let a = &snapshot.actors[i];
                format!("\n{name} at {}: {:?}", a.at, (&f.trade, &f.gear.pack))
            })
            .concat()
    );
    // The stakes are out of both packs while they fight, and in the world only once.
    assert_eq!(
        count(&server, "Rowan", "U05") + count(&server, "Ash", "V04"),
        0
    );
    assert!(
        run(&mut world, &mut server, &mut said, 125, |s| count(
            s, "Ash", "V04"
        ) > 0),
        "nobody wins"
    );
    assert_eq!(count(&server, "Ash", "V04"), 1);
    assert_eq!(count(&server, "Ash", "U05"), 1);
    assert_eq!(count(&server, "Rowan", "U05"), 0);
    // The loser keeps the sword, the life and the good name of both.
    assert_eq!(count(&server, "Rowan", "A01"), 1);
    assert!((health(&server, "Rowan") - before).abs() < 1.);
    let play = server.snapshot().play.as_ref().unwrap();
    for name in ["Rowan", "Ash"] {
        let f = &play.fighters[id(&server, name)];
        assert_eq!(f.reputation, 0, "{name}");
        assert!(f.ghost.is_none(), "{name}");
    }
    run(&mut world, &mut server, &mut said, 4, |_| false);
    let heard = |text: &str| said.iter().any(|s| s == text);
    // Whoever agreed first is called first, and both agree at nearly the same time.
    assert!(
        heard("Linnea: Rowan against Ash! Three, two, one ...")
            || heard("Linnea: Ash against Rowan! Three, two, one ..."),
        "{said:#?}"
    );
    assert!(heard("Linnea: Fight!"), "{said:#?}");
    assert!(
        heard("Linnea: Ash wins, and takes both stakes!"),
        "{said:#?}"
    );
    assert!(
        said.iter().any(|s| s.starts_with("Osric: Welcome")),
        "{said:#?}"
    );
    // The guards take it for what it is.
    let steps_in = ["Stop that", "Enough", "Murder", "You were told"];
    assert!(
        !said.iter().any(|s| steps_in.iter().any(|w| s.contains(w))),
        "{said:#?}"
    );

    world.close(&server);
    drop(server);
    let (_world, server) = open("ring");
    assert_eq!(count(&server, "Ash", "V04"), 1);
    assert_eq!(count(&server, "Ash", "U05"), 1);
    assert_eq!(count(&server, "Rowan", "U05"), 0);
}
