//! Friends and parties in saved worlds.
#![cfg(feature = "minds")]
use bellward_effects::{
    bots::shown,
    link::{
        World,
        sheet::{Folder, Ground, Sheet, home},
    },
    sim::{Server, foot, teleport::CIRCLES},
};
use bellward_mind::{Draft, Mind, guide};
use glam::Vec2;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The data folder belongs to a process, so a test runs again in one of its own.
fn apart(name: &str) -> bool {
    if std::env::var_os("PARTY_APART").is_some() {
        return true;
    }
    let data = format!("/tmp/opencode/bellward-party-{}-{name}", std::process::id());
    std::fs::create_dir_all(&data).unwrap();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("PARTY_APART", "1")
        .env("XDG_DATA_HOME", &data)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&data).unwrap();
    print!("{}", String::from_utf8_lossy(&out.stdout));
    let wrong = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{wrong}");
    false
}
fn sheet(name: &str, text: &str) -> Sheet {
    let kit = ["A03", "G02", "X04", "X01"].map(String::from);
    let mut sheet = Sheet::new(name, 0, kit.to_vec());
    let mut mind = Mind::new(
        name.bytes()
            .fold(7u64, |n, b| n.wrapping_mul(31) + u64::from(b)),
    );
    mind.change(Draft::new(text).unwrap(), "", 0.);
    sheet.script = Some(mind.save(0.));
    sheet
}
fn found(world: &str, people: &[(&str, &str)]) {
    let folder = Folder::open(world, "test", true).unwrap();
    for (name, text) in people {
        folder.save(&sheet(name, text)).unwrap();
    }
}
/// The newest text of a character is replaced while nobody plays.
fn rewrite(world: &str, name: &str, text: &str) {
    let folder = Folder::open(world, "test", false).unwrap();
    let (_, sheets, _) = folder.load().unwrap();
    let mut sheet = sheets.into_iter().find(|s| s.name == name).unwrap();
    let mut mind = Mind::restore(sheet.script.take().unwrap(), 0.);
    mind.change(Draft::new(text).unwrap(), "", 0.);
    sheet.script = Some(mind.save(0.));
    folder.save(&sheet).unwrap();
}
fn ground(world: &str) -> Ground {
    let folder = Folder::open(world, "test", false).unwrap();
    folder.load().unwrap().0.unwrap()
}
fn read(world: &str, name: &str) -> Sheet {
    read_in(&Folder::open(world, "test", false).unwrap(), name)
}
fn read_in(folder: &Folder, name: &str) -> Sheet {
    let (_, sheets, news) = folder.load().unwrap();
    assert!(news.is_empty(), "{news:?}");
    sheets.into_iter().find(|s| s.name == name).unwrap()
}
fn state(world: &str, name: &str) -> Value {
    read(world, name).script.unwrap().state
}
fn play(w: &mut World, s: &mut Server, ticks: u32) {
    for _ in 0..ticks {
        let pads = w.before(s);
        s.play_step(pads);
        w.after(s);
    }
}

#[test]
fn friends_and_party_outlast_scripts_death_and_restarts() {
    if !apart("friends_and_party_outlast_scripts_death_and_restarts") {
        return;
    }
    let idle = "while true do wait(1) end";
    let choose =
        format!("befriend(\"Wren\") befriend(\"Nobody\") wait(0.5) invite(\"Wren\") {idle}");
    let join = format!("on(\"invited\", function(e) state.joined = join(e.by) end) {idle}");
    // Nobody but Wren answers.
    found("yard", &[("Ash", &choose), ("Tarn", idle), ("Wren", &join)]);
    let look = "on(\"other_down\", function(e) state[e.who.name] = \"down\" end)\n\
        every(0.2, function()\n\
          local w, t = person(\"Wren\"), person(\"Tarn\")\n\
          state.seen = { w.friend, w.party, t.friend, t.party }\n\
          state.fallen = #all(\"fallen\")\n\
        end)";
    for round in 0..3 {
        let (mut w, mut s) = World::open("yard", "test", 0, false).unwrap();
        play(&mut w, &mut s, 90);
        // Ash, Tarn and Wren in this order.
        match round {
            0 => s.stage().0[0].hp = 0.,
            1 => (s.stage().0[1].hp, s.stage().0[2].hp) = (0., 0.),
            _ => {}
        }
        play(&mut w, &mut s, 90);
        w.close(&s);
        assert_eq!(read("yard", "Ash").friends.all(), ["Wren", "Nobody"]);
        assert!(read("yard", "Wren").friends.all().is_empty());
        assert!(ground("yard").parties.together("Ash", "Wren"), "{round}");
        assert_eq!(ground("yard").parties.with("Tarn").count(), 0);
        if round == 0 {
            // A new script that chooses nothing, and a body that lives again.
            rewrite("yard", "Ash", look);
        }
    }
    let state = state("yard", "Ash");
    assert_eq!(state["seen"], json!([true, true, false, false]));
    assert_eq!(
        (&state["Wren"], &state["Tarn"]),
        (&json!("down"), &json!("down"))
    );
    assert_eq!(state["fallen"], 2);

    let diary = serde_json::to_value(read("yard", "Wren").diary)
        .unwrap()
        .to_string();
    let told = diary.matches("Ash invites you into their party").count();
    assert_eq!((told, diary.contains("spoken_to")), (1, true), "{diary}");

    let folder = Folder::open("yard", "test", false).unwrap();
    let (ground_file, _, _) = folder.load().unwrap();
    folder
        .remove(read_in(&folder, "Wren"), ground_file)
        .unwrap();
    drop(folder);
    assert_eq!(ground("yard").parties.with("Ash").count(), 0);
}

/// Ash stands in a circle, walks out of it with Birk, and takes it along on its way back. Both of
/// their authors read about it, and Cole, who stands as near, stays.
#[test]
fn a_party_teleports_together_and_its_authors_hear_of_it() {
    if !apart("a_party_teleports_together_and_its_authors_hear_of_it") {
        return;
    }
    let mine = CIRCLES[3].at;
    let ash = "wait(1)\ngo_to({ x = me.at.x + 9, y = me.at.y })\nwait(3)\n\
               state.went = { teleport(\"Mine\", \"party\") }\nwait(999)";
    let birk = "on(\"teleported\", function(e) state.by = e.by.name end)\nwait(999)";
    let folder = Folder::open("yard", "test", true).unwrap();
    for (name, text, at) in [
        ("Ash", ash, mine),
        ("Birk", birk, mine + Vec2::new(10., 1.)),
        ("Cole", "wait(999)", mine + Vec2::new(8., 1.)),
    ] {
        let mut sheet = sheet(name, text);
        sheet.kit.push("S04".into());
        sheet.start = Some(at);
        folder.save(&sheet).unwrap();
    }
    let mut ground = Ground::default();
    ground
        .parties
        .gather(["Ash", "Birk"].map(String::from).to_vec());
    folder.save_ground(&ground).unwrap();
    drop(folder);
    let (mut w, mut s) = World::open("yard", "test", 0, false).unwrap();
    play(&mut w, &mut s, 13 * 60);
    let place = |name: &str| {
        let s = s.snapshot();
        let fighters = &s.play.as_ref().unwrap().fighters;
        s.actors[fighters.iter().position(|f| f.name == name).unwrap()].at
    };
    assert!(place("Ash").distance(mine) < 0.1);
    assert!(place("Birk").distance(mine) < 2.9);
    assert!(place("Cole").distance(mine) > 6.);
    w.close(&s);
    assert_eq!(state("yard", "Ash")["went"], json!([true]));
    assert_eq!(state("yard", "Birk")["by"], "Ash");
    let told = |name: &str, text: &str| {
        let diary = serde_json::to_value(read("yard", name).diary).unwrap();
        diary.to_string().matches(text).count()
    };
    let (knows, taken) = (
        "You know the Mine circle now",
        "Ash took you along to the Mine circle",
    );
    assert_eq!((told("Ash", knows), told("Ash", taken)), (1, 0));
    assert_eq!((told("Birk", knows), told("Birk", taken)), (1, 1));
    assert_eq!((told("Cole", knows), told("Cole", taken)), (0, 0));
}
#[test]
fn a_file_of_the_second_form_goes_on_without_foes() {
    if !apart("a_file_of_the_second_form_goes_on_without_foes") {
        return;
    }
    // Made by the game that had teams and ties. The ties were added by hand.
    let files: BTreeMap<String, Value> =
        serde_json::from_str(include_str!("data/form-2.json")).unwrap();
    let folder = home().unwrap().join("yard");
    std::fs::create_dir_all(&folder).unwrap();
    for (name, text) in &files {
        assert_eq!(text["form"], 2);
        std::fs::write(folder.join(name), text.to_string()).unwrap();
    }
    // Ash 1, Tarn and Wren 2, Yew none.
    for _ in 0..2 {
        let (mut w, mut s) = World::open("yard", "test", 0, true).unwrap();
        assert!(w.news.is_empty(), "{:?}", w.news);
        play(&mut w, &mut s, 60);
        w.close(&s);
        assert_eq!(read("yard", "Ash").friends.all(), ["Yew", "player"]);
        let ground = ground("yard");
        assert_eq!(ground.parties.with("Wren").collect::<Vec<_>>(), ["Tarn"]);
        for alone in ["Ash", "Yew"] {
            assert_eq!(ground.parties.with(alone).count(), 0);
        }
        assert!(ground.clock > files["world.json"]["clock"].as_f64().unwrap());
    }
    for name in ["Ash", "Tarn", "Wren", "Yew"] {
        let text = std::fs::read(folder.join(format!("{name}.character.json"))).unwrap();
        let file: Value = serde_json::from_slice(&text).unwrap();
        assert_eq!(file["form"], 5);
        assert!(file["team"].is_null() && file["ties"].is_null(), "{name}");
    }
}

/// The examples that attack nobody by themselves.
fn peaceful() -> Vec<String> {
    let text = guide("examples").unwrap();
    (text.split("```lua\n").skip(1))
        .map(|t| t.split("```").next().unwrap().to_string())
        .filter(|t| !t.contains("state.fight"))
        .collect()
}
#[test]
fn peaceful_examples_meet_and_hurt_nobody() {
    if !apart("peaceful_examples_meet_and_hurt_nobody") {
        return;
    }
    let all = peaceful();
    assert_eq!(all.len(), 11);
    let mut met = vec![];
    for (i, a) in all.iter().enumerate() {
        for (j, b) in all.iter().enumerate().skip(i) {
            let world = format!("yard-{i}-{j}");
            // Other names are other luck.
            let names = [format!("Ash{i}{j}"), format!("Wren{i}{j}")];
            let friend =
                |text: &str, n: usize| text.replace("\"THEIR NAME\"", &format!("\"{}\"", names[n]));
            let (a, b) = (friend(a, 1), friend(b, 0));
            found(&world, &[(&names[0], &a), (&names[1], &b)]);
            let (mut w, mut s) = World::open(&world, "test", 0, false).unwrap();
            // In the village, where the examples lead, and out of sight of each other.
            let places = [Vec2::new(45., 14.), Vec2::new(38., -8.)];
            for (p, at) in s.stage().0.iter_mut().zip(places) {
                (p.at, p.lift) = foot::nearest(at, |_| true).unwrap();
            }
            let mut first = None;
            for t in 0..36000 {
                play(&mut w, &mut s, 1);
                let snapshot = s.snapshot();
                let blows = &snapshot.play.as_ref().unwrap().touches;
                assert!(
                    blows.iter().all(|t| t.amount <= 0. || t.by >= names.len()),
                    "{i} {j}: {blows:?}\n{a}\n{b}"
                );
                let [p, q] = [0, 1].map(|n| snapshot.actors[n].at);
                assert!(t > 0 || !shown(p, q));
                if first.is_none() && shown(p, q) {
                    first = Some(t / 60);
                }
            }
            met.push((i, j, first));
            w.close(&s);
        }
    }
    println!("first meeting in seconds: {met:?}");
    // Two who wander about may miss each other in so wide a world, but not all of them.
    for i in 0..all.len() {
        let others = met
            .iter()
            .filter(|m| (m.0 == i || m.1 == i) && m.2.is_some());
        assert!(others.count() >= 4, "{i} met hardly anybody: {met:?}");
    }
}
