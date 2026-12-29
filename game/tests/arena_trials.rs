#![cfg(feature = "minds")]

use bellward_effects::bots::arena::trial::*;
use std::{collections::BTreeSet, process::Command};

fn duel() -> Match {
    Match {
        scene: Scene::Field,
        sides: vec![vec!["fighter".into()], vec!["fighter".into()]],
        seed: 731,
        start: vec![1, 2],
        ticks: 90,
    }
}

#[test]
fn same_seed_repeats_and_drift_has_a_tick() {
    let m = duel();
    let old = Policy::Rust("fighter".into());
    let a = record(&m, &old, 1).unwrap();
    let mut b = record(&m, &old, 2).unwrap();
    assert_eq!(divergence(&a, &b), None);
    replay(&a).unwrap();
    b.frames[16].pads[0].movement = glam::vec2(0.33, -0.77);
    assert_eq!(divergence(&a, &b), Some(17));
    assert_eq!(replay(&b).unwrap_err(), "divergence at tick 17");
    b.frames.truncate(3);
    assert_eq!(replay(&b).unwrap_err(), "missing input at tick 4");
    b.fixture.start.reverse();
    assert_eq!(divergence(&a, &b), Some(0));
}

#[test]
fn all_starts_move_each_team_through_each_seat() {
    let mut m = duel();
    m.sides.push(vec!["healer".into()]);
    m.ticks = 10;
    let mut seats = BTreeSet::new();
    let orders = starts(3).unwrap();
    assert_eq!(orders.iter().collect::<BTreeSet<_>>().len(), 6);
    for start in orders {
        m.start = start;
        let a = record(&m, &Policy::Rust("fighter".into()), 1).unwrap();
        let spawn = serde_json::to_value(&a.spawn).unwrap();
        let mut places = BTreeSet::new();
        for (i, &side) in m.start.iter().enumerate() {
            assert_eq!(a.outcome.people[i].side, side);
            places.insert(spawn[i]["at"].to_string());
            if side == 1 {
                seats.insert(spawn[i]["at"].to_string());
            }
        }
        assert_eq!(places.len(), 3);
        replay(&a).unwrap();
    }
    assert_eq!(seats.len(), 3);
    m.start = vec![1, 1, 3];
    assert!(record(&m, &Policy::Rust("fighter".into()), 1).is_err());
}

#[test]
fn sixteen_brains_repeat_with_two_workers() {
    let mut m = duel();
    m.sides = vec![vec!["fighter".into(); 8]; 2];
    m.ticks = 30;
    let policy = Policy::Rust("swordsman".into());
    let a = record(&m, &policy, 1).unwrap();
    let b = repeat(&m, &policy, 2).unwrap();
    assert!(b.decisions.is_empty());
    assert!(a.decisions.iter().any(|d| d.len() == 2));
    assert_eq!(divergence(&a, &b), None);
}

#[test]
fn saved_wall_scripts_and_replay_through_cli() {
    let arena = env!("CARGO_BIN_EXE_arena");
    let output = Command::new(arena)
        .args(["trial", "../offline/wall.json"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(!text.contains("while true"));
    let rounds: Vec<Tape> = text
        .lines()
        .map(|line| {
            let mut row: serde_json::Value = serde_json::from_str(line).unwrap();
            serde_json::from_value(row["tape"].take()).unwrap()
        })
        .collect();
    assert_eq!(rounds.len(), 4);
    for pair in rounds.chunks_exact(2) {
        assert_eq!(pair[0].spawn, pair[1].spawn);
        assert_eq!(pair[0].faults + pair[1].faults, 0);
        assert!(pair.iter().all(|t| t.fallback_ticks.is_empty()));
        assert!(divergence(&pair[0], &pair[1]).is_some_and(|t| t > 0));
    }
    assert!(
        rounds
            .iter()
            .any(|t| t.outcome.people.iter().any(|p| p.damage > 0.))
    );
    let path = std::env::temp_dir().join(format!("arena-{}.jsonl", std::process::id()));
    let mut file = std::fs::File::create_new(&path).unwrap();
    std::io::Write::write_all(&mut file, text.as_bytes()).unwrap();
    let result = Command::new(arena)
        .arg("replay")
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
