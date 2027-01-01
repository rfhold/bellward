//! `world give` puts one thing into a saved character, while the world is closed.
#![cfg(feature = "minds")]
use bellward_effects::{
    link::{World, sheet::NEWCOMER},
    sim::{
        Server,
        items::{self, Gear, NECKLACE, PACK_SLOTS, THREEFOLD},
    },
};
use std::{path::Path, process::Command};

fn gear(s: &Server, who: &str) -> Gear {
    let play = s.snapshot().play.as_ref().unwrap();
    let f = play.fighters.iter().find(|f| f.name == who).unwrap();
    f.gear.clone()
}
/// Whether it went well, and what it said.
fn world(args: &[&str]) -> (bool, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_world"));
    let out = c.args(args).output().unwrap();
    let said = String::from_utf8([out.stdout, out.stderr].concat()).unwrap();
    (out.status.success(), said)
}
fn open() -> (World, Server) {
    World::open("yard", "test", 0, true).unwrap()
}

#[test]
fn a_thing_is_given_saved_and_still_worn() {
    // The data folder belongs to a process, so the test runs again in one of its own.
    if std::env::var_os("GIVE_APART").is_none() {
        let data = format!("/tmp/opencode/bellward-give-{}", std::process::id());
        std::fs::create_dir_all(&data).unwrap();
        let out = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "a_thing_is_given_saved_and_still_worn",
                "--nocapture",
            ])
            .env("GIVE_APART", "1")
            .env("XDG_DATA_HOME", &data)
            .output()
            .unwrap();
        std::fs::remove_dir_all(&data).unwrap();
        let text = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{text}");
        return;
    }
    let refused = |args: &[&str], why: &str| {
        let (good, said) = world(args);
        assert!(!good && said.contains(why), "{args:?}: {said}");
    };
    let given = |args: &[&str], place: &str| {
        let (good, said) = world(args);
        assert!(good && said.contains(place), "{args:?}: {said}");
    };
    refused(&["give", "yard", NEWCOMER, "Q08"], "there is no world yard");
    assert!(world(&["add", "yard", "Ash"]).0);
    refused(&["give", "yard", "Ash", "Q08"], "has not been in yard yet");

    let (w, s) = open();
    let before = [NEWCOMER, "Ash"].map(|who| gear(&s, who));
    refused(&["give", "yard", NEWCOMER, "Q08"], "yard is held by");
    refused(&["admin", "yard", NEWCOMER], "yard is held by");
    w.close(&s);

    refused(&["admin", "yard", "Yew"], "Nobody called Yew");
    for relic in items::RELICS {
        refused(&["give", "yard", "Ash", relic], "world admin");
    }
    refused(&["give", "yard", "Ash", items::SEAL], "Only guards");
    given(&["admin", "yard"], "Nobody");
    given(&["admin", "yard", NEWCOMER], "Possession tablet");
    given(&["admin", "yard", NEWCOMER], "Wisp lantern");
    given(&["admin", "yard"], "Bram has the mark");
    for _ in 0..2 {
        let (w, s) = open();
        for relic in items::RELICS {
            let i = items::index(relic).unwrap();
            assert_eq!(gear(&s, NEWCOMER).count(i), 1);
            assert_eq!(gear(&s, "Ash").count(i), 0);
        }
        w.close(&s);
    }
    given(&["admin", "yard", NEWCOMER, "off"], "lost the mark");
    given(&["admin", "yard"], "Nobody");
    refused(&["give", "yard", NEWCOMER], "world give NAME");
    refused(&["give", "yard", NEWCOMER, "Q99"], "no item Q99");
    refused(&["give", "yard", "Yew", "Q08"], "Nobody called Yew");
    refused(&["give", "yard", "player", "Q08"], "Nobody called player");
    given(&["give", "yard", NEWCOMER, "Q08"], "Bram wears it");
    given(
        &["give", "yard", "Ash", "threefold", "pendant"],
        "Ash wears it",
    );
    // Nothing that is worn makes room for it.
    given(
        &["give", "yard", "Ash", "Moon pendant"],
        "Ash has it in the pack",
    );

    let id = |id: &str| items::index(id).unwrap();
    let (w, s) = open();
    for (who, before) in [NEWCOMER, "Ash"].into_iter().zip(before) {
        let mut now = gear(&s, who);
        assert_eq!(now.item(NECKLACE).unwrap().id, THREEFOLD, "{who}");
        now.worn[NECKLACE] = None;
        let moon = now.count(id("Q06"));
        assert_eq!(moon, u16::from(who == "Ash"));
        now.pack.retain(|t| t.item != id("Q06"));
        assert!(now == before, "{who} has other things than before");
    }
    w.close(&s);
    let (w, s) = open();
    assert_eq!(gear(&s, NEWCOMER).item(NECKLACE).unwrap().id, THREEFOLD);
    let room = PACK_SLOTS - gear(&s, NEWCOMER).pack.len();
    w.close(&s);

    let data = std::env::var("XDG_DATA_HOME").unwrap();
    let file = Path::new(&data).join("bellward/worlds/yard/world.json");
    for _ in 0..room {
        given(&["give", "yard", NEWCOMER, "Q07"], "in the pack");
    }
    let full = std::fs::read(&file).unwrap();
    refused(
        &["give", "yard", NEWCOMER, "Q07"],
        "The pack of Bram is full",
    );
    assert!(full == std::fs::read(&file).unwrap());
}
