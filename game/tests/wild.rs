//! The homes of herds: what lies there stands on dry, free ground, and neighbors differ.
use bellward_effects::terrain::{Site, TERRAIN};
use std::collections::HashMap;

/// The landmarks at a home, by name.
fn home(at: glam::Vec2, radius: f32) -> Vec<&'static str> {
    let mut all: Vec<_> = (TERRAIN.landmarks.iter())
        .filter(|m| m.at.distance(at) < radius)
        .map(|m| match m.site {
            Site::Local(i, _) => TERRAIN.models[i].name.as_str(),
            Site::SunRock => "sun-rock",
            Site::Urn => "urn",
            Site::Caravan => "caravan",
            Site::Tomb => "tomb",
        })
        .collect();
    all.sort_unstable();
    all
}

#[test]
fn what_lies_at_a_home_stands_dry_and_beside_the_road() {
    let mut wrong = vec![];
    for m in &TERRAIN.landmarks {
        let Site::Local(i, _) = m.site else { continue };
        let name = &TERRAIN.models[i].name;
        if !name.starts_with("wild-") {
            continue;
        }
        let r = m.radius();
        let wet = TERRAIN.shore(m.at) > -0.6 * r - 0.4;
        let road = TERRAIN.trail(m.at) < 0.5 * r;
        let spot = TERRAIN
            .spots
            .iter()
            .any(|(_, p)| p.distance(m.at) < r + 1.5);
        let cliff = TERRAIN.cliff(m.at).is_some();
        if wet || road || spot || cliff {
            wrong.push(format!(
                "BAD {name} {},{} wet {wet} road {road} spot {spot} cliff {cliff}",
                m.at.x, m.at.y
            ));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn no_two_homes_of_a_kind_look_the_same() {
    let mut seen: HashMap<_, Vec<_>> = HashMap::new();
    for h in &TERRAIN.habitats {
        let things = home(h.at, h.radius);
        let others = seen.entry(format!("{:?}", h.haunt)).or_default();
        for (at, other) in others.iter() {
            assert!(
                *other != things || things.is_empty(),
                "{:?} at {at} and {} both have {things:?}",
                h.haunt,
                h.at
            );
        }
        others.push((h.at, things));
    }
    assert!(TERRAIN.habitats.len() > 80);
}
