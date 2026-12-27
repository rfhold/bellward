//! Facts come from the same pads and world that play uses.
#![cfg(feature = "minds")]

use bellward_effects::{
    bots::{Bots, Temper},
    link::{
        facts::Facts,
        script::{Script, Shared},
    },
    sim::{Action, Beast, Button, Pad, Part, Server, Spell, items::Pick, start::START},
};
use bellward_mind::{Draft, Mind};
use glam::{Vec2, vec2};
use serde_json::Value;
use std::{
    fs,
    io::{BufRead, BufReader},
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicU32, Ordering},
};

struct Trial(PathBuf);
impl Trial {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "bellward-facts-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn path(&self) -> PathBuf {
        self.0.join("facts.jsonl")
    }
    fn start(&self, s: &mut Server) -> Facts {
        Facts::create(self.path(), s).unwrap()
    }
    fn check(&self, missing: u64) -> Vec<Value> {
        let path = self.path();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let rows: Vec<Value> = fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(rows[0]["event"], "start");
        assert_eq!(rows[0]["rate"], 60);
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row["seq"], i + 1);
            assert!(i == 0 || row["tick"].as_u64() >= rows[i - 1]["tick"].as_u64());
            for private in [
                "player", "admin", "script", "author", "token", "text", "address",
            ] {
                assert!(row.get(private).is_none(), "{private}: {row}");
            }
        }
        let end = rows.last().unwrap();
        assert_eq!(end["event"], "finish");
        assert_eq!(end["unexplained"], missing);
        rows
    }
}
impl Drop for Trial {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn part(name: &str, at: Vec2, kit: &[&'static str]) -> Part {
    Part {
        name: name.into(),
        at,
        dir: Vec2::X,
        human: 0,
        kit: kit.to_vec(),
        runes: 100,
        skills: Default::default(),
    }
}
fn duel(gap: f32, gear: &[&'static str]) -> Server {
    Server::crowd(
        35,
        &[
            part("Birch", Vec2::ZERO, gear),
            part("Elm", Vec2::X * gap, &[]),
        ],
    )
}
fn aim(at: Vec2, action: Option<Action>) -> Pad {
    Pad {
        action,
        aim: at,
        ground: at,
        power: 1,
        ..Default::default()
    }
}

#[test]
fn a_full_meal_fades_in_the_body_and_the_wisp_without_unexplained_losses() {
    use bellward_effects::sim::{food, items};
    let mut s = duel(3., &["T30"]);
    assert!(s.stage().1.mark(0, true));
    let start = s.snapshot().actors[0].hp;
    let trial = Trial::new();
    let mut log = trial.start(&mut s);
    for t in 0..=food::LASTS {
        let pick = match t {
            0 => Some(Pick::Drink(items::index("T30").unwrap())),
            30 | 300 => Some(Pick::Wisp { dark: false }),
            _ => None,
        };
        log.step(
            &mut s,
            &[
                Pad {
                    pick,
                    ..Default::default()
                },
                Pad::default(),
            ],
        )
        .unwrap();
        if t == 100 || t == 301 {
            assert_eq!(s.snapshot().controlled().wisp.is_some(), t == 100);
        }
    }
    log.finish(&mut s).unwrap();
    assert_eq!(s.snapshot().actors[0].hp, start);
    let rows = trial.check(0);
    assert!(
        rows.iter()
            .any(|r| r["event"] == "ate" && r["who"] == "Birch")
    );
    let mut loss = 0.;
    for r in rows.iter().filter(|r| r["event"] == "hurt") {
        assert_eq!(r["via"], "fade", "{r}");
        assert_eq!(r["who"], "Birch");
        loss += r["amount"].as_f64().unwrap();
    }
    assert!((loss - 10.).abs() < 0.0001, "{loss}");
}

#[test]
fn mounted_healing_names_the_recipient_and_who_spent_the_supplies() {
    use bellward_effects::sim::mounts::Order;
    let mut s = duel(1.8, &["T01", "Z38"]);
    s.loose(Beast::Donkey, &[1]);
    let (a, p) = s.stage();
    p.fighters[1].mount.get_or_insert_with(Box::default).owner = "Birch".into();
    a[1].hp = 0.;
    let trial = Trial::new();
    let mut log = trial.start(&mut s);
    for t in 0..=190 {
        let order = match t {
            1 => Some(Order::Revive(1)),
            5 => Some(Order::Care(1)),
            188 => Some(Order::Feed(1)),
            _ => None,
        };
        log.step(
            &mut s,
            &[Pad {
                pick: order.map(Pick::Mount),
                ..Default::default()
            }],
        )
        .unwrap();
    }
    log.finish(&mut s).unwrap();
    let rows = trial.check(0);
    let heals: Vec<_> = rows.iter().filter(|r| r["event"] == "heal").collect();
    assert_eq!(heals.len(), 3, "{heals:?}");
    for (r, via) in heals.iter().zip(["revive_mount", "mount", "feed"]) {
        assert_eq!(r["by"], "Birch");
        assert!(r["who"].as_str().unwrap().starts_with("donkey#"));
        assert_eq!(r["via"], via);
    }
    assert_eq!(heals[1]["amount"], 8.);
    assert_eq!(heals[2]["amount"], 25.);
    for name in ["Wheat", "Health potion"] {
        assert!(
            rows.iter()
                .any(|r| r["item"] == name && r["count"] == 1 && r["who"] == "Birch")
        );
    }
}

#[test]
fn the_fatal_blow_names_the_attacker_weapon_skill_and_level() {
    for (action, kit, gap, weapon, skill) in [
        (
            Action::Sword,
            &["A01"][..],
            1.2,
            Some("Bronze short sword"),
            "Strength",
        ),
        (
            Action::Bow,
            &["C01", "D01"][..],
            5.,
            Some("Yew bow"),
            "Archery",
        ),
        (Action::Punch, &[][..], 0.91, None, "Strength"),
    ] {
        let mut s = duel(gap, kit);
        s.stage().0[1].hp = 2.;
        let trial = Trial::new();
        let mut log = trial.start(&mut s);
        for tick in 0..105 {
            log.step(
                &mut s,
                &[
                    aim(Vec2::X * gap, (tick < 60).then_some(action)),
                    Pad::default(),
                ],
            )
            .unwrap();
        }
        log.finish(&mut s).unwrap();
        let rows = trial.check(0);
        let stock = rows.iter().find(|r| r["event"] == "stock").unwrap();
        if let Some(weapon) = weapon {
            assert_eq!(stock["items"][weapon], 1);
        }
        assert_eq!(stock["items"]["Arcane rune"], 100);
        let hits: Vec<_> = rows
            .iter()
            .filter(|r| r["event"] == "hurt" || r["event"] == "death")
            .collect();
        assert_eq!(hits.len(), 2, "{hits:?}");
        assert_eq!(hits[0]["amount"], 2.);
        assert_eq!(hits[0]["hp"], 0.);
        assert_eq!(hits[1]["event"], "death");
        assert!(hits[1].get("amount").is_none());
        for hit in hits {
            assert_eq!(hit["by"], "Birch");
            assert_eq!(hit["who"], "Elm");
            assert_eq!(hit["weapon"].as_str(), weapon, "{hit}");
            assert_eq!(hit["skill"], skill);
            assert_eq!(hit["level"], rows[1]["levels"][skill]);
        }
    }
}

#[test]
fn a_script_that_never_sets_out_still_lacks_a_tool_and_materials() {
    let text = r#"
for _, name in {"Hemp rope", "Health potion", "Health potion", "Gold bar"} do
    local ok, why = make(name)
    print(ok, why)
end
wait(999)
"#;
    let mut s = Server::river(&[part("Birch", START, &[])]);
    s.stage().1.fighters[0].gear = Default::default();
    let at = s.snapshot().actors[0].at;
    let mut mind = Mind::new(1);
    mind.change(Draft::new(text).unwrap(), "", 0.);
    let lead = Shared::new(mind, 0.);
    let mut bots = Bots::default();
    bots.add(0, Temper::default(), 1, Box::new(Script::new(lead.clone())));
    let trial = Trial::new();
    let mut log = trial.start(&mut s);
    for _ in 0..180 {
        let pads = bots.pads(s.snapshot());
        assert!(pads[0].make.is_none());
        log.step(&mut s, &pads).unwrap();
    }
    log.finish(&mut s).unwrap();
    assert_eq!(s.snapshot().actors[0].at, at);
    let lead = lead.lock();
    assert!(lead.failures.is_empty(), "{:?}", lead.failures);
    let lines: Vec<_> = lead.mind.lines().map(|l| l.text.as_str()).collect();
    assert_eq!(
        lines,
        [
            "false needs a needle",
            "false needs 2 Heartleaf",
            "false needs 2 Heartleaf",
            "false needs Smithing 25"
        ]
    );
    let rows = trial.check(0);
    let lacks: Vec<_> = rows
        .iter()
        .filter(|r| r["event"] == "lack")
        .map(|r| (r["item"].as_str().unwrap(), r["count"].as_u64().unwrap()))
        .collect();
    assert_eq!(lacks, [("needle", 1), ("Heartleaf", 2), ("Heartleaf", 2)]);
}

#[test]
fn a_bite_and_its_later_poison_both_name_the_spider() {
    let mut s = duel(1.2, &[]);
    s.become_beast(Beast::Spider);
    let trial = Trial::new();
    let mut log = trial.start(&mut s);
    for t in 0..180 {
        let mut pad = aim(Vec2::X * 1.2, None);
        pad.press = (t == 0).then_some(Button::Left);
        log.step(&mut s, &[pad, Pad::default()]).unwrap();
    }
    log.finish(&mut s).unwrap();
    let rows = trial.check(0);
    let spider = &rows[1]["who"];
    let wounds: Vec<_> = rows.iter().filter(|r| r["event"] == "hurt").collect();
    assert!(wounds.len() >= 2, "{wounds:?}");
    assert_eq!(wounds[0]["via"], "melee");
    assert_eq!(wounds[1]["via"], "poison");
    for w in wounds {
        assert_eq!(&w["by"], spider);
        assert_eq!(w["who"], "Elm");
        assert_eq!(w["cause"], "bite");
        assert!(w["skill"].is_null() && w["weapon"].is_null());
    }
}

#[test]
fn water_carries_a_strike_and_its_caster() {
    let pond = vec2(1., -6.);
    let mut s = Server::crowd(
        35,
        &[
            part("Birch", Vec2::ZERO, &[]),
            part("Elm", pond + Vec2::X * 3., &[]),
        ],
    );
    s.endless(0, true);
    let trial = Trial::new();
    let mut log = trial.start(&mut s);
    for t in 0..90 {
        log.step(
            &mut s,
            &[
                aim(pond, (t == 0).then_some(Action::Cast(Spell::Strike))),
                Pad::default(),
            ],
        )
        .unwrap();
    }
    log.finish(&mut s).unwrap();
    let rows = trial.check(0);
    assert!(rows.iter().any(|r| r["via"] == "water"
        && r["cause"] == "strike"
        && r["by"] == "Birch"
        && r["who"] == "Elm"));
}

#[test]
fn a_potion_cannot_hide_an_unrecorded_loss_in_the_same_tick() {
    let mut s = duel(3., &["T01"]);
    let trial = Trial::new();
    let mut log = trial.start(&mut s);
    s.stage().0[0].hp -= 45.;
    log.step(
        &mut s,
        &[Pad {
            quaff: true,
            ..Default::default()
        }],
    )
    .unwrap();
    log.finish(&mut s).unwrap();
    let rows = trial.check(1);
    assert!(
        rows.iter()
            .any(|r| r["event"] == "drank" && r["item"] == "Health potion" && r["count"] == 1)
    );
    assert!(
        rows.iter()
            .any(|r| r["event"] == "heal" && r["via"] == "drink" && r["amount"] == 45.)
    );
    assert!(
        rows.iter()
            .any(|r| r["event"] == "hurt" && r["cause"] == "unexplained" && r["amount"] == 45.)
    );
}

#[test]
fn joins_departures_and_rune_transfers_follow_the_body() {
    let mut s = Server::open_to(&[part("Ash", START, &[])], 2);
    let trial = Trial::new();
    let mut log = trial.start(&mut s);
    assert_eq!(s.join(&part("Pine", START + Vec2::X * 3., &[])), Some(1));
    log.step(
        &mut s,
        &[Pad {
            pick: Some(Pick::DropSomeRunes {
                element: 0,
                count: 23,
            }),
            ..Default::default()
        }],
    )
    .unwrap();
    s.leave(1);
    for _ in 0..121 {
        log.step(&mut s, &[]).unwrap();
    }
    assert_eq!(s.join(&part("Fir", START + Vec2::X * 4., &[])), Some(1));
    log.finish(&mut s).unwrap();
    let rows = trial.check(0);
    let who: Vec<_> = rows
        .iter()
        .filter(|r| r["event"] == "join" && r["mob"].is_null())
        .map(|r| r["who"].as_str().unwrap())
        .collect();
    assert_eq!(who, ["Ash", "Pine", "Fir"]);
    assert!(
        rows.iter()
            .any(|r| r["event"] == "leave" && r["who"] == "Pine")
    );
    assert!(
        rows.iter()
            .any(|r| r["event"] == "dropped" && r["item"] == "Arcane rune" && r["count"] == 23)
    );
    assert!(
        rows.iter()
            .any(|r| r["event"] == "stock" && r["items"]["Arcane rune"] == 77)
    );
    assert!(
        rows.iter()
            .any(|r| r["event"] == "visit" && r["who"] == "Ash")
    );
}

#[test]
fn world_run_writes_a_private_log_once_and_finishes_on_shutdown() {
    let t = Trial::new();
    let world = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_world"));
        cmd.env("XDG_DATA_HOME", &t.0).env("XDG_CONFIG_HOME", &t.0);
        cmd
    };
    assert!(
        world()
            .args(["add", "trial", "Ash"])
            .output()
            .unwrap()
            .status
            .success()
    );
    let run = || {
        let mut cmd = world();
        cmd.args(["run", "trial", "--port", "0", "--facts"])
            .arg(t.path());
        cmd
    };
    let mut process = run().stdout(Stdio::piped()).spawn().unwrap();
    let mut lines = BufReader::new(process.stdout.take().unwrap()).lines();
    let line = lines.next().unwrap().unwrap();
    assert!(line.contains("runs with Ash"), "{line}");
    assert!(
        Command::new("kill")
            .args(["-TERM", &process.id().to_string()])
            .status()
            .unwrap()
            .success()
    );
    let done = process.wait().unwrap();
    assert!(done.success() && lines.any(|l| l.unwrap().contains("is saved")));
    t.check(0);
    let bytes = fs::read(t.path()).unwrap();
    assert_eq!(run().output().unwrap().status.code(), Some(2));
    assert_eq!(fs::read(t.path()).unwrap(), bytes);
}
