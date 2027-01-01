//! Buildings: plans, automatic joins, and how much an edit rebuilds.
use bellward_effects::build::{
    CELL, COURSES, House, MATERIALS, Part, Plan, Recipe, STOREY, Site, TOWN,
    material::{Family, Flue},
    outlines,
    plan::{Hole, Storey, Top, covers, way},
    props::Kind,
    resolve,
    roof::Side,
    shape,
    town::{PLANS, plan},
    wall::{Corner, Sill},
};
use glam::{Quat, Vec2, Vec3, vec2};
use std::collections::HashSet;

fn read(text: &str) -> Plan {
    Plan::parse(text).unwrap_or_else(|e| panic!("{e}\n{text}"))
}
fn corner_at(house: &House, x: f32, z: f32, level: u8) -> Vec<&Corner> {
    let here =
        |p: &&Part| vec2(p.at.x, p.at.z).distance(vec2(x, z) * 2.) < 0.01 && p.level == level;
    let corner = |p| match p {
        &Part {
            recipe: Recipe::Corner(ref c),
            ..
        } => Some(c),
        _ => None,
    };
    house.parts.iter().filter(here).filter_map(corner).collect()
}
/// Vertices are finite, normals have length, and there is something to see.
fn sound(recipe: &Recipe) {
    let mesh = recipe.mesh();
    assert!(
        !mesh.indices.is_empty() && mesh.indices.len().is_multiple_of(3),
        "{recipe:?} is empty"
    );
    for i in &mesh.indices {
        assert!((*i as usize) < mesh.corners.len());
    }
    for c in &mesh.corners {
        assert!(
            c.position.iter().all(|v| v.is_finite() && v.abs() < 80.),
            "{recipe:?}"
        );
        assert!(
            c.normal[..3].iter().any(|n| *n != 0),
            "{recipe:?} has a flat normal"
        );
    }
}

#[test]
fn every_plan_reads_and_stands_in_the_world() {
    for (name, _) in PLANS {
        let house = resolve(&plan(name).unwrap());
        assert!(!house.parts.is_empty(), "{name}");
        house.parts.iter().for_each(|p| {
            sound(&p.recipe);
            p.low.iter().for_each(sound);
        });
        // These show every kind of wall, roof and ground once and have no place in the world.
        let sheet = ["samples", "covers", "noble", "paths"].contains(name);
        assert!(
            sheet || TOWN.iter().any(|p| p.name == *name),
            "{name} stands nowhere"
        );
    }
}

#[test]
fn any_two_materials_join_side_by_side_at_a_corner_and_one_above_the_other() {
    for (i, a) in MATERIALS.iter().enumerate() {
        for (j, b) in MATERIALS.iter().enumerate().filter(|(j, _)| *j != i) {
            let (x, y) = (a.name, b.name);
            let house = resolve(&read(&format!(
                "storey\n none 0,0 1,0\n wall {x} 0,0 2,0\n wall {y} 2,0 4,0 4,2\n wall {x} 4,2 6,2\n wall {y} 5,2 5,4\n\
                 storey\n wall {y} 0,0 2,0\n"
            )));
            let owner = if a.rank > b.rank { i } else { j } as u8;
            for (px, pz) in [(2., 0.), (4., 2.)] {
                let [corner] = corner_at(&house, px, pz, 0)[..] else {
                    panic!("{x} and {y} need one piece at {px},{pz}")
                };
                assert!(
                    corner.bands.iter().all(|b| b.material == owner),
                    "{x} and {y}"
                );
                assert_eq!(
                    corner.bands.iter().map(|b| b.high - b.low).sum::<u8>(),
                    COURSES
                );
            }
            // A weaker wall butts into a stronger one; a stronger one gets a piece of its own.
            assert_eq!(
                corner_at(&house, 5., 2., 0).len(),
                usize::from(b.rank > a.rank),
                "{x} and {y}"
            );
            let sill = house.parts.iter().find_map(|p| match &p.recipe {
                Recipe::Run(run) if p.level == 1 => Some(run.sill),
                _ => None,
            });
            match (b.family, a.family) {
                (Family::Framed, _) | (_, Family::Framed) => {
                    assert_eq!(sill, Some(Sill::Beam), "{y} on {x}")
                }
                (Family::Loose, Family::Loose) => assert_eq!(sill, Some(Sill::None), "{y} on {x}"),
                _ => assert!(matches!(sill, Some(Sill::Ledge(_))), "{y} on {x}"),
            }
            house.parts.iter().for_each(|p| sound(&p.recipe));
        }
    }
}

#[test]
fn a_new_material_is_one_row() {
    // The rules for walls, roofs and joins know families and ranks, never a name.
    for (file, text) in [
        ("wall.rs", include_str!("../src/build/wall.rs")),
        ("roof.rs", include_str!("../src/build/roof.rs")),
        ("resolve.rs", include_str!("../src/build/resolve.rs")),
        ("shape.rs", include_str!("../src/build/shape.rs")),
    ] {
        for m in &MATERIALS {
            assert!(
                !text.contains(&format!("\"{}\"", m.name)),
                "{file} names {}",
                m.name
            );
        }
    }
    let ranks: HashSet<u8> = MATERIALS.iter().map(|m| m.rank).collect();
    assert_eq!(
        ranks.len(),
        MATERIALS.len(),
        "two materials with one rank could not agree on a corner"
    );
}

/// Parts of one house that the other lacks, compared as the game does: recipe and place.
fn changed(a: &House, b: &House) -> usize {
    let same = |p: &Part, q: &Part| {
        p.recipe == q.recipe && p.at.distance(q.at) < 0.001 && p.turn == q.turn
    };
    b.parts
        .iter()
        .filter(|q| !a.parts.iter().any(|p| same(p, q)))
        .count()
}
#[test]
fn an_edit_rebuilds_only_what_it_touches() {
    let text = PLANS.iter().find(|p| p.0 == "inn").unwrap().1;
    let before = resolve(&read(text));
    assert_eq!(changed(&before, &resolve(&read(text))), 0);
    for (from, to, most) in [
        ("window 0.5,4 1.5,4", "window 0.5,4", 1),
        ("rug-red-star 2.5,3.1", "rug-red-star 2.6,3.1", 1),
        // Its soil, its edging on three sides and its plants.
        ("bed herbs stones 6.9", "bed herbs stones 7.1", 12),
        ("wall hewn 2,2 2,4", "wall hewn 3,2 3,4", 4),
        // Slate is steeper, so both gables and the chimney follow the roof.
        ("roof russet", "roof slate", 4),
        ("room cobble mud 6,1", "room cobble brick 6,1", 12),
    ] {
        assert!(text.contains(from), "{from}");
        let n = changed(&before, &resolve(&read(&text.replacen(from, to, 1))));
        assert!(
            (1..=most).contains(&n),
            "{from} rebuilt {n} of {} parts",
            before.parts.len()
        );
    }
}

#[test]
fn equal_pieces_share_a_mesh_whatever_way_they_face() {
    let parts: Vec<&Part> = TOWN.iter().flat_map(|p| &p.house.parts).collect();
    let meshes: HashSet<&Recipe> = parts.iter().map(|p| &p.recipe).collect();
    assert!(
        meshes.len() * 2 < parts.len(),
        "{} meshes for {} parts",
        meshes.len(),
        parts.len()
    );
    let square = resolve(&read(
        "storey\n room plank field 0,0 3,0 3,3 0,3\n roof none",
    ));
    let corners: HashSet<&Recipe> = square
        .parts
        .iter()
        .map(|p| &p.recipe)
        .filter(|r| matches!(r, Recipe::Corner(_)))
        .collect();
    assert_eq!(corners.len(), 1);
}

#[test]
fn a_site_turns_by_any_angle_and_finds_its_way_back() {
    for turn in [0., 24., -57.3, 180., 311.] {
        let site = Site {
            plan: Plan::default(),
            at: vec2(31., -8.),
            turn,
        };
        for p in [Vec2::ZERO, vec2(4., 1.), vec2(-2.5, 7.)] {
            assert!(site.to_plan(site.to_world(p)).distance(p) < 0.001);
        }
    }
}

#[test]
fn a_long_wall_is_one_piece_whatever_way_it_runs() {
    for to in ["3,0", "3,3", "0,3", "-3,3", "3,-3", "-3,0"] {
        let house = resolve(&read(&format!("storey\n wall field 0,0 {to}\n roof none")));
        let runs = house
            .parts
            .iter()
            .filter(|p| matches!(p.recipe, Recipe::Run(_)))
            .count();
        let ends = house
            .parts
            .iter()
            .filter(|p| matches!(p.recipe, Recipe::Corner(_)))
            .count();
        assert_eq!((runs, ends), (1, 2), "a wall to {to}");
    }
}

#[test]
fn slanted_rooms_close() {
    let house = resolve(&plan("tower").unwrap());
    for level in 0..3 {
        let n = |f: fn(&Recipe) -> bool| {
            house
                .parts
                .iter()
                .filter(|p| p.level == level && f(&p.recipe))
                .count()
        };
        assert_eq!(n(|r| matches!(r, Recipe::Run(_))), 8);
        assert_eq!(n(|r| matches!(r, Recipe::Corner(_))), 8);
    }
}

#[test]
fn open_sides_get_posts_and_upper_edges_get_rails() {
    let count = |name: &str, f: fn(&Recipe) -> bool| {
        resolve(&plan(name).unwrap())
            .parts
            .iter()
            .filter(|p| f(&p.recipe))
            .count()
    };
    assert!(count("market", |r| matches!(r, Recipe::Post(_))) >= 6);
    assert_eq!(count("market", |r| matches!(r, Recipe::Beam(_))), 4);
    assert_eq!(count("market", |r| matches!(r, Recipe::Run(_))), 0);
    assert!(count("inn", |r| matches!(r, Recipe::Rail(_))) >= 3);
    assert!(
        count(
            "inn",
            |r| matches!(r, Recipe::Chimney(_, f) if *f != Flue::Inner)
        ) == 2
    );
    assert_eq!(
        count("square", |r| matches!(r, Recipe::Rail(_) | Recipe::Post(_))),
        0
    );
}

/// How many sides of all wings of a building's roofs are eaves and gables.
fn sides(text: &str) -> (usize, usize) {
    let house = resolve(&read(text));
    let of = |side| {
        let roofs = house.parts.iter().filter_map(|p| match &p.recipe {
            Recipe::Roof(roof) => Some(roof),
            _ => None,
        });
        roofs
            .flat_map(|r| &r.wings)
            .flat_map(|w| w.sides)
            .filter(|s| *s == side)
            .count()
    };
    (of(Side::Eave), of(Side::Gable))
}
#[test]
fn a_roof_finds_all_sides_of_any_rectangle() {
    for (w, d) in [(3, 3), (4, 3), (11, 4), (5, 5), (9, 5), (3, 8)] {
        let room = format!("storey\n room plank field 0,0 {w},0 {w},{d} 0,{d}\n roof slate");
        assert_eq!(sides(&room), (2, 2), "{w} by {d}");
        assert_eq!(sides(&format!("{room} hip")), (4, 0), "{w} by {d}, hip");
    }
    let step = "storey\n room plank field 0,0 5,0 5,5 0,5\n roof slate skirt\n\
                storey\n room plank field 1,1 4,1 4,4 1,4\n roof none";
    assert_eq!(sides(step), (4, 0), "a ledge of roof all round");
}

/// The highest point of all parts, in metres.
fn top(house: &House) -> f32 {
    let mut top = f32::MIN;
    for p in &house.parts {
        for c in p.recipe.mesh().corners {
            top = top.max(c.position[1] + p.at.y);
        }
    }
    top
}
#[test]
fn a_broken_wall_gets_lower_along_its_way() {
    let wall = |from: u8, to: u8| {
        let text = format!("storey\n ruin field {from} {to} 0,0 6,0\n roof none");
        resolve(&read(&text))
    };
    assert!(top(&wall(2, 2)) < top(&wall(6, 2)));
    assert!(top(&wall(1, 1)) < top(&wall(2, 2)));
    let house = wall(6, 1);
    let ends = |x: f32| {
        let mut high = 0f32;
        for p in &house.parts {
            for c in p.recipe.mesh().corners {
                if (c.position[0] + p.at.x - x).abs() < 1. {
                    high = high.max(c.position[1] + p.at.y);
                }
            }
        }
        high
    };
    assert!(ends(0.) > ends(12.) + 1., "{} {}", ends(0.), ends(12.));
}

#[test]
fn walls_and_posts_in_the_water_reach_its_bed() {
    let text = "storey\nstorey\n room plank weathered 0,0 3,0 3,2 0,2\n roof moss";
    let posts = |text: &str| {
        let house = resolve(&read(text));
        let post = |p: &&Part| matches!(p.recipe, Recipe::Post(_));
        house
            .parts
            .iter()
            .filter(post)
            .map(|p| p.at.y)
            .fold(0., f32::min)
    };
    assert_eq!(posts(text), 0.);
    assert!(posts(&format!("ground water\n{text}")) < -2.);
    let house = resolve(&read(
        "ground water\nstorey\n room plank field 0,0 3,0 3,3 0,3",
    ));
    let banks = house
        .parts
        .iter()
        .filter(|p| matches!(p.recipe, Recipe::Bank(_)));
    for bank in banks {
        let mesh = bank.recipe.mesh();
        let low = mesh
            .corners
            .iter()
            .map(|c| c.position[1])
            .fold(0., f32::min);
        assert!(low < -1.5, "{low}");
    }
}

/// A place every ten centimetres.
type Spot = (i32, i32);
fn spot(p: Vec2) -> Spot {
    ((p.x * 10.).round() as i32, (p.y * 10.).round() as i32)
}
fn place(s: Spot) -> Vec2 {
    vec2(s.0 as f32, s.1 as f32) / 10.
}
/// Half of the free way past furniture: a metre in the newer plans, a body's width in the first ones.
fn half_way(name: &str) -> f32 {
    let first = ["inn", "cottage", "tower", "townhouse"];
    if first.contains(&name) { 0.3 } else { 0.5 }
}

/// What stands in the way of a body on one floor: furniture, posts, rails and chimneys.
fn blocked(house: &House, storey: usize, half: f32) -> HashSet<Spot> {
    let floor = storey as f32 * STOREY + 0.1;
    let mut hard = HashSet::new();
    for p in &house.parts {
        if !matches!(
            p.recipe,
            Recipe::Prop(_)
                | Recipe::Post(_)
                | Recipe::Rail(_)
                | Recipe::Rope(_)
                | Recipe::Chimney(..)
        ) {
            continue;
        }
        let mesh = p.recipe.mesh();
        let turn = Quat::from_rotation_y(p.turn);
        let at: Vec<Vec3> = mesh
            .corners
            .iter()
            .map(|c| turn * Vec3::from(c.position) + p.at)
            .collect();
        for t in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| at[t[i] as usize]);
            let steps = (a.distance(b).max(a.distance(c)) / 0.08).ceil().max(1.) as i32;
            for i in 0..=steps {
                for j in 0..=steps - i {
                    let (u, v) = (i as f32 / steps as f32, j as f32 / steps as f32);
                    let q = a + (b - a) * u + (c - a) * v;
                    if (floor + 0.45..floor + 1.75).contains(&q.y) {
                        hard.insert(spot(vec2(q.x, q.z)));
                    }
                }
            }
        }
    }
    let r = (half * 10.).round() as i32;
    let mut wide = HashSet::new();
    for (x, z) in hard {
        for i in -r..=r {
            for j in -r..=r {
                if i * i + j * j < r * r {
                    wide.insert((x + i, z + j));
                }
            }
        }
    }
    wide
}
/// May a body stand here, as far as walls, floors and stairs go?
fn open(storey: &Storey, below: Option<&Storey>, p: Vec2, half: f32) -> bool {
    let cell = p / CELL;
    if let Some(below) = below
        && !covers(&storey.rooms, cell)
        && !covers(&storey.decks, cell)
        && !(matches!(below.top, Top::Flat(_))
            && (covers(&below.rooms, cell) || covers(&below.fills, cell)))
    {
        return false;
    }
    // Along a flight from its foot, and to the side. The lowest steps can be taken from the side.
    let along = |s: &bellward_effects::build::plan::Stairs| {
        let d = way(s.way).as_vec2();
        let foot = (vec2(s.cell.0 as f32, s.cell.1 as f32) + 0.5 - d * 0.5) * CELL;
        (d.dot(p - foot), d.perp_dot(p - foot).abs())
    };
    let flight = |s| matches!(along(s), (a, b) if a > 0.6 && a < 2.9 && b < 0.8 + half);
    let hole = |s| matches!(along(s), (a, b) if a > -half && a < 4. && b < 1. + half / 2.);
    if storey.stairs.iter().any(flight) || below.is_some_and(|b| b.stairs.iter().any(hole)) {
        return false;
    }
    storey.walls.iter().all(|(e, wall)| {
        if wall.worn.is_some_and(|w| w.0.max(w.1) == 0) {
            return true;
        }
        let [a, b] = [e.0, e.1].map(|g| vec2(g.0 as f32, g.1 as f32) * CELL);
        let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
        let near = a + (b - a) * t;
        let through = |(at, hole): (&(i32, i32), &Hole)| {
            let at = vec2(at.0 as f32, at.1 as f32);
            hole.is_way() && at.distance(near) < hole.size().0 - half + 0.05
        };
        near.distance(p) > 0.25 + half || storey.holes.iter().any(through)
    })
}
/// Everywhere a body gets to on one floor from some places.
fn walk(free: &dyn Fn(Spot) -> bool, from: Vec<Spot>, size: Spot) -> HashSet<Spot> {
    let mut seen: HashSet<Spot> = from.into_iter().filter(|s| free(*s)).collect();
    let mut open: Vec<Spot> = seen.iter().copied().collect();
    while let Some((x, z)) = open.pop() {
        for next in [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)] {
            let within = (-60..size.0).contains(&next.0) && (-60..size.1).contains(&next.1);
            if within && !seen.contains(&next) && free(next) {
                seen.insert(next);
                open.push(next);
            }
        }
    }
    seen
}

#[test]
fn people_can_walk_from_outside_to_every_floor_door_and_bed() {
    let mut wrong = vec![];
    for (name, _) in PLANS {
        if ["samples", "paths"].contains(name) {
            continue;
        }
        let plan = plan(name).unwrap();
        let house = resolve(&plan);
        let mut from = vec![(-50, -50)];
        let wide = half_way(name);
        for (s, storey) in plan.storeys.iter().enumerate() {
            let below = s.checked_sub(1).map(|b| &plan.storeys[b]);
            let bare = |c: &(u8, u8)| bellward_effects::build::material::is_laid(c.1);
            if s > 0 && !storey.rooms.values().chain(storey.decks.values()).any(bare) {
                break;
            }
            // Its small tower is reached along the wall, from the next plan.
            if *name == "castle-south" && s == 1 {
                from.push(spot(vec2(14.5, 8.) * CELL));
            }
            let hard = blocked(&house, s, wide);
            let free = |p: Spot| !hard.contains(&p) && open(storey, below, place(p), wide);
            let seen = walk(&free, from, (400, 400));
            if seen.is_empty() {
                wrong.push(format!("{name}: nobody gets to storey {s}"));
                break;
            }
            let near = |p: Vec2, far: f32| seen.iter().any(|q| place(*q).distance(p) < far);
            for (at, hole) in storey.holes.iter().filter(|h| h.1.is_way()) {
                let at = vec2(at.0 as f32, at.1 as f32);
                if !near(at, 0.12) {
                    wrong.push(format!("{name}: {hole:?} at {at} on storey {s} is blocked"));
                }
            }
            for prop in &storey.props {
                let what = format!("{:?}", prop.kind);
                let half = match what.split('(').next() {
                    Some("Bed") => vec2(0.6, 1.1),
                    Some("Table") => vec2(1., 0.45),
                    Some("Counter") => vec2(1.5, 0.45),
                    Some("Chest") => vec2(0.5, 0.35),
                    _ => continue,
                };
                let reach = |p: &Spot| {
                    let turn = Vec2::from_angle(prop.turn.to_radians());
                    let p = turn.rotate(place(*p) - prop.at * CELL).abs();
                    (p - half).max(Vec2::ZERO).length() < wide + 0.2
                };
                if !seen.iter().any(reach) {
                    let at = prop.at;
                    wrong.push(format!("{name}: no way to {what} at {at} on storey {s}"));
                }
            }
            from = vec![];
            for stairs in &storey.stairs {
                let d = way(stairs.way).as_vec2();
                let cell = vec2(stairs.cell.0 as f32, stairs.cell.1 as f32) + 0.5;
                let foot = (cell - d * 0.5) * CELL;
                let step = |p: &Spot| {
                    let p = place(*p) - foot;
                    d.dot(p).abs() < 0.61 && d.perp_dot(p).abs() < 0.8
                };
                if seen.iter().any(step) {
                    from.push(spot(foot + d * 4.35));
                } else {
                    wrong.push(format!("{name}: no way to the stairs on storey {s}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// A stack that cuts through a cap leaves pieces of it on both sides.
#[test]
fn chimneys_keep_clear_of_ridges_and_hips() {
    let mut wrong = vec![];
    for (name, _) in PLANS {
        for part in resolve(&plan(name).unwrap()).parts {
            let Recipe::Roof(roof) = part.recipe else {
                continue;
            };
            for &(x, z) in &roof.stacks {
                let p = vec2(x as f32, z as f32) / 100.;
                for (a, b) in roof.ridges() {
                    let t = ((p - a).dot(b - a) / a.distance_squared(b)).clamp(0., 1.);
                    let gap = p.distance(a.lerp(b, t));
                    if gap < 1.0 {
                        wrong.push(format!("{name}: {gap:.2} m from a ridge at {p}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Joints between boards are 3 cm deep, and what stands in the room below shows in them. A high hall has
/// no boards above it, so there a chain may go on.
#[test]
fn nothing_pokes_through_the_floor_above() {
    const JOINT: f32 = 0.07;
    let mut wrong = vec![];
    for (name, _) in PLANS {
        let plan = plan(name).unwrap();
        for part in resolve(&plan).parts {
            let Recipe::Prop(kind) = &part.recipe else {
                continue;
            };
            // The crystal of the beacon fills a lantern room two storeys high.
            if kind.shines() {
                continue;
            }
            let storey = (part.at.y / STOREY) as usize;
            let Some(above) = plan.storeys.get(storey + 1) else {
                continue;
            };
            let floor = (storey + 1) as f32 * STOREY + JOINT;
            let mut laid = above.rooms.clone();
            laid.retain(|_, (_, floor)| bellward_effects::build::material::is_laid(*floor));
            let turn = Quat::from_rotation_y(part.turn);
            let high = (part.recipe.mesh().corners.iter())
                .map(|c| part.at + turn * Vec3::from(c.position))
                .filter(|p| covers(&laid, vec2(p.x, p.z) / CELL))
                .map(|p| p.y)
                .fold(0., f32::max);
            if high > floor {
                wrong.push(format!("{name}: {kind:?} by {:.3} m", high - floor));
            }
        }
    }
    wrong.dedup();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// The solids come from the meshes: a foot that sticks out pushes whoever stands beside it, also in
/// a saved world, and a corner that is gone changes the ways that bots and newcomers find.
#[test]
fn props_stay_in_their_outlines() {
    let names = "table bench chair stool counter shelf bed barrel crate sack chest lantern hearth \
                 campfire well fence anvil cart stall";
    for name in names.split_whitespace() {
        let kind = Kind::named(name).unwrap();
        let rings = outlines::of(kind);
        assert!(!rings.is_empty(), "{name}");
        let corners = Recipe::Prop(kind).mesh().corners;
        for c in &corners {
            let [x, y, z] = c.position;
            let out = rings.iter().map(|r| outlines::outside(r.0, vec2(x, z)));
            let out = out.fold(f32::MAX, f32::min);
            assert!(
                y > outlines::OVER || out < 0.003,
                "{name}: {out} m outside at {x}, {y}, {z}"
            );
        }
        for &(x, z) in rings.iter().flat_map(|r| r.0) {
            let there = |c: &shape::Corner| c.position[0] == x && c.position[2] == z;
            assert!(corners.iter().any(there), "{name}: nothing at {x}, {z}");
        }
    }
}

/// The stable in the yard of the castle once vanished: the circle came from the rooms alone.
#[test]
fn every_part_lies_in_the_circle_by_which_its_building_is_drawn() {
    let mut out = vec![];
    for place in TOWN.iter() {
        let wear = place.house.wear;
        let parts = &place.house.parts;
        let reach = place.drawn(parts.iter().map(|p| p.recipe.mesh_in(wear).space()));
        for part in parts {
            let turn = glam::Quat::from_rotation_y(part.turn);
            let far = [Some(&part.recipe), part.low.as_ref()]
                .into_iter()
                .flatten()
                .flat_map(|r| r.mesh_in(wear).corners)
                .map(|c| {
                    let p = turn * glam::Vec3::from(c.position) + part.at;
                    let p = place.site.to_world(vec2(p.x, p.z));
                    p.distance(place.middle())
                })
                .fold(0., f32::max);
            if far > reach + 0.01 {
                out.push(format!(
                    "{}: {:?} reaches {far:.1} m, drawn to {reach:.1} m",
                    place.label, part.recipe
                ));
            }
        }
    }
    assert!(out.is_empty(), "{out:#?}");
}
