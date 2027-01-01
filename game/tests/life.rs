//! Death, ghosts and graves in saved worlds, through restarts, kills and hours of play.
#![cfg(feature = "minds")]
use bellward_effects::{
    build::{STOREY, TOWN},
    link::{
        World,
        moment::{Item, Lying, Moment},
        sheet::{Folder, Ground, NEWCOMER, Sheet},
    },
    sim::{
        BENCHES, Balance, Beast, Body, HUMANS, Make, Numbers, Pad, Part, Server, Skill, Station,
        WORLD, foot, items, land::depth_at, start::*,
    },
};
use bellward_mind::{Draft, Mind};
use glam::{Vec2, Vec3Swizzles};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    path::PathBuf,
    time::{Duration, Instant},
};

/// The data folder belongs to a process, so a test runs again in one of its own.
fn apart(name: &str) -> bool {
    if std::env::var_os("LIFE_APART").is_some() {
        return true;
    }
    let data = format!("/tmp/opencode/bellward-life-{}-{name}", std::process::id());
    std::fs::create_dir_all(&data).unwrap();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture", "--include-ignored"])
        .env("LIFE_APART", "1")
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
fn folder() -> PathBuf {
    PathBuf::from(std::env::var("XDG_DATA_HOME").unwrap()).join("bellward/worlds/yard")
}
fn found(people: &[(&str, &str)]) {
    let folder = Folder::open("yard", "test", true).unwrap();
    for (i, (name, text)) in people.iter().enumerate() {
        let kit = ["A03", "G02", "X01", "J07", "M01"].map(String::from);
        let mut sheet = Sheet::new(name, i % HUMANS, kit.to_vec());
        if !text.is_empty() {
            let mut mind = Mind::new(i as u64);
            mind.change(Draft::new(text).unwrap(), "", 0.);
            sheet.script = Some(mind.save(0.));
        }
        folder.save(&sheet).unwrap();
    }
}
fn open(player: bool) -> (World, Server) {
    World::open("yard", "test", 0, player).unwrap()
}
/// `turn` may change the pads of one tick.
fn play(w: &mut World, s: &mut Server, ticks: u32, mut turn: impl FnMut(&Server, &mut [Pad])) {
    for _ in 0..ticks {
        let mut pads = w.before(s);
        turn(s, &mut pads);
        s.play_step(pads);
        w.after(s);
    }
}
/// Whatever stands and begins at this place, as near to it as one can stand.
fn put(s: &mut Server, id: usize, at: Vec2) {
    let (at, lift) = foot::nearest(at, |p| GROWN.iter().all(|(t, _)| t.distance(p) > 1.2)).unwrap();
    let a = &mut s.stage().0[id];
    (a.at, a.lift) = (at, lift);
}
/// The nearest one to a place with dry ground around it.
fn grown(s: &Server, kind: Body, near: Vec2) -> usize {
    let actors = &s.snapshot().actors;
    let dry = |at: Vec2| {
        let around = (0..8).map(|i| at + Vec2::from_angle(i as f32 * 0.785) * 3.);
        around
            .into_iter()
            .all(|p| foot::walkable(p) && depth_at(p, 0.) == 0.)
    };
    (0..actors.len())
        .filter(|&i| actors[i].kind == kind && dry(actors[i].at))
        .min_by(|a, b| {
            let far = |i: usize| actors[i].at.distance(near);
            far(*a).total_cmp(&far(*b))
        })
        .unwrap()
}
fn world_file() -> Value {
    serde_json::from_slice(&std::fs::read(folder().join("world.json")).unwrap()).unwrap()
}
fn moment(s: &Server) -> Value {
    let m = Moment::of(s.snapshot(), &Default::default(), &Default::default());
    serde_json::to_value(m).unwrap()
}
/// The same but for the last digit of a number.
fn same(path: &str, a: &Value, b: &Value) {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            assert!(x.keys().eq(y.keys()), "{path}: {a} and {b}");
            x.iter()
                .for_each(|(k, v)| same(&format!("{path}/{k}"), v, &y[k]));
        }
        (Value::Array(x), Value::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{path}");
            let all = x.iter().zip(y).enumerate();
            all.for_each(|(i, (v, w))| same(&format!("{path}/{i}"), v, w));
        }
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            assert!((x - y).abs() < 1e-3, "{path}: {x} and {y}");
        }
        _ => assert_eq!(a, b, "{path}"),
    }
}
/// End the world and begin it again. Everything has to be as it was.
fn again(w: World, s: Server, player: bool) -> (World, Server) {
    let before = moment(&s);
    w.close(&s);
    let first = world_file();
    let (w, s) = open(player);
    assert!(w.news.is_empty(), "{:?}", w.news);
    same("moment", &before, &moment(&s));
    w.close(&s);
    same("file", &first["moment"], &world_file()["moment"]);
    open(player)
}
fn ghost(s: &Server, id: usize) -> Option<bool> {
    let play = s.snapshot().play.as_ref().unwrap();
    play.fighters[id].ghost.as_ref().map(|g| g.bound)
}
fn id_of(s: &Server, name: &str) -> usize {
    let play = s.snapshot().play.as_ref().unwrap();
    play.fighters.iter().position(|f| f.name == name).unwrap()
}
fn kill(s: &mut Server, id: usize) {
    s.stage().0[id].hp = 0.;
}
/// Tools on the belt and experience.
fn equip(s: &mut Server, tools: &[&str], skills: &[(Skill, f64)]) {
    let f = &mut s.stage().1.fighters[0];
    for id in tools {
        let item = items::index(id).unwrap();
        f.gear.belt[items::belt_place(item).unwrap()] = Some(item);
    }
    for (skill, points) in skills {
        f.skills.set(*skill, *points);
    }
}
/// What somebody owns, wherever it lies.
fn goods(s: &Server, name: &str) -> Value {
    let body = &moment(s)["people"][name];
    serde_json::json!([body["worn"], body["pack"], body["belt"], body["experience"]])
}

#[test]
fn a_life_is_found_again_as_it_was_left() {
    if !apart("a_life_is_found_again_as_it_was_left") {
        return;
    }
    found(&[("Ash", "")]);
    let (mut w, mut s) = open(true);
    let beam = {
        let tree = grown(&s, Body::Post, START);
        let at = s.snapshot().actors[tree].at;
        s.stage().0[0].at = at + Vec2::new(3., 0.);
        (tree, at)
    };
    s.stage().0[0].hp = 61.;
    equip(
        &mut s,
        &["I07", "I11"],
        &[(Skill::Mining, 1234.5), (Skill::Arcana, 61.25)],
    );
    // Burn a tree down, then drop what is in the hands.
    let action = bellward_effects::sim::play::Action::Cast(bellward_effects::sim::Spell::Fire);
    for _ in 0..60 {
        play(&mut w, &mut s, 60, |_, pads| {
            (pads[0].aim, pads[0].action, pads[0].power) = (beam.1, Some(action), 3);
        });
        if s.snapshot().actors[beam.0].hp <= 0. {
            break;
        }
    }
    assert!(s.snapshot().actors[beam.0].hp <= 0., "the tree stands");
    let things = s.snapshot().play.as_ref().unwrap().items.len();
    play(&mut w, &mut s, 1, |_, pads| pads[0].drop = true);
    play(&mut w, &mut s, 200, |_, _| {});
    assert!(s.snapshot().play.as_ref().unwrap().items.len() > things);
    s.stage().1.fighters[0].endurance = 90 * 60;
    let (mut w, mut s) = again(w, s, true);
    assert_eq!(ghost(&s, 0), None);
    assert_eq!(
        s.snapshot().play.as_ref().unwrap().fighters[0].endurance,
        90 * 60
    );

    let had = goods(&s, NEWCOMER);
    assert_eq!(had[2]["pickaxe"]["id"], "I07");
    assert_eq!(had[3]["Mining"], 1234.5);
    kill(&mut s, 0);
    play(&mut w, &mut s, 200, |_, _| {});
    assert_eq!(ghost(&s, 0), Some(true));
    let lay = s.snapshot().actors[0].at;
    let mut drift: f32 = 0.;
    for _ in 0..5 {
        (w, s) = again(w, s, true);
        assert_eq!(ghost(&s, 0), Some(true), "still bound");
        play(&mut w, &mut s, 200, |_, _| {});
        drift = drift.max(lay.distance(s.snapshot().actors[0].at));
    }
    assert!(drift < 0.1, "{drift}");

    // The player is away while the world runs without a window.
    w.close(&s);
    let (mut w, mut s) = open(false);
    play(&mut w, &mut s, 700, |_, _| {});
    w.close(&s);
    let (mut w, mut s) = open(true);
    assert_eq!(ghost(&s, 0), Some(true));
    assert_eq!(goods(&s, NEWCOMER), had);

    // A key that was down before does not count.
    play(&mut w, &mut s, 5, |_, _| {});
    play(&mut w, &mut s, 130, |_, pads| pads[0].hold = true);
    assert_eq!(ghost(&s, 0), Some(false));
    play(&mut w, &mut s, 30, |_, pads| {
        pads[0].movement = Vec2::X;
    });
    let (mut w, mut s) = again(w, s, true);
    assert_eq!(ghost(&s, 0), Some(false), "still free");
    assert_eq!(goods(&s, NEWCOMER), had);
    let grave = s.snapshot().play.as_ref().unwrap().graves[0].at;
    play(&mut w, &mut s, 6000, |s, pads| {
        let to = grave - s.snapshot().self_of(0).at;
        if to.length() > 1. {
            pads[0].movement = to.normalize();
        } else {
            pads[0].hold = true;
        }
    });
    assert_eq!(ghost(&s, 0), None);
    let me = &s.snapshot().actors[0];
    let risen = Numbers::default().healing.grave;
    assert!(me.hp == risen && me.kind == Body::Person, "{}", me.hp);
    for part in [0, 2, 3] {
        assert_eq!(goods(&s, NEWCOMER)[part], had[part]);
    }
    let (w, s) = again(w, s, true);
    assert_eq!(ghost(&s, 0), None);
    assert!(s.snapshot().play.as_ref().unwrap().graves.is_empty());
    w.close(&s);
}

#[test]
fn a_restart_does_not_give_gravediggers_gloves_another_rise() {
    if !apart("a_restart_does_not_give_gravediggers_gloves_another_rise") {
        return;
    }
    found(&[("Ash", "")]);
    let (mut w, mut s) = open(true);
    s.equip(0, "N04");
    kill(&mut s, 0);
    play(&mut w, &mut s, 180, |_, _| {});
    assert!(s.snapshot().actors[0].hp > 0.);
    assert_eq!(ghost(&s, 0), None);

    let (mut w, mut s) = again(w, s, true);
    kill(&mut s, 0);
    play(&mut w, &mut s, 180, |_, _| {});
    assert_eq!(ghost(&s, 0), Some(true));
    assert_eq!(s.snapshot().actors[0].hp, 0.);
    w.close(&s);
}

#[test]
fn experience_outlives_a_new_curve_and_an_old_world_starts_at_none() {
    if !apart("experience_outlives_a_new_curve_and_an_old_world_starts_at_none") {
        return;
    }
    found(&[("Ash", "")]);
    let (w, mut s) = open(false);
    let real = Numbers::default();
    let points = real.levels.start(20);
    equip(&mut s, &["I01"], &[(Skill::Forestry, points)]);
    let level = |s: &Server| {
        let play = s.snapshot().play.as_ref().unwrap();
        let f = &play.fighters[0];
        assert!((f.skills.experience(Skill::Forestry) - points).abs() < 0.001);
        f.level(Skill::Forestry, &play.balance)
    };
    assert_eq!(level(&s), 20);
    w.close(&s);
    // Every level asks for more than before.
    let file = include_str!("../assets/balance.txt");
    let row = "each level needs this much more experience";
    let steeper: Vec<_> = (file.lines())
        .map(|l| match l.starts_with(row) {
            true => format!("{row} | 1.5"),
            false => l.into(),
        })
        .collect();
    Numbers::from(Balance::read(&steeper.join("\n")).unwrap()).play_by();
    let (w, s) = open(false);
    assert!((2..20).contains(&level(&s)), "{}", level(&s));
    w.close(&s);
    real.play_by();
    let (w, s) = open(false);
    assert_eq!(level(&s), 20);
    w.close(&s);

    // As the game wrote it before there were skills and belts.
    let mut old = world_file();
    let ash = old["moment"]["people"]["Ash"].as_object_mut().unwrap();
    for part in ["experience", "belt", "tooled"] {
        assert!(ash.remove(part).is_some());
    }
    std::fs::write(folder().join("world.json"), old.to_string()).unwrap();
    let (w, s) = open(false);
    assert!(w.news.is_empty(), "{:?}", w.news);
    let f = &s.snapshot().play.as_ref().unwrap().fighters[0];
    assert_eq!(f.gear.belt, items::first_belt());
    let none = |k: &Skill| f.skills.experience(*k) == 0. && f.level(*k, &real) == 1;
    assert!(Skill::ALL.iter().all(none));
    assert_eq!(f.most_health(&real), 100.);
    w.close(&s);
}

#[test]
fn a_furnace_stays_hot_through_a_restart() {
    if !apart("a_furnace_stays_hot_through_a_restart") {
        return;
    }
    found(&[]);
    let (w, s) = open(true);
    w.close(&s);
    let old = world_file();
    let (mut w, mut s) = open(true);
    let bench = BENCHES.iter().position(|b| b.station == Station::Furnace);
    let bench = bench.unwrap();
    let (stand, b) = (BENCHES[bench].stands[0], &BENCHES[bench]);
    let (actors, land) = s.stage();
    (actors[0].at, actors[0].lift) = (stand, b.at.y);
    let gear = &mut land.fighters[0].gear;
    for name in ["Log", "Copper ore", "Copper ore", "Tin ore", "Tin ore"] {
        gear.pack
            .push(items::Thing::new(items::named(name).unwrap()));
    }
    let pieces = Numbers::default().fuel;
    let heat = |s: &Server| s.snapshot().play.as_ref().unwrap().heat(bench);
    let make = Make::Begin {
        item: items::named("Bronze bar").unwrap(),
        count: 2,
        at: b.at.xz(),
    };
    play(&mut w, &mut s, 1, |_, pads| pads[0].make = Some(make));
    let past = |s: &Server| {
        let making = &s.snapshot().play.as_ref().unwrap().fighters[0].making;
        making.as_ref().map(|m| (m.past.len(), m.works()))
    };
    while past(&s) != Some((1, true)) {
        assert!(past(&s).is_some(), "it does not begin");
        play(&mut w, &mut s, 1, |_, _| {});
    }
    play(&mut w, &mut s, 30, |_, _| {});
    // The piece in work is not made, so its heat is still there.
    assert_eq!(heat(&s), pieces - 1);
    let (w, s) = again(w, s, true);
    assert_eq!((heat(&s), past(&s)), (pieces - 1, None));
    w.close(&s);
    // A world from before there was any crafting has cold furnaces.
    assert!(old["moment"]["hearths"].is_null());
    std::fs::write(folder().join("world.json"), old.to_string()).unwrap();
    let (w, s) = open(true);
    assert!(w.news.is_empty() && heat(&s) == 0, "{:?}", w.news);
    w.close(&s);
}

/// On open ground, on the shore, in the pond and against a rock.
#[test]
fn a_body_lies_where_it_lay() {
    if !apart("a_body_lies_where_it_lay") {
        return;
    }
    found(&[("Ash", ""), ("Birk", ""), ("Cole", ""), ("Dorn", "")]);
    let (mut w, mut s) = open(true);
    let rock = s.snapshot().actors[grown(&s, Body::Rock, START)].at;
    let places = [
        Vec2::new(8., 8.),
        Vec2::new(1., -2.5),
        Vec2::new(1., -6.),
        rock + Vec2::new(-1.3, 0.),
        rock + Vec2::new(0., 1.3),
    ];
    for (id, at) in places.into_iter().enumerate() {
        s.stage().0[id].at = at;
        kill(&mut s, id);
    }
    play(&mut w, &mut s, 600, |_, _| {});
    let bodies = |s: &Server| {
        let play = s.snapshot().play.as_ref().unwrap();
        (play.fighters.iter().filter(|f| f.beast.is_none()))
            .map(|f| f.doll.as_ref().expect("nobody lies there").joints)
            .collect::<Vec<_>>()
    };
    let lay = bodies(&s);
    for _ in 0..10 {
        w.close(&s);
        (w, s) = open(true);
        // Before the first tick, so from the first picture on.
        for now in [false, true] {
            if now {
                play(&mut w, &mut s, 120, |_, _| {});
            }
            for (id, (a, b)) in lay.iter().zip(bodies(&s)).enumerate() {
                let moved = (0..17).map(|j| a[j].distance(b[j])).fold(0., f32::max);
                assert!(moved < 0.03, "{id} moved {moved}");
            }
        }
    }
    let ends = bodies(&s);
    let moved: Vec<_> = lay
        .iter()
        .zip(&ends)
        .map(|(a, b)| a[0].distance(b[0]))
        .collect();
    println!("hips moved in ten restarts: {moved:?}");
    w.close(&s);

    // A pose that no body can have is not taken.
    let folder = Folder::open("yard", "test", false).unwrap();
    let mut ground = folder.load().unwrap().0.unwrap();
    let people = &mut ground.moment.as_mut().unwrap().people;
    people.get_mut("Ash").unwrap().pose.as_mut().unwrap().joints[9] = [900., 1., 0.];
    people
        .get_mut("Birk")
        .unwrap()
        .pose
        .as_mut()
        .unwrap()
        .joints
        .pop();
    people.get_mut("Cole").unwrap().pose.as_mut().unwrap().head = [0.; 4];
    folder.save_ground(&ground).unwrap();
    drop(folder);
    let (mut w, mut s) = open(true);
    play(&mut w, &mut s, 200, |_, _| {});
    assert!((bodies(&s).iter().flatten()).all(|j| j.is_finite() && j.length() < 40.));
    w.close(&s);
}

#[test]
fn a_script_dies_and_comes_back_through_restarts() {
    if !apart("a_script_dies_and_comes_back_through_restarts") {
        return;
    }
    let text = "on(\"died\", function() state.died = (state.died or 0) + 1 end)\n\
        on(\"risen\", function() state.risen = (state.risen or 0) + 1 end)\n\
        while true do\n  if me.ghost == \"bound\" then wait(3) give_up()\n  \
        elseif me.ghost == \"free\" then rise() end\n  wait(0.1)\nend";
    found(&[("Ash", text)]);
    let (mut w, mut s) = open(false);
    play(&mut w, &mut s, 100, |_, _| {});
    let had = goods(&s, "Ash");
    put(&mut s, 0, Vec2::new(8., 8.));
    kill(&mut s, 0);
    play(&mut w, &mut s, 100, |_, _| {});
    let (mut w, mut s) = again(w, s, false);
    assert_eq!(ghost(&s, 0), Some(true));
    let mut ticks = 0;
    while ghost(&s, 0) == Some(true) {
        play(&mut w, &mut s, 1, |_, _| {});
        ticks += 1;
        assert!(ticks < 600, "it does not give up");
    }
    play(&mut w, &mut s, 40, |_, _| {});
    let (mut w, mut s) = again(w, s, false);
    assert_eq!(ghost(&s, 0), Some(false));
    play(&mut w, &mut s, 900, |_, _| {});
    assert_eq!(ghost(&s, 0), None);
    assert_eq!(goods(&s, "Ash")[0], had[0]);
    let (w, s) = again(w, s, false);
    w.close(&s);
    let sheet = bellward_effects::link::sheet::peek("yard")
        .unwrap()
        .remove(0);
    let state = sheet.script.unwrap().state;
    assert_eq!((&state["died"], &state["risen"]), (&1.into(), &1.into()));
}

#[test]
fn whoever_does_nothing_about_death_comes_back_after_a_minute() {
    if !apart("whoever_does_nothing_about_death_comes_back_after_a_minute") {
        return;
    }
    let idle = "while true do wait(1) end";
    let stays = "while true do if me.ghost == \"bound\" then stay_bound() end wait(1) end";
    let stops = "wait(1) local x = nil print(x.y)";
    found(&[
        ("Ash", ""),
        ("Birk", idle),
        ("Cole", stays),
        ("Dorn", stops),
    ]);
    let (mut w, mut s) = open(false);
    // Far enough that nobody heals or hits anybody.
    for (id, at) in [(8., 8.), (-8., 8.), (8., -9.), (-9., -9.)]
        .into_iter()
        .enumerate()
    {
        put(&mut s, id, at.into());
        kill(&mut s, id);
    }
    play(&mut w, &mut s, 55 * 60, |_, _| {});
    assert!((0..4).all(|id| ghost(&s, id) == Some(true)));
    play(&mut w, &mut s, 20 * 60, |_, _| {});
    let now: Vec<_> = (0..4).map(|id| ghost(&s, id)).collect();
    assert_eq!(now, [None, None, Some(true), None]);
    // Nobody lies there for ever, whatever the script says.
    play(&mut w, &mut s, 65 * 60, |_, _| {});
    assert!((0..4).all(|id| ghost(&s, id).is_none()));
}

#[test]
fn unknown_things_wait_in_the_file() {
    if !apart("unknown_things_wait_in_the_file") {
        return;
    }
    found(&[("Ash", "")]);
    let (w, s) = open(false);
    w.close(&s);
    let odd: Item = serde_json::from_str(r#"{"id":"Z99","count":3,"glow":{"red":1}}"#).unwrap();
    {
        let folder = Folder::open("yard", "test", false).unwrap();
        let mut ground = folder.load().unwrap().0.unwrap();
        let m = ground.moment.as_mut().unwrap();
        let ash = m.people.get_mut("Ash").unwrap();
        ash.pack.push(odd.clone());
        ash.worn.insert("tail".into(), odd.clone());
        m.things.push(Lying {
            at: Vec2::ONE,
            height: 0.,
            age: 5,
            thing: odd.clone(),
        });
        folder.save_ground(&ground).unwrap();
    }
    for _ in 0..2 {
        let (mut w, mut s) = open(false);
        assert_eq!(w.news.len(), 1, "{:?}", w.news);
        assert!(w.news[0].contains("\"Z99\" (3)"), "{:?}", w.news);
        kill(&mut s, 0);
        play(&mut w, &mut s, 30, |_, _| {});
        w.close(&s);
        let m: Moment = serde_json::from_value(world_file()["moment"].clone()).unwrap();
        let ash = &m.people["Ash"];
        assert_eq!(ash.pack.iter().filter(|i| **i == odd).count(), 1);
        assert_eq!(ash.worn["tail"], odd);
        assert_eq!(m.things.iter().filter(|l| l.thing == odd).count(), 1);
    }
}

/// Out of a world that runs and in again, in every state that a character can be in.
#[test]
fn whoever_leaves_comes_back_as_they_were() {
    if !apart("whoever_leaves_comes_back_as_they_were") {
        return;
    }
    found(&[("Ash", "")]);
    let begin = || World::open_to("yard", "test", 0, false, Some(3)).unwrap();
    let bram = Part {
        name: "Bram".into(),
        at: START,
        dir: Vec2::X,
        human: 2,
        kit: vec!["A03", "G02", "J07", "P08"],
        runes: 30,
        skills: Default::default(),
    };
    let body = |s: &Server| moment(s)["people"]["Bram"].clone();
    let litter = |s: &Server| moment(s)["things"].as_array().unwrap().len();
    let (mut w, mut s) = begin();
    let mut id = w.join(&mut s, &bram).unwrap();
    assert_eq!(w.join(&mut s, &bram), None, "twice");
    assert_eq!(
        w.join(
            &mut s,
            &Part {
                name: "Ash".into(),
                ..bram.clone()
            }
        ),
        None
    );
    // Who lives here does not leave like a guest.
    w.leave(&mut s, "Ash");
    assert_eq!(id_of(&s, "Ash"), 0);

    let round = |w: &mut World, s: &mut Server, id: &mut usize, what: &str| {
        let (before, lay) = (body(s), litter(s));
        w.leave(s, "Bram");
        assert!(body(s).is_null(), "{what}");
        let play_of = |s: &Server| s.snapshot().play.clone().unwrap();
        assert!(play_of(s).graves.iter().all(|g| g.owner != *id));
        assert_eq!(
            w.join(
                s,
                &Part {
                    name: "Cole".into(),
                    ..bram.clone()
                }
            )
            .is_some(),
            true
        );
        w.leave(s, "Cole");
        play(w, s, 130, |_, _| {});
        assert_eq!(litter(s), lay, "{what}: it left something on the ground");
        *id = w.join(s, &bram).unwrap();
        same(what, &before, &body(s));
    };
    let f = &mut s.stage().1.fighters[id];
    f.gear.belt[items::belt_place(items::index("I07").unwrap()).unwrap()] = items::index("I07");
    f.skills.set(Skill::Mining, 1234.5);
    f.stamina = 41.;
    f.endurance = 80 * 60;
    round(&mut w, &mut s, &mut id, "alive");
    let had = body(&s);
    assert_eq!(had["belt"]["pickaxe"]["id"], "I07");

    let inn = TOWN.iter().find(|p| p.label == "inn").unwrap();
    let up = (0..40_000)
        .map(|i| inn.middle() + Vec2::new((i % 200) as f32, (i / 200) as f32) * 0.2 - 20.)
        .find(|p| inn.inside(*p, 1) && WORLD.room(*p, STOREY) && WORLD.stand(*p, STOREY) > 2.)
        .unwrap();
    let a = &mut s.stage().0[id];
    (a.at, a.lift, a.hp) = (up, STOREY, 33.);
    round(&mut w, &mut s, &mut id, "upstairs");
    assert!(body(&s)["height"].as_f64().unwrap() > 2.);

    put(&mut s, id, START);
    kill(&mut s, id);
    play(&mut w, &mut s, 260, |_, _| {});
    assert_eq!(ghost(&s, id), Some(true));
    round(&mut w, &mut s, &mut id, "dead");
    assert_eq!(ghost(&s, id), Some(true));

    play(&mut w, &mut s, 5, |_, _| {});
    play(&mut w, &mut s, 130, |_, pads| pads[id].hold = true);
    assert_eq!(ghost(&s, id), Some(false));
    play(&mut w, &mut s, 90, |_, pads| pads[id].movement = Vec2::X);
    round(&mut w, &mut s, &mut id, "buried");
    assert_eq!(ghost(&s, id), Some(false));
    let mine = |s: &Server| {
        let graves = &s.snapshot().play.as_ref().unwrap().graves;
        graves.iter().filter(|g| g.owner == id).count()
    };
    assert_eq!(mine(&s), 1);

    // While he is away the world ends and begins again, and a later game gave him something.
    w.leave(&mut s, "Bram");
    w.close(&s);
    let odd: Item = serde_json::from_str(r#"{"id":"Z99","count":3,"glow":{"red":1}}"#).unwrap();
    {
        let folder = Folder::open("yard", "test", false).unwrap();
        let mut ground = folder.load().unwrap().0.unwrap();
        let bram = ground.moment.as_mut().unwrap().people.get_mut("Bram");
        bram.unwrap().pack.push(odd.clone());
        folder.save_ground(&ground).unwrap();
    }
    for _ in 0..3 {
        let (mut w, mut s) = begin();
        id = w.join(&mut s, &bram).unwrap();
        assert_eq!(ghost(&s, id), Some(false));
        for part in ["worn", "pack", "belt", "experience"] {
            assert_eq!(body(&s)[part], had[part], "{part}");
        }
        w.leave(&mut s, "Bram");
        play(&mut w, &mut s, 130, |_, _| {});
        // Once he is still there when it ends.
        w.join(&mut s, &bram).unwrap();
        w.close(&s);
        let m: Moment = serde_json::from_value(world_file()["moment"].clone()).unwrap();
        assert_eq!(m.people.len(), 3, "{:?}", m.people.keys());
        let odds = m.people["Bram"].pack.iter().filter(|i| **i == odd).count();
        assert_eq!(odds, 1);
    }
}

/// Orders name somebody by a number, and numbers are given away again. It does not matter whether a
/// script says something once or again and again, nor whether it can see the stranger.
#[test]
fn a_stranger_is_not_taken_for_the_one_who_left() {
    if !apart("a_stranger_is_not_taken_for_the_one_who_left") {
        return;
    }
    let looks = "local friend while not friend do friend = person(\"Bram\") wait(0.1) end ";
    let again = |verb: &str| format!("{looks} while true do {verb} wait(1) end");
    let scripts = [
        (
            "Ash",
            format!("{looks} follow(friend, 2) {}", "while true do wait(1) end"),
        ),
        ("Birk", again("follow(friend, 2)")),
        ("Cleo", again("follow(person(\"Bram\"), 2)")),
        ("Dora", again("keep_distance(friend, 4)")),
        ("Edda", again("circle(friend, 4)")),
    ];
    found(&scripts.each_ref().map(|(name, text)| (*name, &text[..])));
    for far in [8., 30.] {
        let (mut w, mut s) = World::open_to("yard", "test", 0, false, Some(6)).unwrap();
        let guest = |name: &str, at: Vec2| Part {
            name: name.into(),
            at,
            dir: Vec2::X,
            human: 2,
            kit: vec![],
            runes: 0,
            skills: Default::default(),
        };
        let all =
            |s: &Server| -> Vec<_> { s.snapshot().actors[..6].iter().map(|a| a.at).collect() };
        let began = all(&s);
        let bram = guest("Bram", began[0] + Vec2::X * 6.);
        assert_eq!(w.join(&mut s, &bram), Some(5));
        play(&mut w, &mut s, 240, |_, _| {});
        let at = all(&s);
        for i in 0..5 {
            let gap = at[i].distance(at[5]);
            assert!(gap < 5.5, "{} does not follow: {gap}", scripts[i].0);
        }
        w.leave(&mut s, "Bram");
        play(&mut w, &mut s, 240, |_, _| {});
        let before = all(&s);
        let cole = guest("Cole", before[0] + Vec2::X * far);
        assert_eq!(w.join(&mut s, &cole), Some(5));
        play(&mut w, &mut s, 300, |_, _| {});
        let after = all(&s);
        for i in 0..5 {
            let gone = after[i].distance(before[i]);
            assert!(
                gone < 0.5,
                "{} went {gone} m after a stranger",
                scripts[i].0
            );
        }
        w.leave(&mut s, "Cole");
        w.close(&s);
    }
}
/// Whoever only comes to play has no file, and still their name is taken.
#[test]
fn nobody_new_gets_the_body_of_a_guest() {
    if !apart("nobody_new_gets_the_body_of_a_guest") {
        return;
    }
    found(&[("Ash", "")]);
    let (mut w, mut s) = World::open_to("yard", "test", 0, false, Some(3)).unwrap();
    let cole = Part {
        name: "Cole".into(),
        at: START,
        dir: Vec2::X,
        human: 2,
        kit: vec!["A03"],
        runes: 0,
        skills: Default::default(),
    };
    w.join(&mut s, &cole).unwrap();
    w.leave(&mut s, "Cole");
    w.close(&s);
    let world = |args: &[&str]| {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_world"))
            .args(args)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    for name in ["Cole", "cole", "Ash", NEWCOMER] {
        let (done, why) = world(&["add", "yard", name]);
        assert!(!done && why.contains("already lives"), "{name}: {why}");
    }
    // Whoever plays at the window keeps their body.
    assert!(!world(&["remove", "yard", NEWCOMER]).0);
    assert!(world(&["remove", "yard", "Cole"]).0);
    assert!(world_file()["moment"]["people"]["Cole"].is_null());
    assert!(world(&["add", "yard", "Cole"]).0);
}
#[test]
fn a_world_of_the_first_form_goes_on() {
    if !apart("a_world_of_the_first_form_goes_on") {
        return;
    }
    // Made by the game before it kept places. Script, state and notes were added by hand.
    let files: BTreeMap<String, Value> =
        serde_json::from_str(include_str!("data/form-1.json")).unwrap();
    std::fs::create_dir_all(folder()).unwrap();
    for (name, text) in &files {
        assert_eq!(text["form"], 1);
        std::fs::write(folder().join(name), text.to_string()).unwrap();
    }
    let (mut w, mut s) = open(false);
    assert!(w.news.is_empty(), "{:?}", w.news);
    let me = &s.snapshot().actors[0];
    assert!(me.at.distance(START) < 2. && me.hp == 100.);
    play(&mut w, &mut s, 60, |_, _| {});
    w.close(&s);
    let file = world_file();
    assert_eq!(
        (&file["form"], &file["seed"]),
        (&5.into(), &files["world.json"]["seed"])
    );
    assert!(file["clock"].as_f64().unwrap() > 3.9);
    let sheet = bellward_effects::link::sheet::peek("yard")
        .unwrap()
        .remove(0);
    assert_eq!(sheet.notes.text, "Wren is polite.");
    assert_eq!(sheet.script.unwrap().state["n"], 4);
}

#[test]
fn the_removed_take_body_and_grave_along() {
    if !apart("the_removed_take_body_and_grave_along") {
        return;
    }
    found(&[("Ash", ""), ("Birk", "")]);
    let (mut w, mut s) = open(false);
    let had = goods(&s, "Ash");
    kill(&mut s, 0);
    play(&mut w, &mut s, 10, |_, _| {});
    play(&mut w, &mut s, 130, |_, pads| pads[0].hold = true);
    assert_eq!(ghost(&s, 0), Some(false));
    w.close(&s);
    let path = {
        let folder = Folder::open("yard", "test", false).unwrap();
        let (ground, mut sheets, _) = folder.load().unwrap();
        folder.remove(sheets.remove(0), ground).unwrap()
    };
    let gone: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(gone["body"]["worn"], had[0]);
    assert_eq!(gone["body"]["ghost"]["kind"], "free");
    let (w, s) = open(false);
    assert!(s.snapshot().play.as_ref().unwrap().graves.is_empty());
    assert_eq!(id_of(&s, "Birk"), 0);
    w.close(&s);
    assert!(world_file()["moment"]["people"]["Ash"].is_null());
}

#[test]
fn goods_come_back_and_nobody_is_handed_anything() {
    if !apart("goods_come_back_and_nobody_is_handed_anything") {
        return;
    }
    found(&[]);
    let id = |name: &str| items::named(name).unwrap();
    let list = |rows: &str| {
        let text = include_str!("../assets/balance.txt");
        let (before, _) = text.split_once("[goods]").unwrap();
        let text = format!("{before}[goods]\n{rows}\n");
        Numbers::from(Balance::read(&text).unwrap()).play_by();
    };
    list("Hemp rope | 2 | 5\nBronze knife | 1 | 10");
    let (mut w, mut s) = open(true);
    // Somebody near would keep the tree away.
    let tree = grown(&s, Body::Post, START + Vec2::new(-40., 0.));
    let (rope, knife, stone) = (id("Hemp rope"), id("Bronze knife"), id("Stone"));
    {
        let (actors, play) = s.stage();
        actors[tree].hp = 0.;
        assert_eq!(play.items.len(), 3);
        let mut dropped = play.items[0].clone();
        play.items.clear();
        (dropped.at, dropped.lift) = (Vec2::new(-15., 15.), 0.);
        dropped.thing = items::Thing::new(stone);
        play.items.push(dropped);
        let bag = play.fighters[0].gear.pack.iter_mut();
        bag.for_each(|t| t.runes = t.runes.map(|n| n.min(20)));
    }
    let runes = |s: &Server| {
        let play = s.snapshot().play.as_ref().unwrap();
        play.fighters[0].gear.runes()
    };
    let lies = |s: &Server| {
        let play = s.snapshot().play.as_ref().unwrap();
        [rope, knife, stone].map(|item| play.items.iter().filter(|l| l.item == item).count())
    };
    let hp = |s: &Server| s.snapshot().actors[tree].hp;
    play(&mut w, &mut s, 290 * 60, |_, _| {});
    assert_eq!((lies(&s), hp(&s)), ([0, 0, 1], 0.));
    // The ages go on through a restart.
    let (mut w, mut s) = again(w, s, true);
    play(&mut w, &mut s, 20 * 60, |_, _| {});
    // One rope after the other, and what was dropped is gone after five minutes.
    assert_eq!(lies(&s), [1, 0, 0]);
    play(&mut w, &mut s, 295 * 60, |_, _| {});
    assert_eq!(lies(&s), [2, 1, 0]);
    assert!(hp(&s) > 0., "the tree does not grow");
    // Runes come from the rune table.
    assert_eq!(runes(&s), [20; 7]);

    // Another list: what lies there stays, but only what is in it comes back.
    list("Reed cape | 1 | 1");
    w.close(&s);
    let (mut w, mut s) = open(true);
    play(&mut w, &mut s, 1900 * 60, |_, _| {});
    let cape = id("Reed cape");
    let has = |s: &Server, item: u16| {
        let play = s.snapshot().play.as_ref().unwrap();
        play.items.iter().any(|l| l.item == item)
    };
    assert_eq!((lies(&s), has(&s, cape)), ([2, 1, 0], true));
    s.stage().1.items.clear();
    play(&mut w, &mut s, 700 * 60, |_, _| {});
    assert_eq!((lies(&s), has(&s, cape)), ([0; 3], true));
    // A balance that is read again counts at once.
    list("Bronze knife | 1 | 0.5");
    s.rebalance(Numbers::default());
    play(&mut w, &mut s, 32 * 60, |_, _| {});
    assert_eq!(lies(&s), [0, 1, 0]);
    w.close(&s);
}

#[test]
fn everybody_gets_one_belt_of_bronze_tools() {
    if !apart("everybody_gets_one_belt_of_bronze_tools") {
        return;
    }
    found(&[("Ash", ""), ("Birk", "")]);
    let belt = |s: &Server, id: usize| {
        let play = s.snapshot().play.as_ref().unwrap();
        play.fighters[id].gear.belt
    };
    let (none, full) = ([None; items::BELT.len()], items::first_belt());
    let bronze = full.map(|i| items::ITEMS[usize::from(i.unwrap())].name);
    assert!(bronze.iter().all(|name| name.starts_with("Bronze ")));
    let (w, mut s) = open(true);
    assert!((0..3).all(|id| belt(&s, id) == full));
    // Whoever loses all of them has to find others.
    s.stage().1.fighters[1].gear.belt = none;
    w.close(&s);
    let (w, mut s) = open(true);
    assert_eq!(belt(&s, 1), none);
    let sickle = items::Thing::new(items::named("Iron sickle").unwrap());
    let ash = &mut s.stage().1.fighters[2].gear;
    ash.belt = none;
    ash.pack.push(sickle);
    w.close(&s);
    // As the game wrote it before there were stations.
    let mut old = world_file();
    for (_, body) in old["moment"]["people"].as_object_mut().unwrap() {
        assert!(body.as_object_mut().unwrap().remove("tooled").is_some());
    }
    std::fs::write(folder().join("world.json"), old.to_string()).unwrap();
    let (w, s) = open(true);
    assert!(w.news.is_empty(), "{:?}", w.news);
    assert_eq!(belt(&s, 1), full, "no tool at all");
    assert_eq!(belt(&s, 2), none, "a sickle in the pack");
    w.close(&s);
}

/// All things of a world but runes, which are spent and come back.
fn count(m: &Moment) -> BTreeMap<String, u32> {
    let mut all = BTreeMap::new();
    // A log or stone that is dropped lies with those of the land.
    for d in &m.drops {
        let id = if d.wood { "U05" } else { "U06" };
        *all.entry(id.into()).or_default() += 1;
    }
    let people = (m.people.values()).flat_map(|b| b.worn.values().chain(&b.pack));
    for i in m.things.iter().map(|l| &l.thing).chain(people) {
        let known = &items::ITEMS[usize::from(items::index(&i.id).unwrap())];
        if known.kind != items::Kind::Rune {
            *all.entry(i.id.clone()).or_default() += u32::from(i.count);
        }
        for p in &i.pages {
            *all.entry(p.id.clone()).or_default() += 1;
        }
    }
    all
}
/// The child of the next test writes this once its world is open.
fn opened() -> PathBuf {
    PathBuf::from(std::env::var("XDG_DATA_HOME").unwrap()).join("opened")
}
/// `LIFE_KILLS=N` for more.
#[test]
fn a_kill_while_things_change_hands_doubles_nothing() {
    const NAME: &str = "a_kill_while_things_change_hands_doubles_nothing";
    if std::env::var_os("LIFE_RUN").is_some() {
        return hand_things_around();
    }
    if !apart(NAME) {
        return;
    }
    let text = "while true do\n  if me.ghost == \"bound\" then give_up()\n  \
        elseif me.ghost == \"free\" then rise()\n  else pick_up() end\n  wait(0.1)\nend";
    let kills = std::env::var("LIFE_KILLS").map_or(12, |n| n.parse().unwrap());
    let (mut worlds, mut moved, mut graves) = (0, 0, 0);
    let mut first = None;
    let mut last = Value::Null;
    let mut lay = Vec::new();
    for i in 0..kills {
        if first.is_none() {
            let _ = std::fs::remove_dir_all(folder());
            found(&[("Ash", text), ("Birk", text), ("Cole", text)]);
            let (w, s) = open(false);
            w.close(&s);
            let m: Moment = serde_json::from_value(world_file()["moment"].clone()).unwrap();
            first = Some(count(&m));
            last = serde_json::to_value(&m).unwrap();
            worlds += 1;
        }
        let changed = || {
            folder()
                .join("world.json")
                .metadata()
                .unwrap()
                .modified()
                .unwrap()
        };
        let before = changed();
        let _ = std::fs::remove_file(opened());
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", NAME])
            .env("LIFE_RUN", i.to_string())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        // The land takes a while to begin, on busy cores much longer than a save.
        let began = Instant::now();
        while !opened().exists() {
            let ended = child.try_wait().unwrap();
            if ended.is_some() || began.elapsed().as_secs() >= 120 {
                let _ = child.kill();
                let _ = child.wait();
                panic!("the world did not open before kill {i}: {ended:?}");
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let began = Instant::now();
        while changed() == before && began.elapsed().as_secs() < 20 {
            std::thread::sleep(Duration::from_millis(5));
        }
        std::thread::sleep(Duration::from_millis(i * 37 % 400));
        let _ = child.kill();
        child.wait().unwrap();
        let folder = Folder::open("yard", "test", false).unwrap();
        let (ground, sheets, news) = folder.load().unwrap();
        assert!(news.is_empty() && sheets.len() == 3, "{news:?}");
        let ground: Ground = ground.unwrap();
        let m = ground.moment.unwrap();
        let clock = ground.clock;
        assert_eq!(
            Some(count(&m)),
            first,
            "after kill {i}, {clock:.0} s after the beginning. Before lay there (seconds): {lay:?}"
        );
        lay = (m.things.iter().map(|l| (l.thing.id.clone(), l.age))).collect();
        let free = |b: &bellward_effects::link::moment::Body| b.ghost.is_some() && b.health == 0.;
        graves += m.people.values().filter(|b| free(b)).count();
        let now = serde_json::to_value(&m).unwrap();
        moved += u32::from(now != last);
        last = now;
        // What somebody dropped is gone after 5 minutes, so the next run has to end before.
        if clock > 290. - f64::from(RUN / 60) {
            first = None;
        }
    }
    println!("{kills} kills, {worlds} worlds, {moved} new moments, {graves} dead in them");
    assert!(
        moved > kills as u32 / 2,
        "hardly anything was kept: {moved}"
    );
}
/// Ticks of world time that a run lasts if nobody kills it.
const RUN: u32 = 9000;
/// As fast as it goes, until somebody kills it.
fn hand_things_around() {
    let (mut w, mut s) = open(false);
    std::fs::write(opened(), "").unwrap();
    let mut n = std::env::var("LIFE_RUN").unwrap().parse::<u32>().unwrap() * 7919;
    for tick in 0..RUN {
        n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        if tick.is_multiple_of(700) {
            kill(&mut s, (n >> 8) as usize % 3);
        }
        play(&mut w, &mut s, 1, |_, pads| {
            let pad = &mut pads[(n >> 8) as usize % 3];
            let place = (n >> 12) as usize;
            match (n >> 20) % 60 {
                0 => pad.pick = Some(items::Pick::DropPack(place % 28)),
                1 => pad.pick = Some(items::Pick::DropWorn(place % 12)),
                2 => pad.pick = Some(items::Pick::DropStack(place % 28)),
                _ => {}
            }
        });
    }
    std::thread::sleep(Duration::from_secs(60));
}

/// `LIFE_MINUTES=N` for another length.
#[test]
#[ignore = "an hour of play"]
fn hours_of_random_life_and_death() {
    if !apart("hours_of_random_life_and_death") {
        return;
    }
    let text = include_str!("../../mind/guide/examples.md");
    // The handbook's fighter, for whom everybody is a foe.
    let fighter = &(text.split("```lua").skip(1))
        .filter_map(|p| p.split("```").next())
        .find(|t| t.contains("state.fight"))
        .unwrap()
        .replace("[\"THEIR NAME\"] = true", "")
        .replace("p == sparring()", "not p.friend");
    found(&[
        ("Ash", fighter),
        ("Birk", fighter),
        ("Cole", ""),
        ("Dorn", "while true do pick_up() wait(0.1) end"),
        ("Elm", fighter),
    ]);
    let minutes = std::env::var("LIFE_MINUTES").map_or(60, |n| n.parse().unwrap());
    let mut n = 12345u32;
    let mut roll = move |most: u32| {
        n ^= n << 13;
        n ^= n >> 17;
        n ^= n << 5;
        n % most
    };
    let (mut deaths, mut most_things) = (0, 0);
    let began = Instant::now();
    for part in 0..minutes / 5 {
        let (mut w, mut s) = open(true);
        assert!(w.news.is_empty(), "{:?}", w.news);
        let mut mine = Pad::default();
        let mut were = [false; 6];
        play(&mut w, &mut s, 5 * 3600, |s, pads| {
            let shot = s.snapshot();
            let play = shot.play.as_ref().unwrap();
            for (id, was) in were.iter_mut().enumerate() {
                let now = play.fighters[id].ghost.is_some();
                deaths += u32::from(now && !*was);
                *was = now;
                let me = shot.self_of(id);
                assert!(
                    me.at.is_finite()
                        && me.at.cmpge(WORLD.low).all()
                        && me.at.cmple(WORLD.high).all(),
                    "{}",
                    me.at
                );
                assert!((0. ..=100.).contains(&shot.actors[id].hp));
                assert_eq!(now, shot.actors[id].hp <= 0. && play.fighters[id].led);
            }
            most_things = most_things.max(play.items.len());
            if roll(40) == 0 {
                let action = bellward_effects::sim::play::Action::Cast(
                    [
                        bellward_effects::sim::Spell::Beam,
                        bellward_effects::sim::Spell::Fire,
                        bellward_effects::sim::Spell::Shield,
                        bellward_effects::sim::Spell::Nova,
                    ][roll(4) as usize],
                );
                let way = Vec2::from_angle(roll(628) as f32 / 100.);
                mine = Pad {
                    movement: way,
                    aim: shot.self_of(0).at + way * 5.,
                    sprint: roll(3) == 0,
                    roll: roll(9) == 0,
                    pickup: roll(4) == 0,
                    drop: roll(12) == 0,
                    action: (roll(3) == 0).then_some(action),
                    power: 1 + roll(3) as u8,
                    ..Pad::default()
                };
            }
            if let Some(g) = play.graves.iter().find(|g| g.owner == 0) {
                let to = g.at - shot.self_of(0).at;
                mine.movement = to.normalize_or_zero();
            }
            mine.hold = play.fighters[0].ghost.is_some();
            pads[0] = mine;
        });
        if part == 0 {
            let began = Instant::now();
            for _ in 0..200 {
                std::hint::black_box(Moment::of(
                    s.snapshot(),
                    &Default::default(),
                    &Default::default(),
                ));
            }
            let took = began.elapsed().as_secs_f64() * 1e6 / 200.;
            println!("a moment is copied in {took:.0} microseconds");
        }
        w.close(&s);
        let size = |name: &str| folder().join(name).metadata().unwrap().len() / 1000;
        println!(
            "minute {}: {deaths} deaths, world.json {} kB, Ash {} kB, Dorn {} kB, at most {most_things} things, {} logs and stones",
            part * 5 + 5,
            size("world.json"),
            size("Ash.character.json"),
            size("Dorn.character.json"),
            world_file()["moment"]["drops"].as_array().unwrap().len(),
        );
        assert!(size("world.json") < 400 && size("Ash.character.json") < 2000);
    }
    println!(
        "{:.0} s for {minutes} minutes",
        began.elapsed().as_secs_f32()
    );
    assert!(deaths > minutes / 5, "{deaths}");
}

fn animals(s: &Server) -> Vec<(usize, Body)> {
    let s = s.snapshot();
    let all = s.actors.iter().zip(&s.play.as_ref().unwrap().fighters);
    all.enumerate()
        .filter(|(_, (_, f))| f.beast.is_some())
        .map(|(i, (a, _))| (i, a.kind))
        .collect()
}
#[test]
fn a_dead_animal_stays_dead_until_its_time() {
    if !apart("a_dead_animal_stays_dead_until_its_time") {
        return;
    }
    found(&[("Ash", "")]);
    let (mut w, mut s) = open(false);
    let all = animals(&s);
    let of = |kind| all.iter().find(|a| a.1 == Body::Beast(kind)).unwrap().0;
    let (stag, hen) = (of(Beast::Stag), of(Beast::Chicken));
    let lies = |s: &Server, id: &str| {
        let item = items::index(id).unwrap();
        let loose = &s.snapshot().play.as_ref().unwrap().items;
        (loose.iter().filter(|l| l.item == item))
            .map(|l| u32::from(l.count))
            .sum::<u32>()
    };
    s.stage().0[stag].hp = 0.;
    play(&mut w, &mut s, 60 * 12, |_, _| {});
    // The hen has just died and has given nothing yet.
    s.stage().0[hen].hp = 0.;
    play(&mut w, &mut s, 30, |_, _| {});
    assert_eq!((lies(&s, "Z11"), lies(&s, "Z14")), (2, 0));
    let of_file = moment(&s)["herds"].clone();
    let back = |kind: &str| {
        let mut all = of_file.as_array().unwrap().iter();
        all.find(|h| h["kind"] == kind).unwrap()["back"].as_u64()
    };
    assert_eq!((back("stag"), back("chicken")), (Some(475), Some(240)));
    let (mut w, mut s) = again(w, s, false);
    assert_eq!((lies(&s, "Z11"), lies(&s, "Z14")), (2, 5));
    let gone = |s: &Server| (animals(s).iter()).filter(|a| a.1 == Body::Gone).count();
    assert_eq!((animals(&s).len(), gone(&s)), (all.len(), 2));
    play(&mut w, &mut s, 60 * 10, |_, _| {});
    assert_eq!((lies(&s, "Z11"), lies(&s, "Z14")), (2, 5));
    let of_file = moment(&s)["herds"].clone();
    assert!(
        (464..=466).contains(&of_file[0]["back"].as_u64().unwrap()),
        "{of_file}"
    );
    // The hen comes when its four minutes are over, the stag later.
    play(&mut w, &mut s, 60 * 232, |_, _| {});
    assert_eq!((animals(&s).len(), gone(&s)), (all.len(), 1));
    w.close(&s);
    // A file from before the animals.
    let path = folder().join("world.json");
    let mut file = world_file();
    file["moment"]
        .as_object_mut()
        .unwrap()
        .remove("herds")
        .unwrap();
    std::fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();
    let (w, s) = open(false);
    assert!(w.news.is_empty(), "{:?}", w.news);
    assert_eq!((animals(&s).len(), gone(&s)), (all.len(), 0));
    w.close(&s);
}
