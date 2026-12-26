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
        teleport::{CIRCLES, CLEAR},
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
    for (kind, count, at, reach) in &TERRAIN.herds {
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

/// The trees and boulders where a circle was built are gone. All others are the same ones, in the
/// same order. Goods may be added, but none that lay there may be missing.
#[test]
fn nothing_moved() {
    let now = world();
    if std::env::var_os("WRITE_GROWN").is_some() {
        std::fs::write(FILE, now).unwrap();
        return;
    }
    let old = std::fs::read_to_string(FILE).unwrap();
    let cleared = |line: &&str| {
        let mut words = line.split(' ');
        let grows = matches!(words.next(), Some("tree" | "rock"));
        let mut number = || words.next().unwrap().parse().unwrap();
        grows && {
            let at = vec2(number(), number());
            CIRCLES.iter().any(|c| c.at.distance(at) <= CLEAR)
        }
    };
    let (gone, stay): (Vec<_>, Vec<_>) = old.lines().partition(cleared);
    println!("gone: {gone:?}");
    assert!(gone.len() <= CIRCLES.len(), "{gone:?}");

    let is_good = |l: &&str| l.starts_with("good ");
    let (old_goods, stay): (Vec<_>, Vec<_>) = stay.into_iter().partition(is_good);
    let (goods, now): (Vec<_>, Vec<_>) = now.lines().partition(is_good);
    for (i, (old, now)) in stay.iter().zip(&now).enumerate() {
        assert_eq!(old, now, "line {i}");
    }
    assert_eq!(stay.len(), now.len());
    let mut goods = goods.into_iter();
    for old in old_goods {
        assert!(goods.any(|g| g == old), "{old} is gone");
    }
}
