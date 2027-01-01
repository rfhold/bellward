//! The castle: five plans that stand edge to edge, and the way through all of them.
use bellward_effects::build::{
    CELL, Part, Place, Recipe, STOREY, TOWN,
    crafts::Craft,
    material::Flue,
    plan::{Top, border, covers, middle, step},
    props::Kind,
};
use glam::{Vec2, Vec3, Vec3Swizzles, vec2, vec3};
use std::collections::{BTreeSet, HashMap};

const PARTS: [&str; 5] = [
    "castle",
    "castle-gate",
    "castle-north",
    "castle-south",
    "castle-yard",
];
fn part(label: &str) -> &'static Place {
    TOWN.iter().find(|p| p.label == label).unwrap()
}
/// A grid point of the castle in the world.
fn at(x: f32, z: f32) -> Vec2 {
    part("castle").site.to_world(vec2(x, z) * CELL)
}
#[test]
fn all_plans_share_one_grid() {
    for label in PARTS {
        for p in [vec2(0., 0.), vec2(30., 38.)] {
            let far = part(label)
                .site
                .to_world(p)
                .distance(at(p.x / CELL, p.y / CELL));
            assert!(far < 0.01, "{label} is off by {far}");
        }
    }
}

type Face = [Vec3; 3];
/// The faces of a part as it stands in the world.
fn faces(place: &Place, part: &Part) -> Vec<Face> {
    let mesh = part.recipe.mesh_in(place.house.wear);
    let turn = glam::Quat::from_rotation_y(part.turn);
    let at = |i: u32| {
        let p = turn * Vec3::from(mesh.corners[i as usize].position) + part.at;
        let w = place.site.to_world(p.xz());
        vec3(w.x, p.y, w.y)
    };
    let all = mesh.indices.chunks(3);
    all.map(|t| [at(t[0]), at(t[1]), at(t[2])]).collect()
}
fn grows(part: &Part) -> bool {
    use Recipe::*;
    let plant = matches!(part.recipe, Prop(Kind::Plant(_)));
    plant
        || matches!(
            part.recipe,
            Bank(_) | Plant(..) | Paving(_) | Mound(_) | Rim(_) | Treads(_)
        )
}
/// What keeps off the rain, with its end boards and crossed gables, and what comes out of it.
fn is_roof(part: &Part) -> bool {
    match &part.recipe {
        Recipe::Roof(_) | Recipe::Gable(_) => true,
        Recipe::Chimney(_, flue) => *flue != Flue::Inner,
        Recipe::Prop(kind) => {
            matches!(
                kind,
                Kind::Craft(Craft::Leanto) | Kind::Stall(_) | Kind::Well
            )
        }
        _ => false,
    }
}
/// What a roof must keep clear of.
fn is_wall(part: &Part) -> bool {
    use Recipe::*;
    matches!(
        part.recipe,
        Run(_) | Corner(_) | Rail(_) | Rope(_) | Stairs(_) | Floor(_)
    )
}
fn cuts(line: (Vec3, Vec3), [a, b, c]: Face) -> bool {
    let (d, u, v) = (line.1 - line.0, b - a, c - a);
    let p = d.cross(v);
    let det = u.dot(p);
    if det.abs() < 1e-7 {
        return false;
    }
    let s = line.0 - a;
    let x = s.dot(p) / det;
    let q = s.cross(u);
    let y = d.dot(q) / det;
    let t = v.dot(q) / det;
    let within = |k: f32| (0.001..0.999).contains(&k);
    within(t) && x > 0.001 && y > 0.001 && x + y < 0.999
}
/// A place where two bodies go through each other.
fn meeting(a: &[Face], b: &[Face]) -> Option<Vec3> {
    let key = |p: Vec3| p.floor().as_ivec3();
    let cells = |t: &Face| {
        let (low, high) = (key(t[0].min(t[1]).min(t[2])), key(t[0].max(t[1]).max(t[2])));
        let mut out = vec![];
        for x in low.x..=high.x {
            for y in low.y..=high.y {
                for z in low.z..=high.z {
                    out.push((x, y, z));
                }
            }
        }
        out
    };
    let mut near: HashMap<_, Vec<usize>> = HashMap::new();
    for (i, t) in b.iter().enumerate() {
        for c in cells(t) {
            near.entry(c).or_default().push(i);
        }
    }
    for t in a {
        let some: BTreeSet<usize> = (cells(t).iter())
            .flat_map(|c| near.get(c).into_iter().flatten().copied())
            .collect();
        for o in some.into_iter().map(|i| b[i]) {
            for k in 0..3 {
                let (mine, other) = ((t[k], t[(k + 1) % 3]), (o[k], o[(k + 1) % 3]));
                if cuts(mine, o) || cuts(other, *t) {
                    return Some((t[0] + t[1] + t[2]) / 3.);
                }
            }
        }
    }
    None
}
fn bounds(of: &[Face]) -> (Vec3, Vec3) {
    of.iter()
        .flatten()
        .fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p)))
}
fn name(part: &Part) -> String {
    let all = format!("{:?}", part.recipe);
    let end = all.find([' ', '{']).unwrap_or(all.len()).min(28);
    all[..end].to_string()
}
/// Every roof, gable, end board and chimney of these buildings that goes through a wall, a rail, a
/// walk or another roof, or stands in a room or in the way of a head on a walk.
fn poking(labels: &[&str]) -> Vec<String> {
    struct One<'a> {
        place: &'a Place,
        part: &'a Part,
        faces: Vec<Face>,
        bounds: (Vec3, Vec3),
    }
    let all: Vec<One> = (TOWN.iter().filter(|p| labels.contains(&p.label.as_str())))
        .flat_map(|place| place.house.parts.iter().map(move |part| (place, part)))
        .filter(|(_, part)| !grows(part))
        .map(|(place, part)| {
            let faces = faces(place, part);
            let bounds = bounds(&faces);
            One {
                place,
                part,
                faces,
                bounds,
            }
        })
        .filter(|o| !o.faces.is_empty())
        .collect();
    let mut out = BTreeSet::new();
    for a in &all {
        let same = |b: &One| std::ptr::eq(a.place, b.place);
        if is_roof(a.part) {
            for b in &all {
                if std::ptr::eq(a.part, b.part) || !(is_wall(b.part) || is_roof(b.part)) {
                    continue;
                }
                let carried = b.part.at.y + STOREY < a.part.at.y + 0.1;
                let own_roof = is_roof(b.part) && b.part.level == a.part.level;
                if same(b) && (carried || own_roof) {
                    continue;
                }
                let apart = a.bounds.0.cmpgt(b.bounds.1) | b.bounds.0.cmpgt(a.bounds.1);
                if apart.any() {
                    continue;
                }
                if let Some(p) = meeting(&a.faces, &b.faces) {
                    let (x, y) = (name(a.part), name(b.part));
                    out.insert(format!(
                        "{} {x} goes through {} {y} at {:.1},{:.1} height {:.1}",
                        a.place.label, b.place.label, p.x, p.z, p.y
                    ));
                }
            }
        }
        // Points along every edge, so that long boards are found too.
        let points = a.faces.iter().flat_map(|t| {
            (0..3).flat_map(move |k| (0..4).map(move |i| t[k].lerp(t[(k + 1) % 3], i as f32 / 4.)))
        });
        for p in points {
            for b in TOWN.iter().filter(|b| labels.contains(&b.label.as_str())) {
                let own = std::ptr::eq(a.place, b);
                if own && !is_roof(a.part) {
                    continue;
                }
                let of = &b.site.plan;
                let at = b.site.to_plan(p.xz()) / CELL;
                for (s, storey) in of.storeys.iter().enumerate() {
                    let base = s as f32 * STOREY;
                    let up = p.y - base;
                    let above = own && s < usize::from(a.part.level);
                    // Off its walls by a hand.
                    let inner = |r: f32| {
                        let round = [vec2(r, r), vec2(-r, r), vec2(r, -r), vec2(-r, -r)];
                        round.iter().all(|d| covers(&storey.rooms, at + *d))
                    };
                    if !above && (0.15..STOREY - 0.05).contains(&up) && inner(0.17) {
                        let x = name(a.part);
                        out.insert(format!(
                            "{} {x} stands in a room of {}, storey {s}",
                            a.place.label, b.label
                        ));
                    }
                    let next = of.storeys.get(s + 1);
                    let flat = matches!(storey.top, Top::Flat(_))
                        && (inner(0.1) || covers(&storey.fills, at))
                        && !next.is_some_and(|n| covers(&n.rooms, at));
                    let head = p.y - base - STOREY;
                    if flat && is_roof(a.part) && (0.12..2.).contains(&head) {
                        let x = name(a.part);
                        out.insert(format!(
                            "{} {x} is in the way on the walk of {}",
                            a.place.label, b.label
                        ));
                    }
                }
            }
        }
    }
    out.into_iter().collect()
}
/// The owner's rule for castle and inn: no roof comes into a wall, a walk or a room.
#[test]
fn no_roof_goes_into_a_wall() {
    let mut wrong = poking(&PARTS);
    wrong.extend(poking(&["inn"]));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
/// The same for buildings where it is not a rule. Run it with `--ignored --nocapture`.
#[test]
#[ignore]
fn roofs_in_walls_elsewhere() {
    for label in ["mansion", "inn", "smithy", "abbey"] {
        let found = poking(&[label]);
        println!("{label}: {}\n  {}", found.len(), found.join("\n  "));
    }
}
/// Where one can stand on this storey of a plan, in cells: floors, and flat roofs of the one below.
fn stands(place: &Place, level: usize, at: Vec2) -> bool {
    let plan = &place.site.plan;
    let here = plan.storeys.get(level);
    let floor = here.is_some_and(|s| covers(&s.rooms, at) || covers(&s.decks, at));
    let below = level.checked_sub(1).and_then(|l| plan.storeys.get(l));
    let flat = below.is_some_and(|s| {
        matches!(s.top, Top::Flat(_)) && (covers(&s.rooms, at) || covers(&s.fills, at))
    });
    let hole = below.is_some_and(|s| {
        s.stairs.iter().any(|f| {
            let cells = [f.cell, step(f.cell, f.way, 1)];
            cells.contains(&(at.x.floor() as i32, at.y.floor() as i32))
        })
    });
    (floor || flat) && !hole
}
/// Nobody small falls off: each edge of a floor in the air has a wall, battlements or a rail, or goes
/// on in the next building, or is the last step of a flight.
#[test]
fn no_floor_of_the_castle_ends_in_the_air() {
    let parts = PARTS.map(part);
    let mut wrong = vec![];
    for place in parts {
        let plan = &place.site.plan;
        for level in 1..=plan.storeys.len() {
            let below = &plan.storeys[level - 1];
            let mut cells = below.rooms.clone();
            cells.extend(below.fills.clone());
            if let Some(s) = plan.storeys.get(level) {
                cells.extend(s.rooms.clone());
                cells.extend(s.decks.clone());
            }
            let single = cells.iter().map(|(p, c)| [(*p, *c)].into_iter().collect());
            for (e, n) in single.flat_map(|c| border(&c)) {
                let m = middle(e);
                if !stands(place, level, m - n * 0.1) {
                    continue;
                }
                if parts.iter().any(|p| stands(p, level, m + n * 0.1)) {
                    continue;
                }
                let last = |p: &&Place| {
                    let s = p.site.plan.storeys.get(level - 1);
                    s.is_some_and(|s| {
                        s.stairs.iter().any(|f| {
                            let end = step(f.cell, f.way, 1);
                            let end = vec2(end.0 as f32, end.1 as f32) + 0.5;
                            let d = step((0, 0), f.way, 1);
                            (end + vec2(d.0 as f32, d.1 as f32) * 0.5).distance(m) < 0.1
                        })
                    })
                };
                if parts.iter().any(last) {
                    continue;
                }
                let base = level as f32 * STOREY;
                let held = parts.iter().flat_map(|p| &p.house.parts).any(|p| {
                    let long = match &p.recipe {
                        Recipe::Run(r) => r.length,
                        Recipe::Rail(l) => *l,
                        _ => return false,
                    } as f32
                        / 100.;
                    let along = vec2(p.turn.cos(), -p.turn.sin());
                    let q = m * CELL - p.at.xz();
                    (p.at.y - base).abs() < 0.2
                        && (-0.3..long + 0.3).contains(&q.dot(along))
                        && q.perp_dot(along).abs() < 0.3
                });
                if !held {
                    wrong.push(format!("{} level {level} at {m}", place.label));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
/// The height of whatever lies highest over a place, below a limit.
fn top_at(all: &[Face], p: Vec2, limit: f32) -> f32 {
    let mut best = f32::MIN;
    for [a, b, c] in all {
        let (u, v, w) = (b.xz() - a.xz(), c.xz() - a.xz(), p - a.xz());
        let det = u.perp_dot(v);
        if det.abs() < 1e-6 {
            continue;
        }
        let (x, y) = (w.perp_dot(v) / det, u.perp_dot(w) / det);
        if x > -1e-3 && y > -1e-3 && x + y < 1.002 {
            let h = a.y + (b.y - a.y) * x + (c.y - a.y) * y;
            if h < limit {
                best = best.max(h);
            }
        }
    }
    best
}
/// The wide stairs are one closed flight between two walls, without a slot anywhere.
#[test]
fn nobody_slips_through_the_wide_stairs() {
    let castle = part("castle");
    let mine = |p: &&Part| match p.recipe {
        Recipe::Stairs(_) => p.at.z > 20.,
        Recipe::Prop(Kind::Craft(Craft::Cheek(_))) => true,
        Recipe::Floor(_) => p.level == 1,
        _ => false,
    };
    let all: Vec<Face> = (castle.house.parts.iter().filter(mine))
        .flat_map(|p| faces(castle, p))
        .collect();
    let mut wrong = vec![];
    let (from, to) = (7.65, 14.35);
    for i in 0..=((to - from) / 0.03) as i32 {
        for k in 0..=136 {
            let (x, z) = (from + i as f32 * 0.03, 19.9 + k as f32 * 0.03);
            let slope = ((24. - z) / 4. * STOREY).clamp(0., STOREY);
            let h = top_at(&all, castle.site.to_world(vec2(x, z)), 9.);
            if h < slope - 0.42 {
                wrong.push(format!("{x:.2},{z:.2}: {h:.2}, not {slope:.2}"));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} holes: {:?}",
        wrong.len(),
        &wrong[..6.min(wrong.len())]
    );
}
/// In the usual view nothing stands before the places of the yard that somebody looks for.
#[test]
fn the_yard_is_seen_from_the_usual_view() {
    let h = Vec2::from_angle(0.4);
    let high = 0.74314f32;
    let flat = (1. - high * high).sqrt();
    let eye = vec3(-h.y * flat, high, h.x * flat);
    let all: Vec<Face> = (PARTS.map(part).into_iter())
        .flat_map(|p| p.house.parts.iter().map(move |q| (p, q)))
        .filter(|(_, q)| !grows(q))
        .flat_map(|(p, q)| faces(p, q))
        .collect();
    let mut wrong = vec![];
    for (what, x, z, y) in [
        ("anvil", 9.6, 14.65, 1.0),
        ("mouth of the forge", 11.6, 12.95, 0.7),
        ("well", 1.95, 12.85, 1.0),
        ("fire", 7.8, 13.2, 0.7),
        ("foot of the stairs", 5.5, 12.4, 0.5),
        ("middle of the stairs", 5.5, 11., 2.2),
        ("stall", 8.25, 11.7, 1.0),
        ("kitchen door", 9.5, 10.25, 1.2),
        ("stable", 12.6, 3.5, 0.8),
    ] {
        let g = at(x, z);
        let p = vec3(g.x, y, g.y);
        let line = (p + eye * 0.35, p + eye * 60.);
        if let Some(t) = all.iter().find(|t| cuts(line, **t)) {
            wrong.push(format!("{what}: hidden at height {:.1}", t[0].y));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
