//! Things in a saved world are known by their id, so the catalog may grow between two evenings.
#![cfg(feature = "minds")]
use bellward_effects::{
    link::{World, sheet::Folder},
    sim::{
        Server,
        items::{self, Gear, ITEMS, Thing},
    },
};
use serde_json::Value;

fn open() -> (World, Server) {
    World::open("yard", "test", 0, true).unwrap()
}
fn gear(s: &Server) -> Gear {
    s.snapshot().play.as_ref().unwrap().fighters[0].gear.clone()
}
/// Item ids and counts of the pack in the file.
fn saved(m: &Value) -> Vec<(String, u16)> {
    let mut people = m["people"].as_object().unwrap().values();
    let pack = people.next().unwrap()["pack"].as_array().unwrap();
    pack.iter()
        .map(|i| {
            let id = i["id"].as_str().unwrap().to_string();
            (id, i["count"].as_u64().unwrap_or(1) as u16)
        })
        .collect()
}

#[test]
fn saved_things_keep_their_ids() {
    // The data folder belongs to a process, so the test runs again in one of its own.
    if std::env::var_os("ITEMS_APART").is_none() {
        let data = format!("/tmp/opencode/bellward-items-{}", std::process::id());
        std::fs::create_dir_all(&data).unwrap();
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "saved_things_keep_their_ids", "--nocapture"])
            .env("ITEMS_APART", "1")
            .env("XDG_DATA_HOME", &data)
            .output()
            .unwrap();
        std::fs::remove_dir_all(&data).unwrap();
        let text = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{text}");
        return;
    }
    Folder::open("yard", "test", true).unwrap();
    let (w, mut s) = open();
    let mine = [
        ("I02", 1),
        ("I03", 1),
        ("I30", 1),
        ("J01", 1),
        ("U05", 1),
        ("X01", 1),
        ("Y15", 1),
        ("Z14", 70),
        ("Z19", 300),
    ];
    let pack = mine.map(|(id, count)| Thing {
        count,
        ..Thing::new(items::index(id).unwrap())
    });
    {
        let gear = &mut s.stage().1.fighters[0].gear;
        *gear = Gear::default();
        gear.pack = pack.to_vec();
        gear.equip(items::index("I13").unwrap());
        gear.equip(items::index("H01").unwrap());
    }
    let before = gear(&s);
    w.close(&s);

    let data = std::env::var("XDG_DATA_HOME").unwrap();
    let file = std::path::Path::new(&data).join("bellward/worlds/yard/world.json");
    let mut all: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    let m = &mut all["moment"];
    assert_eq!(saved(m), mine.map(|(id, n)| (id.to_string(), n)));
    for thing in m["things"].as_array().unwrap() {
        assert!(items::index(thing["id"].as_str().unwrap()).is_some());
    }

    // A thing of a later game waits in the file, and the others do not move up.
    let person = m["people"].as_object_mut().unwrap().values_mut().next();
    let pack = person.unwrap()["pack"].as_array_mut().unwrap();
    pack.insert(0, serde_json::json!({ "id": "I99", "count": 3 }));
    std::fs::write(&file, serde_json::to_vec(&all).unwrap()).unwrap();
    let (w, s) = open();
    let after = gear(&s);
    assert_eq!(after, before);
    let names = (after.pack.iter()).map(|t| ITEMS[usize::from(t.item)].name);
    assert!(names.eq([
        "Bronze pickaxe",
        "Iron axe",
        "Adamant chisel",
        "Bronze kettle helm",
        "Log",
        "Inferno page",
        "Jade",
        "Feather",
        "Adamant arrowheads"
    ]));
    w.close(&s);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("I99"));
}
