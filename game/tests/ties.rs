//! Allies, foes and strangers in saved worlds.
#![cfg(feature = "minds")]
use bellward_effects::{
    bots::{Tie, Ties, shown},
    link::{
        World,
        sheet::{Folder, Sheet},
    },
    sim::Server,
};
use bellward_mind::{Draft, Mind, guide};
use glam::Vec2;
use serde_json::Value;

/// The data folder belongs to a process, so a test runs again in one of its own.
fn apart(name: &str) -> bool {
    if std::env::var_os("TIES_APART").is_some() {
        return true;
    }
    let data = format!("/tmp/opencode/bellward-ties-{}-{name}", std::process::id());
    std::fs::create_dir_all(&data).unwrap();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("TIES_APART", "1")
        .env("XDG_DATA_HOME", &data)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&data).unwrap();
    print!("{}", String::from_utf8_lossy(&out.stdout));
    let wrong = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{wrong}");
    false
}
fn sheet(name: &str, team: u8, text: &str) -> Sheet {
    let kit = ["A03", "G02", "X04", "X01"].map(String::from);
    let mut sheet = Sheet::new(name, 0, team, kit.to_vec());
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
        folder.save(&sheet(name, 0, text)).unwrap();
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
fn read(world: &str, name: &str) -> Sheet {
    let folder = Folder::open(world, "test", false).unwrap();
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
fn ties_outlast_scripts_death_and_restarts() {
    if !apart("ties_outlast_scripts_death_and_restarts") {
        return;
    }
    let choose =
        "befriend(\"Wren\") oppose(\"Tarn\") befriend(\"Nobody\") while true do wait(1) end";
    let idle = "while true do wait(1) end";
    found("yard", &[("Ash", choose), ("Tarn", idle), ("Wren", idle)]);
    let look = "on(\"ally_down\", function(e) state.ally = e.who.name end)\n\
        on(\"foe_down\", function(e) state.foe = e.who.name end)\n\
        every(0.2, function()\n\
          state.kinds = { person(\"Wren\").kind, person(\"Tarn\").kind }\n\
          local f = nearest(\"fallen\") state.fallen = f and f.name\n\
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
        let all = read("yard", "Ash").ties.unwrap();
        let mut all: Vec<_> = all.all().collect();
        all.sort_by_key(|t| t.0);
        assert_eq!(
            all,
            [
                ("Nobody", Tie::Ally),
                ("Tarn", Tie::Foe),
                ("Wren", Tie::Ally)
            ],
            "round {round}"
        );
        if round == 0 {
            // A new script that chooses nothing, and a body that lives again.
            rewrite("yard", "Ash", look);
        }
    }
    let state = state("yard", "Ash");
    assert_eq!(state["kinds"], serde_json::json!(["ally", "foe"]));
    assert_eq!(
        (&state["ally"], &state["foe"]),
        (&"Wren".into(), &"Tarn".into())
    );
    assert_eq!(state["fallen"], "Wren");
}

#[test]
fn a_fallen_stranger_can_be_raised_and_is_no_event() {
    if !apart("a_fallen_stranger_can_be_raised_and_is_no_event") {
        return;
    }
    let look = "for _, name in { \"ally_down\", \"foe_down\" } do on(name, function() state.told = name end) end\n\
        every(0.2, function() local f = nearest(\"fallen\") if f then state.fallen = f.kind end end)";
    found(
        "yard",
        &[("Ash", look), ("Wren", "while true do wait(1) end")],
    );
    let (mut w, mut s) = World::open("yard", "test", 0, false).unwrap();
    play(&mut w, &mut s, 60);
    s.stage().0[1].hp = 0.;
    play(&mut w, &mut s, 60);
    w.close(&s);
    let state = state("yard", "Ash");
    assert_eq!(state["fallen"], "stranger");
    assert!(state["told"].is_null(), "{state}");
}

#[test]
fn old_files_open_and_lone_teams_are_dropped() {
    if !apart("old_files_open_and_lone_teams_are_dropped") {
        return;
    }
    let folder = Folder::open("yard", "test", true).unwrap();
    for (name, team) in [("Ash", 1), ("Tarn", 2), ("Wren", 2)] {
        let mut old = serde_json::to_value(sheet(name, team, "wait(9)")).unwrap();
        old.as_object_mut().unwrap().remove("ties");
        folder.save_text(name, old.to_string().as_bytes()).unwrap();
    }
    // Somebody added now with a team of its own keeps it.
    folder.save(&sheet("Yew", 5, "wait(9)")).unwrap();
    drop(folder);
    let (w, s) = World::open("yard", "test", 0, true).unwrap();
    let play = s.snapshot().play.as_ref().unwrap();
    let teams: Vec<_> = play
        .fighters
        .iter()
        .map(|f| (f.name.as_str(), f.team))
        .collect();
    assert_eq!(
        teams,
        [
            ("player", 0),
            ("Ash", 0),
            ("Tarn", 2),
            ("Wren", 2),
            ("Yew", 5)
        ]
    );
    w.close(&s);
    assert_eq!(read("yard", "Ash").ties, Some(Ties::default()));
    assert_eq!(read("yard", "Ash").team, 0);
}

/// The examples that attack nobody by themselves.
fn peaceful() -> Vec<String> {
    let text = guide("examples").unwrap();
    (text.split("```lua\n").skip(1))
        .map(|t| t.split("```").next().unwrap().to_string())
        .filter(|t| !t.contains("oppose(\"THEIR NAME\")"))
        .collect()
}
#[test]
fn peaceful_examples_meet_and_hurt_nobody() {
    if !apart("peaceful_examples_meet_and_hurt_nobody") {
        return;
    }
    let all = peaceful();
    assert_eq!(all.len(), 6);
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
            // 40 m apart.
            let places = [Vec2::new(-18., 9.), Vec2::new(18., -9.)];
            for (p, at) in s.stage().0.iter_mut().zip(places) {
                p.at = at;
            }
            let mut first = None;
            for t in 0..36000 {
                play(&mut w, &mut s, 1);
                let snapshot = s.snapshot();
                let blows = &snapshot.play.as_ref().unwrap().touches;
                assert!(
                    blows.iter().all(|t| t.amount <= 0.),
                    "{i} {j}: {blows:?}\n{a}\n{b}"
                );
                let [p, q] = [0, 1].map(|n| snapshot.actors[n].at);
                assert!(t > 0 || p.distance(q) > 40.);
                if first.is_none() && shown(p, q) {
                    first = Some(t / 60);
                }
            }
            met.push((
                i,
                j,
                first.unwrap_or_else(|| panic!("{i} and {j} never met")),
            ));
            w.close(&s);
        }
    }
    println!("first meeting in seconds: {met:?}");
}
