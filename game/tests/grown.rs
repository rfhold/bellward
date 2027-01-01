//! What grows, lies and lives in the world stays where it was. Saved worlds find their trees by
//! place, so nothing may move because something new was built.
//!
//! `tests/data/grown.txt` holds the world as it was before there were teleport circles. To write it
//! anew after a change that is meant: `WRITE_GROWN=1 cargo test --release --test grown`.
mod fixed;
use bellward_effects::{
    sim::{
        Body, Server,
        items::ITEMS,
        start,
        teleport::{CLEAR, rings},
    },
    terrain::TERRAIN,
};
use glam::vec2;
use std::fmt::Write;

const FILE: &str = "tests/data/grown.txt";

/// Trees and boulders in their order, then spots, goods, herds and where the animals begin.
fn world() -> String {
    let mut out = String::new();
    for (at, kind) in start::GROWN.iter() {
        let name = if *kind == Body::Rock { "rock" } else { "tree" };
        writeln!(out, "{name} {} {}", at.x, at.y).unwrap();
    }
    for (sort, at) in &TERRAIN.spots {
        writeln!(out, "spot {} {} {}", sort.slug(), at.x, at.y).unwrap();
    }
    for l in start::goods(fixed::numbers()) {
        let id = ITEMS[usize::from(l.item)].id;
        writeln!(
            out,
            "good {id} {} {} {} {}",
            l.count, l.at.x, l.at.y, l.lift
        )
        .unwrap();
    }
    for (kind, count, at, reach, _) in &TERRAIN.herds {
        let name = kind.name();
        writeln!(out, "herd {name} {count} {} {} {reach}", at.x, at.y).unwrap();
    }
    let server = Server::world();
    for a in &server.snapshot().actors {
        if let Body::Beast(kind) = a.kind {
            writeln!(out, "beast {} {} {}", kind.name(), a.at.x, a.at.y).unwrap();
        }
    }
    out
}

/// The castle grew from 28 x 24 to 40 x 32 metres, toward the open meadow in the east, and two short
/// paths lead from its postern to the roads. What grew there made room.
fn under_the_castle(at: glam::Vec2) -> bool {
    at.cmpgt(vec2(93., -29.)).all() && at.cmplt(vec2(124., 18.)).all()
}
/// River road keeps its trees apart from paths and circles. Only two kinds of stone moved.
#[test]
fn nothing_moved() {
    let now = world();
    if std::env::var_os("WRITE_GROWN").is_some() {
        std::fs::write(FILE, now).unwrap();
        return;
    }
    let old = std::fs::read_to_string(FILE).unwrap();
    let moved: std::collections::HashSet<_> = old
        .lines()
        .filter_map(|l| {
            l.strip_prefix("spot basalt ")
                .or_else(|| l.strip_prefix("spot greenstone "))
        })
        .collect();
    assert_eq!(moved.len(), 22);
    // This one lay on the floor of the old castle, and lies on a floor of the new one.
    let lay = "good K03 1 83.902954 11.470348 0.1";
    assert!(!now.lines().any(|l| l == lay));
    let old = old.replace(&format!("{lay}\n"), "");
    let relocated = |line: &&str| {
        ["spot basalt ", "spot greenstone ", "rock "]
            .iter()
            .any(|prefix| {
                line.strip_prefix(prefix)
                    .is_some_and(|place| moved.contains(place))
            })
    };
    let cleared = |line: &&str| {
        let mut words = line.split(' ');
        let grows = matches!(words.next(), Some("tree" | "rock"));
        let mut number = || words.next().unwrap().parse().unwrap();
        grows && {
            let at = vec2(number(), number());
            let [low, high] = TERRAIN.grove;
            at.cmplt(low).any()
                || at.cmpgt(high).any()
                || rings().iter().any(|c| c.at.distance(at) <= CLEAR)
                || TERRAIN.trail(at) < 1.2
                || under_the_castle(at)
        }
    };
    let (changed, others): (Vec<_>, Vec<_>) = old.lines().partition(relocated);
    assert_eq!(changed.len(), 44);
    let (gone, stay): (Vec<_>, Vec<_>) = others.into_iter().partition(cleared);
    let present: std::collections::HashSet<_> = now.lines().collect();
    for line in changed {
        assert!(!present.contains(line), "still in River road: {line}");
    }
    let lost = gone.iter().filter(|l| !present.contains(**l)).count();
    println!("{lost} outside River road or under a path or circle");
    let mut current = now.lines();
    for old in stay {
        assert!(current.any(|l| l == old), "moved or missing: {old}");
    }
}
