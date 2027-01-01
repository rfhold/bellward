//! The ground round buildings: soil at walls, paths, beds and the map that the shader reads.
use bellward_effects::{
    build::{
        CELL, Plan, Recipe, TOWN,
        grounds::{fade, patches, pave, stones},
        land::{LAND, Land, SOILS, Shape, doors, floors, metres, rim},
        plan::covers,
        resolve,
        yard::SQUARE,
    },
    wear,
};
use glam::{Vec2, vec2, vec3};

fn read(text: &str) -> Plan {
    Plan::parse(text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}
#[test]
fn soil_meets_every_outer_wall_and_leaves_the_doors_open() {
    for place in TOWN.iter().filter(|p| p.is_building()) {
        // Solid walls hold the ground off as rooms do.
        let plan = place.site.plan.whole();
        let Some(ground) = plan.storeys.first() else {
            continue;
        };
        let banks: Vec<_> = place
            .house
            .parts
            .iter()
            .filter_map(|p| match &p.recipe {
                Recipe::Bank(bank) => Some((p, bank)),
                _ => None,
            })
            .collect();
        for (e, _) in rim(ground)
            .iter()
            .filter(|(e, _)| ground.walls.contains_key(e))
        {
            let middle = (metres(e.0) + metres(e.1)) / 2.;
            let held = banks.iter().any(|(p, bank)| {
                let along = glam::Quat::from_rotation_y(p.turn) * vec3(1., 0., 0.);
                let off = middle - vec2(p.at.x, p.at.z);
                let x = off.dot(vec2(along.x, along.z));
                let near = (off - vec2(along.x, along.z) * x).length() < 0.02;
                near && x > 0. && x < bank.length as f32 / 100.
            });
            assert!(held, "{} has a bare wall at {e:?}", place.name);
        }
        let gaps: usize = banks.iter().map(|b| b.1.gaps.len()).sum();
        let walled = doors(ground).len();
        assert_eq!(gaps, walled, "{} has doors behind soil", place.name);
    }
}

#[test]
fn soil_goes_round_corners() {
    let ends = |text: &str| {
        let house = resolve(&read(text));
        let mut out: Vec<[i8; 2]> = house
            .parts
            .iter()
            .filter_map(|p| match &p.recipe {
                Recipe::Bank(bank) => Some(bank.ends),
                _ => None,
            })
            .collect();
        out.sort_unstable();
        out
    };
    assert_eq!(
        ends("storey\n room plank field 0,0 3,0 3,3 0,3"),
        [[2, 2]; 4]
    );
    // One inner corner, shared by two sides.
    let l = ends("storey\n room plank field 0,0 4,0 4,2 2,2 2,4 0,4");
    assert_eq!(l, [[-2, 2], [2, -2], [2, 2], [2, 2], [2, 2], [2, 2]]);
    let eight = ends("storey\n room plank field 1,0 2,0 3,1 3,2 2,3 1,3 0,2 0,1");
    assert_eq!(eight, [[1, 1]; 8]);
    // Two sides and two ends.
    assert_eq!(ends("storey\n wall field 0,0 3,0"), [[2, 2]; 4]);
}

#[test]
fn the_map_knows_walls_paths_and_open_ground() {
    let plan = read(
        "path gravel 2 0,6 6,6\nbed flowers stones 8,0 10,0 10,2 8,2\nstorey\n room plank field 0,0 3,0 3,3 0,3\n",
    );
    let mut land = Land::new(Vec2::splat(-10.), Vec2::splat(30.));
    land.building(&plan, |p| p);
    land.lay(&patches(&plan, |p| p));
    let at = |x: f32, z: f32| land.at(vec2(x, z) * CELL);
    assert!(at(1.5, 3.15)[0] < 0.7, "trodden at the wall");
    assert!(at(1.5, 1.5)[3] <= 0., "on the floor");
    assert!(at(3., 6.)[1] < -0.4 && at(3., 6.)[0] < 0.7, "on the gravel");
    assert!(at(9., 1.)[2] < 0. && at(9., 1.)[1] > 1., "in the bed");
    assert!(at(12., 12.).iter().all(|d| *d > 3.9), "open ground");
}

#[test]
fn paths_wander_but_still_arrive() {
    let plan = read("path dirt 2 0,0 10,0\npath dirt 2 10,0 10,8\n");
    let mut all = patches(&plan, |p| p);
    fade(&mut all, &[]);
    assert_eq!(all[0].fades, [true, false], "one end meets the other path");
    assert_eq!(all[1].fades, [false, true]);
    let width = |x: f32| {
        let wide = |side: f32| {
            let mut z = 0.;
            while all[0].distance(vec2(x, z * side)) < 0. && z < 4. {
                z += 0.02;
            }
            z
        };
        wide(1.) + wide(-1.)
    };
    let widths: Vec<f32> = (4..16).map(|x| width(x as f32)).collect();
    let low = widths.iter().copied().fold(f32::MAX, f32::min);
    let high = widths.iter().copied().fold(0., f32::max);
    assert!(high - low > 0.3, "as wide everywhere: {widths:?}");
    // Never cut in two, never a field.
    assert!(low > 0.9 && high < 3.4, "{widths:?}");
    assert!(all[0].distance(vec2(20., 0.)) < 0., "it reaches the corner");
}

#[test]
fn only_the_road_crosses_the_field_for_rule_tests() {
    for x in -21..=16 {
        for z in -21..=21 {
            let [_, gravel, mulch, building] = LAND.at(vec2(x as f32, z as f32));
            assert!(gravel.min(mulch).min(building) > 1.5, "{x} {z}");
        }
    }
    // Turf in the wild, a path in the village.
    assert!(wear(vec2(-30., -40.)) > 1. && LAND.at(vec2(44., 1.))[0] < 0.7);
}

#[test]
fn stones_leave_room_for_buildings_beds_and_each_other() {
    let ground = TOWN.iter().find(|p| !p.is_building()).unwrap();
    let all = stones(&ground.house.parts);
    assert!(all.len() > 500, "{} stones", all.len());
    for b in TOWN.iter().filter(|b| b.is_building()) {
        let Some(storey) = b.site.plan.storeys.first() else {
            continue;
        };
        let laid = floors(storey);
        for (_, p) in &all {
            let at = b.site.to_plan(*p) / CELL;
            assert!(!covers(&laid, at), "a stone lies in {} at {p}", b.name);
        }
    }
    // Every outline of a cut stone, against the middle of every other one.
    let mut found: Vec<(Vec2, Vec<Vec2>)> = vec![];
    for part in &ground.house.parts {
        if let Recipe::Paving(q) = &part.recipe {
            let low = vec2(part.at.x, part.at.z);
            for (_, _, shape) in &q.cut {
                let shape: Vec<Vec2> = shape
                    .iter()
                    .map(|p| low + vec2(p[0] as f32, p[1] as f32) / 100.)
                    .collect();
                found.push((shape.iter().sum::<Vec2>() / shape.len() as f32, shape));
            }
        }
    }
    assert!(found.len() > 200, "{} cut stones", found.len());
    for (i, (_, shape)) in found.iter().enumerate() {
        let area = Shape::Area(shape.clone());
        for (k, (middle, _)) in found.iter().enumerate() {
            let on = i != k && middle.distance(shape[0]) < 2. && area.distance(*middle) < 0.;
            assert!(!on, "two stones at {middle}");
        }
    }
}

fn paved(text: &str) -> Vec<bellward_effects::build::resolve::Part> {
    pave(&patches(&read(text), |p| p), &[])
}
#[test]
fn full_squares_of_paving_share_a_mesh() {
    let parts = paved("yard cobbles 0,0 16,0 16,16 0,16");
    let inner = |v: f32| (SQUARE..32. - SQUARE * 2.5).contains(&v);
    let inner: Vec<_> = parts
        .iter()
        .filter(|p| inner(p.at.x) && inner(p.at.z))
        .collect();
    assert!(inner.len() >= 16, "{}", inner.len());
    assert!(inner.iter().all(|p| p.recipe == inner[0].recipe));
}

#[test]
fn every_soil_makes_a_path_and_bad_ones_are_named() {
    for (name, _) in SOILS {
        let bare = matches!(name, "grass" | "mulch" | "tilled");
        let parts = paved(&format!("path {name} 1.6 0,0 3,1 6,0"));
        assert_eq!(parts.is_empty(), bare, "{name}");
    }
    for bad in [
        "path lava 1 0,0 1,1",
        "path dirt 1 0,0",
        "yard planks 0,0 3,0 3,3",
        "bed flowers 0,0 4,0 4,4 3,1",
        "bed cacti 0,0 4,0 4,4",
        "ground marble",
    ] {
        assert!(Plan::parse(bad).is_err(), "{bad}");
    }
}
