//! World commands on private synthetic saves, with no game running.
#![cfg(feature = "minds")]
use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::{MetadataExt, symlink},
    path::PathBuf,
    process::Command,
    time::SystemTime,
};

struct World(PathBuf);
impl World {
    fn new(name: &str) -> Self {
        let dir = PathBuf::from(format!(
            "/tmp/opencode/storage-{}-{name}",
            std::process::id()
        ));
        fs::create_dir_all(dir.parent().unwrap()).unwrap();
        fs::create_dir(&dir).unwrap();
        let w = Self(dir);
        fs::create_dir_all(w.path()).unwrap();
        w
    }
    fn path(&self) -> PathBuf {
        self.0.join("bellward/worlds/sample")
    }
    fn run(&self, args: &str, ok: bool) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_world"))
            .env("XDG_DATA_HOME", &self.0)
            .env("XDG_CONFIG_HOME", self.0.join("config"))
            .args(args.split_whitespace())
            .output()
            .unwrap();
        assert_eq!(out.status.success(), ok, "{args}: {out:?}");
        String::from_utf8([out.stdout, out.stderr].concat()).unwrap()
    }
    fn read(&self, file: &str) -> Value {
        serde_json::from_slice(&fs::read(self.path().join(file)).unwrap()).unwrap()
    }
    fn write(&self, file: &str, value: &Value) {
        fs::write(self.path().join(file), value.to_string()).unwrap();
    }
    fn legacy(&self) {
        let files: Value = serde_json::from_str(include_str!("data/form-4.json")).unwrap();
        let mut ground = files["world.json"].clone();
        ground["other"] = json!([true, 9]);
        self.write("world.json", &ground);
        let mut sheet = files["Ash.character.json"].clone();
        sheet["name"] = "world".into();
        sheet["notes"]["text"] = "Ask Bram".into();
        sheet["script"]["state"] = json!({"Bram": 7});
        sheet["unknown"] = json!({"key": 3});
        self.write("world.character.json", &sheet);
        fs::write(self.path().join("world.token"), b"test").unwrap();
        fs::write(self.path().join("other data"), b"extra").unwrap();
    }
    fn marks(&self) -> [(u64, SystemTime); 4] {
        [
            "world.json",
            "world.character.json",
            "world.script.json",
            "world.diary.json",
        ]
        .map(|file| {
            let m = fs::metadata(self.path().join(file)).unwrap();
            (m.ino(), m.modified().unwrap())
        })
    }
}
impl Drop for World {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[cfg(feature = "native")]
#[test]
fn staged_scenes_stop_before_opening_a_saved_world() {
    let w = World::new("scenes");
    w.legacy();
    let files = || {
        fs::read_dir(w.path())
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                (e.file_name(), fs::read(e.path()).unwrap())
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let before = files();
    for (key, value) in [
        ("RANGE_BENCH", "company/hundred,0.395"),
        ("RANGE_BENCH", "0,2,0.79"),
        ("GROUNDS_POSE", "company/hundred,10,1"),
        ("GROUNDS_SEQUENCE", "company/hundred,1,1"),
        ("RANGE_CAPTURE", "demo"),
    ] {
        for (flag, arg) in [("--world", "sample"), ("--connect", "127.0.0.1:0")] {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_range"));
            cmd.env("XDG_DATA_HOME", &w.0)
                .env("XDG_CONFIG_HOME", w.0.join("config"))
                .env_remove("RANGE_CAPTURE")
                .env_remove("GROUNDS_SEQUENCE")
                .env_remove("GROUNDS_POSE")
                .env_remove("RANGE_BENCH")
                .env(key, value);
            if matches!(key, "GROUNDS_SEQUENCE" | "RANGE_CAPTURE") {
                cmd.env("RANGE_CAPTURE", w.0.join("demo"));
            }
            let out = cmd.args([flag, arg]).output().unwrap();
            let why = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{why}");
            assert!(why.contains(key) && why.contains(flag), "{why}");
            assert_eq!(files(), before);
        }
    }
}

#[test]
fn first_write_backs_up_then_rename_and_removal_follow_all_three_files() {
    let w = World::new("split");
    w.legacy();
    let p = w.path();
    let backup = p.join("before-form-5");
    let old: Vec<_> = fs::read_dir(&p)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (e.file_name(), fs::read(e.path()).unwrap())
        })
        .collect();
    assert!(w.run("list sample", true).contains("world"));
    assert!(!backup.exists());
    w.run("player sample Bram", true);
    assert_eq!(backup.metadata().unwrap().mode() & 0o777, 0o700);
    for (file, bytes) in &old {
        let path = backup.join(file);
        assert_eq!(path.metadata().unwrap().mode() & 0o777, 0o600);
        assert_eq!(fs::read(path).unwrap(), *bytes);
    }
    let core = w.read("world.character.json");
    assert_eq!(core["form"], 5);
    assert_eq!(core["unknown"]["key"], 3);
    for key in ["script", "notes", "kept", "diary", "met"] {
        assert!(core.get(key).is_none());
    }
    assert_eq!(w.read("world.json")["other"], json!([true, 9]));
    let before = w.marks();
    w.run("player sample Bram", true);
    assert_eq!(w.marks(), before);
    assert!(!p.join("before-form-5-1").exists());
    let report = w.run("player sample Edda", true);
    assert!(report.contains("Characters changed: 1"), "{report}");
    assert_eq!(w.marks()[1], before[1]);
    assert_eq!(w.read("world.script.json")["script"]["state"]["Edda"], 7);
    assert_eq!(w.read("world.diary.json")["notes"]["text"], "Ask Edda");
    w.run("remove sample world", true);
    let archive = fs::read_dir(p.join("removed"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let gone: Value = serde_json::from_slice(&fs::read(archive).unwrap()).unwrap();
    assert!(gone["token"].is_null());
    assert_eq!(gone["script"]["state"]["Edda"], 7);
    assert_eq!(gone["notes"]["text"], "Ask Edda");
    for part in ["character.json", "diary.json", "script.json", "token"] {
        for suffix in ["", ".old"] {
            assert!(!p.join(format!("world.{part}{suffix}")).exists());
        }
    }
    assert_eq!(w.read("world.json")["player"], "Edda");
    assert!(w.run("list sample", true).is_empty());
}

#[test]
fn interrupted_add_allows_a_fresh_retry() {
    let w = World::new("add");
    let p = w.path();
    fs::create_dir(p.join("Birk.diary.json.new")).unwrap();
    w.run("add sample Birk", false);
    fs::remove_dir(p.join("Birk.diary.json.new")).unwrap();
    let token = fs::read(p.join("Birk.token")).unwrap();
    let script = w.read("Birk.script.json");
    assert!(w.run("list sample", true).is_empty());
    assert!(!p.join("orphaned").exists());
    let report = w.run("add sample Birk", true);
    assert!(report.contains("orphaned"), "{report}");
    assert_eq!(p.join("orphaned").metadata().unwrap().mode() & 0o777, 0o700);
    assert_eq!(w.read("orphaned/Birk.script.json"), script);
    assert_eq!(fs::read(p.join("orphaned/Birk.token")).unwrap(), token);
    assert_ne!(fs::read(p.join("Birk.token")).unwrap(), token);
    assert!(w.run("list sample", true).contains("Birk"));
}

#[test]
fn interrupted_removal_preserves_unowned_parts_without_reusing_them() {
    let w = World::new("remove");
    w.legacy();
    w.run("player sample Edda", true);
    let p = w.path();
    // Recreate the instant after remove unlinks both character copies.
    let parts = ["world.script.json.old", "world.diary.json", "world.token"]
        .map(|name| (name, fs::read(p.join(name)).unwrap()));
    w.run("remove sample world", true);
    for (name, bytes) in &parts {
        fs::write(p.join(name), bytes).unwrap();
    }
    w.write("world.script.json", &json!({"form": 6}));
    assert!(w.run("add sample world", false).contains("newer game"));
    assert!(!p.join("orphaned").exists());
    fs::remove_file(p.join("world.script.json")).unwrap();
    w.run("player sample Edda", true);
    for (name, bytes) in parts {
        assert!(!p.join(name).exists());
        assert_eq!(fs::read(p.join("orphaned").join(name)).unwrap(), bytes);
    }
    w.run("add sample world", true);
    assert!(w.read("world.script.json")["script"].is_null());
    assert_ne!(w.read("world.diary.json")["notes"]["text"], "Ask Edda");
    assert_eq!(w.read("before-form-5/world.json")["form"], 4);
    assert_eq!(fs::read_dir(p.join("removed")).unwrap().count(), 1);
}

#[test]
fn failed_copy_and_interrupted_split_leave_the_original_recoverable() {
    let w = World::new("partial");
    w.legacy();
    let p = w.path();
    symlink("missing", p.join("unreadable")).unwrap();
    w.run("player sample Edda", false);
    assert_eq!(w.read("world.json")["form"], 4);
    assert!(!p.join("world.script.json").exists());
    fs::remove_file(p.join("unreadable")).unwrap();
    fs::create_dir(p.join("world.diary.json.new")).unwrap();
    w.run("player sample Edda", false);
    assert_eq!(w.read("world.character.json")["form"], 4);
    assert!(p.join("world.script.json").exists());
    assert_eq!(w.read("before-form-5/world.json")["form"], 4);
    fs::remove_dir(p.join("world.diary.json.new")).unwrap();
    w.run("player sample Edda", true);
    assert_eq!(w.read("world.diary.json")["notes"]["text"], "Ask Edda");
    assert_eq!(w.read("before-form-5/world.json")["form"], 4);
}

#[test]
fn future_files_stop_even_repairs_and_broken_parts_never_become_defaults() {
    let w = World::new("recovery");
    w.legacy();
    let p = w.path();
    w.run("player sample Edda", true);
    let script = w.read("world.script.json");
    let mut future = script.clone();
    future["form"] = 6.into();
    w.write("world.script.json", &future);
    fs::write(p.join("world.json"), b"broken").unwrap();
    assert!(w.run("player sample Else", false).contains("newer game"));
    w.run("list sample", false);
    assert_eq!(fs::read(p.join("world.json")).unwrap(), b"broken");
    assert_eq!(w.read("world.script.json"), future);
    w.write("world.script.json", &script);
    let old = w.read("world.script.json.old");
    w.write("world.script.json.old", &future);
    assert!(w.run("player sample Else", false).contains("newer game"));
    assert_eq!(fs::read(p.join("world.json")).unwrap(), b"broken");
    w.write("world.script.json.old", &old);
    w.run("player sample Edda", true);
    fs::write(p.join("world.diary.json"), b"{}").unwrap();
    assert!(w.run("player sample Edda", true).contains("broken-"));
    assert_eq!(w.read("world.diary.json")["notes"]["text"], "Ask Bram");
    fs::remove_file(p.join("world.diary.json")).unwrap();
    fs::remove_file(p.join("world.diary.json.old")).unwrap();
    w.run("player sample Else", false);
    assert!(!p.join("world.diary.json").exists());
}

#[test]
fn a_name_can_match_a_field_and_a_script_change_leaves_the_diary_alone() {
    let w = World::new("names");
    w.legacy();
    w.run("player sample Bram", true);
    let mut code = w.read("world.script.json");
    code["extra"] = json!([1, 2, 3]);
    w.write("world.script.json", &code);
    let mut diary = w.read("world.diary.json");
    diary["extra"] = "untouched".into();
    diary["notes"]["text"] = "Hello".into();
    w.write("world.diary.json", &diary);
    w.run("player sample script", true);
    let before = w.marks();
    w.run("player sample Else", true);
    let after = w.marks();
    assert_eq!(before[1], after[1]);
    assert_ne!(before[2], after[2]);
    assert_eq!(before[3], after[3]);
    let script = w.read("world.script.json");
    assert_eq!(script["script"]["state"]["Else"], 7);
    assert_eq!(script["extra"], json!([1, 2, 3]));
    assert_eq!(w.read("world.diary.json"), diary);
}
