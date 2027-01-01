//! The first opening of a world from before the mansion and the new castle, and what is left of it when
//! somebody kills the program in the middle.
use bellward_effects::link::{
    World,
    sheet::{Folder, Sheet},
};
use glam::{Vec2, vec2};
use serde_json::{Value, json};
use std::{
    env, fs,
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

const NAME: &str = "a_kill_in_the_first_opening_loses_and_moves_nothing_twice";

/// In a wall of the castle, where the old one had an upper floor, in the mansion, and where nothing is new.
const PLACES: [(&str, Vec2, f32); 4] = [
    ("Ash", vec2(118.63, -6.87), 0.),
    ("Birk", vec2(83.9, -14.4), 3.1),
    ("Cole", vec2(-551., -225.), 0.),
    ("Dorn", vec2(20., 30.), 0.),
];
fn folder() -> PathBuf {
    PathBuf::from(env::var_os("XDG_DATA_HOME").unwrap()).join("bellward/worlds/Old")
}
fn open_and_close() {
    let (world, server) = World::open_to("Old", "test", 0, false, None).unwrap();
    world.try_close(&server).unwrap();
}
fn opening() -> Child {
    Command::new(env::current_exe().unwrap())
        .args(["--exact", NAME])
        .env("OLD_WORLD_RUN", "1")
        .stdout(Stdio::null())
        .spawn()
        .unwrap()
}
fn world() -> Value {
    serde_json::from_slice(&fs::read(folder().join("world.json")).unwrap()).unwrap()
}
fn at(v: &Value) -> (Vec2, f32) {
    let n = |v: &Value| v.as_f64().unwrap_or(0.) as f32;
    (vec2(n(&v["at"]["x"]), n(&v["at"]["y"])), n(&v["height"]))
}

#[test]
fn a_kill_in_the_first_opening_loses_and_moves_nothing_twice() {
    if env::var_os("OLD_WORLD_RUN").is_some() {
        return open_and_close();
    }
    if env::var_os("OLD_WORLD_TEST").is_none() {
        let root = env::temp_dir().join(format!("bellward-old-world-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let result = Command::new(env::current_exe().unwrap())
            .args(["--exact", NAME, "--nocapture"])
            .env("XDG_DATA_HOME", &root)
            .env("OLD_WORLD_TEST", "1")
            .status();
        fs::remove_dir_all(root).unwrap();
        assert!(result.unwrap().success());
        return;
    }
    let dir = Folder::open("Old", "test", true).unwrap();
    for (name, ..) in PLACES {
        let mut sheet = Sheet::new(name, 0, vec!["A01".into()]);
        sheet.start = Some(vec2(20., 30.));
        dir.save(&sheet).unwrap();
    }
    drop(dir);
    open_and_close();
    // The same file as an older game wrote it.
    let mut file = world();
    let moment = file["moment"].as_object_mut().unwrap();
    assert_eq!(moment.remove("built"), Some(json!(1)));
    for (name, at, height) in PLACES {
        let body = moment["people"][name].as_object_mut().unwrap();
        body.insert("at".into(), json!({"x": at.x, "y": at.y}));
        body.insert("height".into(), json!(height));
        body.insert("arrives".into(), json!(false));
        let thing = json!({"at": {"x": at.x, "y": at.y}, "height": height, "age": 5, "id": "Z05", "count": 3});
        moment["things"].as_array_mut().unwrap().push(thing);
    }
    let old = serde_json::to_vec(&file).unwrap();
    let path = folder().join("world.json");
    let again = || {
        let _ = fs::remove_file(folder().join("world.json.old"));
        let _ = fs::remove_file(folder().join("world.json.new"));
        fs::write(&path, &old).unwrap();
    };

    again();
    assert!(opening().wait().unwrap().success());
    let done = world();
    assert_eq!(done["moment"]["built"], 1);
    for (name, was, height) in PLACES {
        let (now, lift) = at(&done["moment"]["people"][name]);
        let moved = now.distance(was) > 0.01 || (lift - height).abs() > 0.01;
        assert_eq!(moved, name != "Dorn", "{name}: {now} {lift}");
    }
    let things = |v: &Value| v["moment"]["things"].as_array().unwrap().len();
    assert_eq!(things(&done), things(&file));
    // Opened once more it stays as it is.
    assert!(opening().wait().unwrap().success());
    assert_eq!(world()["moment"], done["moment"]);

    let (mut before, mut after) = (0, 0);
    // Early, in the middle, and round the moment in which the file changes.
    for (saved, wait) in [
        (false, 300),
        (false, 2500),
        (true, 0),
        (true, 3),
        (true, 30),
    ] {
        again();
        let mut child = opening();
        let began = Instant::now();
        while saved && fs::read(&path).unwrap() == old && began.elapsed().as_secs() < 120 {
            sleep(Duration::from_millis(1));
        }
        sleep(Duration::from_millis(wait));
        let _ = child.kill();
        child.wait().unwrap();
        let left = world();
        if left["moment"].get("built").is_none() {
            assert!(fs::read(&path).unwrap() == old, "half of it was done");
            before += 1;
        } else {
            assert_eq!(left["moment"], done["moment"]);
            after += 1;
        }
        assert!(opening().wait().unwrap().success());
        assert_eq!(world()["moment"], done["moment"]);
    }
    println!("{before} kills before the first save, {after} after it");
    assert!(before > 0 && after > 0, "{before} {after}");
}
