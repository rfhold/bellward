//! Walks through the whole village with the real step: every door, stair, storey and bridge.
use super::*;
use crate::sim::{Pad, Server, Spell::*, items, play::Action};
use std::collections::{HashMap, VecDeque};

/// One character alone in the village.
struct Walker(Server);
impl Walker {
    fn new() -> Self {
        // Without herds: monsters that come after it would stand in its way.
        let mut s = Server::village();
        s.equip(0, items::BLINK_RING);
        let (actors, play) = s.stage();
        for i in 1..6 {
            actors[i].at = WORLD.low + vec2(3. + i as f32 * 1.5, 2.);
        }
        play.fighters[0].endless = true;
        Self(s)
    }
    fn put(&mut self, at: Vec2, lift: f32) {
        let (actors, play) = self.0.stage();
        let p = &mut actors[0];
        (p.at, p.lift, p.fall, p.hp) = (at, lift, 0., 100.);
        (p.velocity, p.locomotion) = (Vec2::ZERO, Vec2::ZERO);
        let f = &mut play.fighters[0];
        (f.previous_at, f.depth, f.stamina) = (at, depth_at(at, lift), 100.);
        (f.roll, f.dash, f.start_pose, f.recovery) = (0, 0, None, 0);
        f.leap = None;
        play.cues.clear();
    }
    fn me(&self) -> Actor {
        self.0.snapshot().actors[0]
    }
    fn step(&mut self, way: Vec2, sprint: bool) {
        let at = self.me().at;
        self.pad(Pad {
            movement: way,
            aim: at + way.normalize_or(Vec2::X) * 5.,
            ground: at + way * 5.,
            sprint,
            ..Default::default()
        });
    }
    fn pad(&mut self, pad: Pad) {
        self.0.play_step([pad, Pad::default()]);
    }
    /// Follows a path. Gives the place where it got stuck.
    fn follow(&mut self, path: &[(Vec2, f32)], sprint: bool) -> Result<(), (Vec2, f32)> {
        self.put(path[0].0, path[0].1);
        let (mut next, mut slow) = (1, 0);
        while next < path.len() {
            let p = self.me();
            let (to, lift) = path[next];
            if p.at.distance(to) < 0.12 && (p.lift - lift).abs() < 0.8 {
                (next, slow) = (next + 1, 0);
                continue;
            }
            slow += 1;
            if slow > 90 {
                return Err((p.at, p.lift));
            }
            self.step((to - p.at).normalize_or_zero(), sprint);
        }
        Ok(())
    }
}

/// Faults are listed together at the end of a test.
#[derive(Default)]
struct Faults(Vec<String>);
impl Faults {
    fn note(&mut self, place: Option<&Place>, what: String) {
        let name = place.map_or("world", |p| &p.label);
        println!("FAULT {name}: {what}");
        self.0.push(format!("{name}: {what}"));
    }
    fn end(self) {
        assert!(self.0.is_empty(), "{:#?}", self.0);
    }
}

const PITCH: f32 = 0.25;
type Node = (i32, i32, i32);
fn node(at: Vec2, lift: f32) -> Node {
    let p = (at / PITCH).round();
    (p.x as i32, p.y as i32, (lift * 2.).round() as i32)
}
/// Everywhere one can walk to from here within some bounds, each with where one came from.
struct Reach {
    from: HashMap<Node, (Node, Vec2, f32)>,
}
impl Reach {
    fn new(start: Vec2, lift: f32, inside: impl Fn(Vec2) -> bool) -> Self {
        // Trees and boulders are characters, so the walls do not know them.
        let trees: Vec<Actor> = Server::world().snapshot().actors[6..]
            .iter()
            .copied()
            .filter(|a| inside(a.at))
            .collect();
        let at = start;
        let lift = WORLD.stand(at, lift);
        let mut from = HashMap::from([(node(at, lift), (node(at, lift), at, lift))]);
        let mut queue = VecDeque::from([(at, lift)]);
        while let Some((at, lift)) = queue.pop_front() {
            let here = node(at, lift);
            for k in 0..8 {
                let way = [
                    (1, 0),
                    (0, 1),
                    (-1, 0),
                    (0, -1),
                    (1, 1),
                    (-1, 1),
                    (-1, -1),
                    (1, -1),
                ][k];
                let to = vec2((here.0 + way.0) as f32, (here.1 + way.1) as f32) * PITCH;
                if !inside(to) {
                    continue;
                }
                // Along a wall one ends beside the place that one goes to.
                let aim = to;
                let to = WORLD.slide(at, to, lift).0;
                let ground = WORLD.stand(to, lift);
                let key = node(to, ground);
                if lift - ground > STEP
                    || trees.iter().any(|a| a.at.distance(to) < a.radius() + 0.45)
                    || from.contains_key(&key)
                    || depth_at(to, ground) > 0.
                    || !WORLD.room(to, lift.max(ground))
                    || aim.distance(to) > 0.18
                {
                    continue;
                }
                from.insert(key, (here, to, ground));
                queue.push_back((to, ground));
            }
        }
        Self { from }
    }
    /// The way to a node, from the start.
    fn path(&self, mut key: Node) -> Vec<(Vec2, f32)> {
        let mut out = vec![];
        loop {
            let (before, at, lift) = self.from[&key];
            out.push((at, lift));
            if before == key {
                out.reverse();
                return out;
            }
            key = before;
        }
    }
}
/// A place on the street in front of a building, or anywhere around it if it has no door.
fn street(place: &Place) -> Option<Vec2> {
    let doors = WORLD.openings.iter().filter(|o| {
        o.door && o.low < 0.3 && place.inside(o.at + o.way, 0) != place.inside(o.at - o.way, 0)
    });
    let out = doors.map(|o| {
        let way = if place.inside(o.at + o.way, 0) {
            -o.way
        } else {
            o.way
        };
        (o, way)
    });
    let mut all: Vec<_> = out
        .filter(|(o, _)| o.at.distance(place.middle()) < place.reach + 2.)
        .filter_map(|(o, way)| {
            [1.2, 1.6, 2.2]
                .map(|k| o.at + way * k)
                .into_iter()
                .find(|p| WORLD.room(*p, 0.))
        })
        .collect();
    all.sort_by(|a, b| a.y.total_cmp(&b.y));
    all.pop().or_else(|| {
        let around = (0..24).map(|i| Vec2::from_angle(i as f32 * 0.7) * (place.reach + 1.5));
        let mut around = around.map(|p| place.middle() + p);
        let free = |p: &Vec2| WORLD.room(*p, 0.) && WORLD.stand(*p, 0.) < 0.1;
        // Or on the dock, for a shed that stands in the water.
        (around.clone().find(|p| free(p) && depth_at(*p, 0.) == 0.)).or_else(|| {
            around.find(|p| {
                let deck = TERRAIN.deck(*p);
                deck.is_some_and(|d| WORLD.room(*p, d.1))
            })
        })
    })
}
fn bounds(place: &Place) -> impl Fn(Vec2) -> bool {
    let (middle, by) = (place.middle(), place.reach + 4.);
    move |p| (p - middle).abs().max_element() < by
}

#[test]
fn soft_sand_slows_feet_but_not_camels_or_swimmers() {
    use crate::sim::{Beast, Body, motion::WALK};
    let travel = |at: Vec2, kind: Body| {
        let mut p = Actor::new(at, Vec2::X, kind);
        p.lift = WORLD.stand(p.at, 0.);
        p.locomotion = Vec2::X * WALK;
        for _ in 0..60 {
            assert!(WORLD.walk(&mut p).is_none(), "blocked at {}", p.at);
            WORLD.settle(&mut p);
            let y = TERRAIN.soil(p.at).height;
            assert!((y - p.lift).abs() < 0.001, "{}: {} vs {y}", p.at, p.lift);
        }
        p.at.distance(at)
    };
    let bare = vec2(-300., 41.);
    let road = vec2(-261., 70.);
    let water = vec2(-271., 118.);
    assert!(TERRAIN.soil(bare).height > 0.);
    assert!(TERRAIN.soil(road).trail > 0.95);
    assert!(depth_at(water, 0.) > 1.5 && TERRAIN.salt(water) == 0.);
    assert!((travel(bare, Body::Person) - WALK * 0.75).abs() < 0.002);
    for (at, kind) in [
        (bare, Body::Beast(Beast::Camel)),
        (road, Body::Person),
        (water, Body::Person),
    ] {
        let went = travel(at, kind);
        assert!((went - WALK).abs() < 0.002, "{at}: {went}");
    }
}

#[test]
fn a_fall_on_the_tomb_steps_meets_the_same_floor_as_feet() {
    for p in [vec2(-277.36, 95.89), vec2(-276., 98.76), vec2(-276., 100.6)] {
        let floor = WORLD.stand(p, 0.);
        let blocks = WORLD.near(p, 1., floor);
        let tops = blocks.into_iter().filter_map(|i| {
            let c = &WORLD.columns[i as usize];
            (c.holds(p) && c.low < 1.).then(|| WORLD.block(i).3)
        });
        let physical = tops.reduce(f32::max).unwrap();
        if cave::ramp(p).is_some() {
            assert!(
                floor < 0. && (physical - floor).abs() < 0.1,
                "{p} {physical} {floor}"
            );
        } else {
            assert!(floor > 0.);
            assert_eq!(physical, floor);
        }
    }
    assert!(!WORLD.plain(vec2(-300., 51.), 2.));
}
#[test]
fn four_steps_lead_under_the_desert_arch() {
    let mut w = Walker::new();
    let middle = vec2(-276., 98.);
    assert!(crate::sim::foot::walkable(middle + Vec2::Y * 0.55));
    let path = [3.3, 2.5, 1.85, 1.2, 0.55, 0., -0.75, -1.4].map(|z| {
        let p = middle + Vec2::Y * z;
        (p, WORLD.stand(p, 0.))
    });
    for (i, &(_, y)) in path.iter().take(5).enumerate() {
        assert!((y - i as f32 * 0.1).abs() < 0.001);
    }
    w.follow(&path, false).unwrap();
    for side in [-1., 1.] {
        let pillar = middle + Vec2::X * (side * 2.6);
        assert!(!WORLD.room(pillar, 0.));
        w.put(pillar + Vec2::Y * 2., 0.);
        for _ in 0..50 {
            w.step(-Vec2::Y, true);
        }
        assert!(w.me().at.y > pillar.y + 0.8);
    }
}

#[test]
fn the_mine_stair_is_clear_across_its_width() {
    let top = cave::top(cave::MINE);
    for side in [1., 0., -1.] {
        let mut last = top + Vec2::X * (side * (cave::HALF - GIRTH));
        for k in 0..=80 {
            let p = vec2(last.x, top.y - k as f32 * 0.05);
            let lift = cave::ramp(p).unwrap();
            let obstacles = || {
                WORLD
                    .columns(p)
                    .filter(|c| c.stops(body(p, lift), true) && c.gap(p).0 < GIRTH - 0.001)
                    .collect::<Vec<_>>()
            };
            assert!(
                WORLD.room(p, lift) && WORLD.clear(last, p, lift),
                "{p} {lift} {:?}",
                obstacles()
            );
            last = p;
        }
    }
}

#[test]
fn every_cave_stair_carries_a_walker_down_and_back_up() {
    let mut w = Walker::new();
    let mut failed = vec![];
    for door in cave::mouths() {
        let top = cave::top(door);
        let foot = cave::foot(door);
        assert!(
            crate::sim::foot::reached(foot - Vec2::Y, 8),
            "no way to the foot at {door}"
        );
        for sprint in [false, true] {
            let mut steps: Vec<_> = (-5..=11)
                .map(|i| {
                    let p = top - Vec2::Y * (i as f32 * 0.5);
                    let y = if i > 8 {
                        cave::FLOOR
                    } else {
                        WORLD.stand(p, 0.)
                    };
                    (p, y)
                })
                .collect();
            for down in [true, false] {
                if let Err(stuck) = w.follow(&steps, sprint) {
                    failed.push((door, sprint, down, stuck));
                }
                steps.reverse();
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn dunes_stay_on_foot_level_and_water_meets_a_flat_bank() {
    let mut highest = 0f32;
    for z in -25..204 {
        for x in -440..-140 {
            let p = vec2(x as f32, z as f32);
            let y = TERRAIN.soil(p).height;
            assert!((0.0..1.5).contains(&y), "{p}: {y}");
            highest = highest.max(y);
            if TERRAIN.shore(p) >= -2. {
                assert_eq!(y, 0., "{p}");
            }
            for d in [Vec2::X, Vec2::Y] {
                let other = TERRAIN.soil(p + d).height;
                assert!((y - other).abs() < STEP, "{p} + {d}: {y} to {other}");
            }
        }
    }
    assert!(highest > 1.);
}

#[test]
fn rules_of_height_and_walls() {
    // The inn has a stair and an upper floor.
    let inn = TOWN.iter().find(|p| p.name == "inn").unwrap();
    let slope = WORLD
        .slopes
        .iter()
        .find(|s| s.deck.is_none() && inn.inside(s.at + s.way, 0));
    let s = slope.unwrap();
    let mid = s.at + s.way * s.length / 2.;
    let half = s.base + 1.65;
    assert!((WORLD.stand(mid, half) - half).abs() < 0.01);
    // Under the stair one stands on the lower floor, and a step up of three metres is a wall.
    let head = s.at + s.way * (s.length + 0.4);
    assert!(WORLD.stand(head, s.base) < s.base + 0.05);
    assert!((WORLD.stand(head, s.base + STOREY) - s.base - STOREY).abs() < 0.05);
    // Over a bridge the water does not count, under it one swims.
    let bridge = TERRAIN
        .decks
        .iter()
        .find(|d| d.span == Span::Stone)
        .unwrap();
    let middle = bridge.a.lerp(bridge.b, 0.5);
    let rise = bridge.rise(bridge.length() / 2.);
    assert_eq!(depth_at(middle, WORLD.stand(middle, rise)), 0.);
    assert!(depth_at(middle, WORLD.stand(middle, 0.)) > 0.5);
}

#[test]
fn a_body_already_inside_furniture_gets_out_in_short_steps() {
    let mut at = crate::sim::start::START + vec2(6., 4.);
    let lift = WORLD.stand(at, 0.);
    assert!(!WORLD.room(at, lift));
    for _ in 0..2 {
        let (next, _) = WORLD.slide(at, at, lift);
        assert!(WORLD.clear(at, next, lift));
        assert!(next.distance(at) <= PUSH + 1e-5);
        at = next;
    }
    assert!(WORLD.room(at, lift));
}

#[test]
fn a_low_ceiling_never_pushes_a_walker_through_a_wall() {
    let mut p = crate::sim::Actor::new(vec2(74.35451, 36.96821), Vec2::X, crate::sim::Body::Person);
    p.lift = 1.085;
    for _ in 0..30 {
        let before = p;
        p.locomotion = vec2(-6.485905, -3.0092425);
        WORLD.walk(&mut p);
        WORLD.settle(&mut p);
        assert!(WORLD.room(p.at, p.lift));
        assert!(WORLD.clear(before.at, p.at, before.lift.max(p.lift)));
        assert!(p.at.distance(before.at) < FURTHEST);
    }
}

#[test]
fn a_walker_slips_clear_of_the_inn_furniture() {
    let mut p = crate::sim::Actor::new(
        vec2(29.993212, -12.909368),
        Vec2::X,
        crate::sim::Body::Person,
    );
    p.lift = 3.5299997;
    p.fall = 3.6;
    for _ in 0..90 {
        let before = p;
        p.locomotion = vec2(0.86482227, 0.5020781) * 7.15;
        WORLD.walk(&mut p);
        WORLD.settle(&mut p);
        assert!(WORLD.room(p.at, p.lift));
        assert!(WORLD.clear(before.at, p.at, before.lift.max(p.lift)));
        assert!(p.at.distance(before.at) < FURTHEST);
        if (p.lift - WORLD.stand(p.at, p.lift)).abs() < 0.01 {
            return;
        }
    }
    panic!("still above the floor at {}, {}", p.at, p.lift);
}

#[test]
fn every_door_opens_a_way_at_every_angle() {
    let (mut w, mut faults, mut n) = (Walker::new(), Faults::default(), 0);
    for o in WORLD.openings.iter().filter(|o| o.door) {
        let place = TOWN.iter().filter(|p| p.is_building()).min_by(|a, b| {
            let far = |p: &Place| p.middle().distance(o.at) - p.reach;
            far(a).total_cmp(&far(b))
        });
        let name = format!("door {:.1} storey {:.0}", o.at, (o.low / STOREY).floor());
        for side in [1., -1.] {
            for angle in [0., 0.65, -0.65f32] {
                let way = Vec2::from_angle(angle).rotate(o.way * side);
                let lift = |p: Vec2| WORLD.stand(p, o.low + 0.1);
                let start = [1.6, 1.3, 1., 0.75].into_iter().map(|k| o.at - way * k);
                let start = start
                    .filter(|p| WORLD.room(*p, lift(*p)) && (lift(*p) - o.low).abs() < 0.4)
                    .find(|p| WORLD.clear(*p, o.at, lift(*p)));
                // Furniture beside the way is no fault of the door.
                let start = start.filter(|p| {
                    let (lift, far) = (lift(*p), o.at + way * 0.55);
                    angle == 0.
                        || (0..12).all(|k| {
                            let mut at = p.lerp(far, k as f32 / 11.);
                            let q = at;
                            let near = WORLD.columns(q).any(|c| {
                                c.high < lift + 2. && c.high > lift + STEP && c.gap(q).0 < 0.42
                            });
                            !near && (WORLD.free(&mut at, 0.2, body(q, lift), true).1 < 0.01)
                        })
                });
                let Some(start) = start else {
                    // Goods go up and down through a gate without a floor in front of it.
                    let drop = o.low > 1. && lift(o.at - way * 1.2) < o.low - 1.;
                    if angle == 0. && !drop {
                        faults.note(place, format!("{name}: no room in front, side {side}"));
                    }
                    continue;
                };
                for sprint in [false, true] {
                    n += 1;
                    w.put(start, lift(start));
                    let mut ticks = 0;
                    let past = |p: Vec2| (p - o.at).dot(o.way * side);
                    while past(w.me().at) < 0.45 && ticks < 90 {
                        w.step(way, sprint);
                        ticks += 1;
                    }
                    let far = (0.45 - past(start)) / way.dot(o.way * side);
                    let pace = if sprint { 7.15 } else { 4.3 };
                    let free = (far / pace / DT).ceil() as i32 + 12;
                    // Swimmers are slower.
                    let wet = depth_at(start, 0.) > 0.;
                    if ticks > free && !(wet && ticks < 2 * free) {
                        let at = w.me().at;
                        faults.note(
                            place,
                            format!(
                                "{name}: side {side} angle {angle} sprint {sprint} takes {ticks} \
                                 instead of {free}, ends at {at:.2}"
                            ),
                        );
                    }
                }
            }
        }
    }
    println!("{n} ways through doors");
    assert!(n > 300);
    faults.end();
}

#[test]
fn every_stair_leads_up_and_down() {
    let (mut w, mut faults, mut n) = (Walker::new(), Faults::default(), 0);
    for s in WORLD.slopes.iter().filter(|s| s.deck.is_none()) {
        let place = TOWN
            .iter()
            .find(|p| p.middle().distance(s.at) < p.reach + 1.);
        for sprint in [false, true] {
            n += 1;
            let (foot, head) = (s.at + s.way * 0.25, s.at + s.way * (s.length - 0.2));
            w.put(foot, WORLD.stand(foot, s.base));
            let mut ticks = 0;
            while (w.me().at - head).dot(s.way) < 0. && ticks < 120 {
                w.step(s.way, sprint);
                ticks += 1;
            }
            let up = w.me();
            if up.lift < s.base + STOREY - 0.35 {
                let what = format!(
                    "stair {:.1} at {:.1}: up ends at {:.2} high {:.2}",
                    s.at, s.base, up.at, up.lift
                );
                faults.note(place, what);
                continue;
            }
            // The way on at the top.
            for _ in 0..12 {
                w.step(s.way, sprint);
            }
            let top = w.me();
            if (top.lift - s.base - STOREY).abs() > 0.1 || (top.at - head).dot(s.way) < 0.15 {
                let what = format!(
                    "stair {:.1} at {:.1}: no way on at the top, {:.2} high {:.2}",
                    s.at, s.base, top.at, top.lift
                );
                faults.note(place, what);
            }
            let mut ticks = 0;
            while (w.me().at - foot).dot(s.way) > 0. && ticks < 160 {
                w.step(-s.way, sprint);
                ticks += 1;
            }
            // Some stairs begin at a wall, so that one gets on and off over the side.
            let down = w.me();
            if (down.lift - s.base).abs() > 0.65 {
                let what = format!(
                    "stair {:.1} at {:.1}: down ends at {:.2} high {:.2}",
                    s.at, s.base, down.at, down.lift
                );
                faults.note(place, what);
            }
        }
    }
    println!("{n} walks on stairs");
    faults.end();
}

#[test]
fn every_storey_is_reached_from_the_street() {
    let (mut w, mut faults) = (Walker::new(), Faults::default());
    for place in TOWN.iter().filter(|p| p.is_building()) {
        let Some(start) = street(place) else {
            faults.note(Some(place), "no door to the street".into());
            continue;
        };
        let reach = Reach::new(
            start,
            TERRAIN.deck(start).map_or(0., |d| d.1),
            bounds(place),
        );
        for (i, storey) in place.site.plan.storeys.iter().enumerate() {
            let height = i as f32 * STOREY;
            for (what, cells) in [("rooms", &storey.rooms), ("deck", &storey.decks)] {
                let on = |p: Vec2| crate::build::plan::covers(cells, place.site.to_plan(p) / CELL);
                let (mut open, mut met) = (0, 0);
                let mut far: Option<(usize, Node)> = None;
                let by = (place.reach / PITCH) as i32 + 4;
                let m = (place.middle() / PITCH).round().as_ivec2();
                for z in m.y - by..=m.y + by {
                    for x in m.x - by..=m.x + by {
                        let p = vec2(x as f32, z as f32) * PITCH;
                        let lift = WORLD.stand(p, height + 0.1);
                        if !on(p) || !WORLD.room(p, lift) || (lift - height).abs() > 0.3 {
                            continue;
                        }
                        open += 1;
                        let key = node(p, lift);
                        if reach.from.contains_key(&key) {
                            met += 1;
                            let steps = reach.path(key).len();
                            if far.is_none_or(|f| steps > f.0) {
                                far = Some((steps, key));
                            }
                        }
                    }
                }
                if open == 0 {
                    continue;
                }
                if met * 10 < open * 8 {
                    let what =
                        format!("storey {i} {what}: only {met} of {open} places are reached");
                    faults.note(Some(place), what);
                }
                let Some((steps, key)) = far else { continue };
                let mut path = reach.path(key);
                for (way, sprint) in [("in", false), ("out", true)] {
                    if let Err(at) = w.follow(&path, sprint) {
                        let what = format!(
                            "storey {i} {what}: stuck on the way {way} at {at:?} of {steps}"
                        );
                        faults.note(Some(place), what);
                    }
                    path.reverse();
                }
            }
        }
    }
    faults.end();
}

#[test]
fn bridges_and_docks_carry_and_water_is_swum() {
    let (mut w, mut faults) = (Walker::new(), Faults::default());
    for deck in &TERRAIN.decks {
        let way = (deck.b - deck.a).normalize();
        let name = format!("{:?} {:.0}", deck.span, deck.a);
        let ends = if deck.span == Span::Dock {
            [
                (deck.a - way * 1.5, deck.b - way * 0.6),
                (deck.b - way * 0.6, deck.a - way * 1.5),
            ]
        } else {
            [
                (deck.a - way * 2., deck.b + way * 2.),
                (deck.b + way * 2., deck.a - way * 2.),
            ]
        };
        for (from, to) in ends {
            for angle in [0., 0.25, -0.25f32] {
                let start = if WORLD.stand(from, 1.) > 0.3 {
                    WORLD.stand(from, 1.)
                } else {
                    0.
                };
                w.put(from, start);
                let length = from.distance(to);
                let aim = Vec2::from_angle(angle).rotate((to - from) / length);
                let (mut ticks, mut wet) = (0, false);
                while (w.me().at - from).dot((to - from) / length) < length && ticks < 900 {
                    // At an angle one rubs along the rail for a while, then goes on.
                    let p = w.me();
                    let along = (p.at - deck.a).dot(way);
                    let held = angle != 0. && deck.span != Span::Dock;
                    let go = if held && ticks < 60 {
                        aim
                    } else {
                        (to - p.at).normalize()
                    };
                    w.step(go, ticks % 3 == 0);
                    wet |= p.depth() > 0. && (0.5..deck.length() - 0.5).contains(&along);
                    ticks += 1;
                }
                let end = w.me();
                if ticks >= 900 || wet {
                    let near =
                        |p: &&Place| p.is_building() && p.middle().distance(end.at) < p.reach;
                    let over = TOWN.iter().find(near);
                    faults.note(
                        over,
                        format!(
                            "{name}: angle {angle}, wet {wet}, ends {end:.1?}",
                            end = (end.at, end.lift)
                        ),
                    );
                }
            }
        }
        // Down from a dock and up again.
        if deck.span == Span::Dock {
            let (end, side) = (deck.b - way * 1., way.perp());
            w.put(end, deck.rise(deck.length() - 1.));
            for _ in 0..60 {
                w.step(side, false);
            }
            let low = w.me();
            assert!(
                low.lift == 0. && low.depth() > 0.3,
                "{name}: {:?}",
                (low.at, low.lift)
            );
            for _ in 0..200 {
                let p = w.me().at;
                w.step(
                    (end - p).normalize_or_zero() * (end.distance(p) / 0.3).min(1.),
                    false,
                );
            }
            assert!(w.me().lift > 0.3, "{name}: {:?}", (w.me().at, w.me().lift));
        }
        // Under a bridge from one side to the other.
        if deck.span == Span::Stone {
            let middle = deck.a.lerp(deck.b, 0.5);
            w.put(middle - way.perp() * 6., 0.);
            for _ in 0..400 {
                w.step(way.perp(), false);
            }
            let end = w.me();
            assert!(
                (end.at - middle).dot(way.perp()) > 3. && end.lift == 0.,
                "{name}: {:?}",
                end.at
            );
        }
    }
    // Across the river beside the stone bridge.
    let bridge = TERRAIN
        .decks
        .iter()
        .find(|d| d.span == Span::Stone)
        .unwrap();
    let side = (bridge.b - bridge.a).normalize().perp() * 9.;
    let (from, to) = (bridge.a + side, bridge.b + side);
    for (from, to) in [(from, to), (to, from)] {
        w.put(from, 0.);
        let (mut ticks, mut deep) = (0, 0f32);
        while w.me().at.distance(to) > 0.5 && ticks < 1500 {
            let p = w.me();
            w.step((to - p.at).normalize(), false);
            deep = deep.max(p.depth());
            ticks += 1;
        }
        assert!(ticks < 1500 && deep > 1., "{} {deep}", w.me().at);
    }
    faults.end();
}

/// After every tick the body is in a free place that it can have come to.
fn check(before: Actor, now: Actor) -> Result<(), String> {
    let say = |what: &str| {
        Err(format!(
            "{what}: {:.2} {:.2} to {:.2} {:.2}",
            before.at, before.lift, now.at, now.lift
        ))
    };
    let mut at = now.at;
    let (_, inside) = WORLD.free(&mut at, GIRTH, body(now.at, now.lift), true);
    if inside > 0.03 || at.distance(now.at) > 0.03 {
        return say("in a wall");
    }
    if (now.at - WORLD.low).min(WORLD.high - now.at).min_element() < 0.2 {
        return say("outside the world");
    }
    if !cave::below(now.at, now.lift) && TERRAIN.cliff(now.at).is_some() {
        return say("in a cliff");
    }
    if !WORLD.clear(before.at, now.at, before.lift.min(now.lift)) {
        return say("through a wall");
    }
    if !now.lift.is_finite()
        || now.lift < cave::FLOOR - cave::DROP
        || now.lift < 0. && !cave::PLAN.under(now.at)
    {
        return say("under the ground");
    }
    Ok(())
}

#[test]
fn a_random_walker_never_ends_in_a_wall() {
    let (mut w, mut faults) = (Walker::new(), Faults::default());
    let mut seed = 7usize;
    let mut r = || {
        seed += 1;
        crate::draw::rand(seed)
    };
    let mut ticks = 0;
    for place in TOWN.iter().filter(|p| p.is_building()) {
        for (i, storey) in place.site.plan.storeys.iter().enumerate() {
            let height = i as f32 * STOREY + 0.1;
            let starts = storey.rooms.keys().map(|c| {
                place
                    .site
                    .to_world((vec2(c.0 as f32, c.1 as f32) + 0.5) * CELL)
            });
            let starts: Vec<Vec2> = starts
                .filter(|p| {
                    WORLD.room(*p, height) && (WORLD.stand(*p, height) - height).abs() < 0.1
                })
                // Not in a gap between furniture that nobody can get into.
                .filter(|p| {
                    let mut ways = (0..8).map(|i| Vec2::from_angle(i as f32 * 0.785) * 0.9);
                    ways.any(|way| WORLD.slide(*p, *p + way, height).0.distance(*p) > 0.7)
                })
                .collect();
            if starts.is_empty() {
                continue;
            }
            for round in 0..3 {
                w.put(
                    starts[(r() * starts.len() as f32) as usize % starts.len()],
                    height,
                );
                let (mut way, mut quiet, mut mark) = (Vec2::X, 0, w.me().at);
                for t in 0..700 {
                    if t % 40 == 0 {
                        way = Vec2::from_angle(r() * 6.3);
                    }
                    let before = w.me();
                    let mut pad = Pad {
                        movement: way,
                        aim: before.at + way * 4.,
                        ground: before.at + way * (1. + 4. * r()),
                        sprint: round > 0,
                        roll: round == 1 && t % 45 == 20,
                        ring: (round == 2 && t % 50 == 30).then_some(0),
                        ..Default::default()
                    };
                    if round == 2 && t % 90 == 10 {
                        // Knocked about, much harder than any spell does.
                        let (actors, play) = w.0.stage();
                        actors[0].velocity = Vec2::from_angle(r() * 6.3) * 34.;
                        play.fighters[0].gear.rests = Default::default();
                        play.fighters[0].blink_cd = 0;
                    }
                    if round == 1 {
                        pad.sprint = t % 60 < 8;
                    }
                    w.pad(pad);
                    ticks += 1;
                    if let Err(what) = check(before, w.me()) {
                        faults.note(
                            None,
                            format!("{} storey {i} round {round}: {what}", place.label),
                        );
                        break;
                    }
                    if t % 40 == 39 {
                        quiet = if w.me().at.distance(mark) < 0.1 {
                            quiet + 1
                        } else {
                            0
                        };
                        mark = w.me().at;
                        if quiet > 12 {
                            let what =
                                format!("storey {i}: stuck at {:.2} {:.2}", mark, w.me().lift);
                            faults.note(Some(place), what);
                            break;
                        }
                    }
                }
            }
        }
    }
    println!("{ticks} ticks");
    faults.end();
}

/// Pressed, rolled, dashed, blinked and knocked against every wall from close by.
#[test]
fn nobody_gets_through_a_wall() {
    let (mut w, mut faults, mut n) = (Walker::new(), Faults::default(), 0);
    for (k, c) in WORLD.columns.iter().enumerate() {
        if c.open || c.high - c.low < 0.9 {
            continue;
        }
        let i = k % c.sides.len();
        let (a, out) = c.sides[i];
        let b = c.sides[(i + 1) % c.sides.len()].0;
        let at = a.lerp(b, 0.35 + 0.3 * (k % 3) as f32 / 2.) + out * (c.round + GIRTH + 0.02);
        let lift = WORLD.stand(at, c.low.max(0.) + 0.12);
        if !WORLD.room(at, lift) || (lift - c.low.max(0.)).abs() > 0.3 || depth_at(at, lift) > 0. {
            continue;
        }
        n += 1;
        for kind in 0..4 {
            w.put(at, lift);
            let (actors, play) = w.0.stage();
            play.fighters[0].gear.rests = Default::default();
            (play.fighters[0].blink_cd, play.fighters[0].roll_cd) = (0, 0);
            let way = Vec2::from_angle((k % 7) as f32 * 0.2 - 0.6).rotate(-out);
            if kind == 3 {
                actors[0].velocity = way * 60.;
            }
            for t in 0..24 {
                let before = w.me();
                w.pad(Pad {
                    movement: way,
                    aim: before.at + way * 4.,
                    ground: before.at + way * 4.,
                    sprint: kind == 1 && t < 5,
                    roll: kind == 0 && t == 1,
                    ring: (kind == 2 && t == 1).then_some(0),
                    ..Default::default()
                });
                if let Err(what) = check(before, w.me()) {
                    faults.note(None, format!("column {k} kind {kind}: {what}"));
                    break;
                }
            }
        }
    }
    println!("{n} walls");
    assert!(n > 200);
    faults.end();
}

/// Spells, blades and arrows on one side of a wall, or on another floor, leave the other side alone.
#[test]
fn nothing_acts_through_walls_or_floors() {
    let spells = [
        Beam, Fire, Ice, Spark, Orb, Lance, Inferno, Chain, Nova, Burst, Gust, Push, Vortex,
        Strike, Flash,
    ];
    let actions: Vec<Action> = spells
        .map(Action::Cast)
        .into_iter()
        .chain([Action::Sword, Action::Staff, Action::Punch])
        .collect();
    // A straight outer wall of the inn, from inside and outside, and its two floors.
    let inn = TOWN.iter().find(|p| p.name == "inn").unwrap();
    let mut pairs = vec![];
    for c in WORLD
        .columns
        .iter()
        .filter(|c| c.sides.len() == 4 && !c.open && c.high - c.low > 2.5)
    {
        let i = (0..4).max_by(|&i, &j| {
            let long = |i: usize| c.sides[i].0.distance(c.sides[(i + 1) % 4].0);
            long(i).total_cmp(&long(j))
        });
        let i = i.unwrap();
        let ((a, out), b) = (c.sides[i], c.sides[(i + 1) % 4].0);
        let middle = (a + b) / 2.;
        let near = middle + out * 0.45;
        let far = middle - out * (0.45 + 0.4);
        if a.distance(b) > 1.9 && c.low < 0.5 && inn.middle().distance(middle) < inn.reach {
            let lifts = [near, far].map(|p| WORLD.stand(p, 0.12));
            if WORLD.room(near, lifts[0]) && WORLD.room(far, lifts[1]) {
                pairs.push(((near, lifts[0]), (far, lifts[1])));
            }
        }
    }
    assert!(!pairs.is_empty());
    let up = inn.site.plan.storeys[1].rooms.keys().map(|c| {
        inn.site
            .to_world((vec2(c.0 as f32, c.1 as f32) + 0.5) * CELL)
    });
    let floor = |p: &Vec2| {
        WORLD.room(*p, 0.1) && WORLD.room(*p, 3.1) && WORLD.stand(*p, 3.1) > 3. && inn.inside(*p, 0)
    };
    let both = up.into_iter().find(floor).expect("one place above another");
    pairs.push(((both, 0.1), (both + vec2(0.1, 0.), 3.1)));
    pairs.push(((both + vec2(0.1, 0.), 3.1), (both, 0.1)));
    let hall = cave::HALL;
    for (a, b) in [(cave::FLOOR, 0.), (0., cave::FLOOR)] {
        pairs.push(((hall, a), (hall + Vec2::X * 0.2, b)));
    }
    for (a, b) in pairs {
        for &action in &actions {
            let mut w = Walker::new();
            w.put(a.0, a.1);
            let (actors, play) = w.0.stage();
            (actors[1].at, actors[1].lift) = b;
            play.fighters[1].previous_at = b.0;
            let ids = [Action::Sword, Action::Staff]
                .map(|k| (k, if k == Action::Sword { "A01" } else { "E01" }));
            if let Some((_, id)) = ids.iter().find(|i| i.0 == action) {
                play.fighters[0].gear.equip(items::index(id).unwrap());
            }
            for t in 0..150 {
                w.pad(Pad {
                    aim: b.0,
                    ground: b.0,
                    action: (t % 60 < 45).then_some(action),
                    power: 3,
                    ..Default::default()
                });
            }
            let q = w.0.snapshot().actors[1];
            assert!(
                q.hp == 100. && q.at.distance(b.0) < 0.05 && q.lift == b.1,
                "{action:?} from {a:?} to {b:?}: hp {} at {} {}",
                q.hp,
                q.at,
                q.lift
            );
        }
    }
}

/// Fallen bodies, logs and items stay on their floor and inside their walls.
#[test]
fn what_falls_stays_on_its_floor() {
    let inn = TOWN.iter().find(|p| p.name == "inn").unwrap();
    let mut n = 0;
    for (i, storey) in inn.site.plan.storeys.iter().enumerate() {
        let height = i as f32 * STOREY + 0.1;
        for (k, c) in storey.rooms.keys().enumerate().step_by(3) {
            let at = inn
                .site
                .to_world((vec2(c.0 as f32, c.1 as f32) + 0.5) * CELL);
            if !WORLD.room(at, height) || (WORLD.stand(at, height) - height).abs() > 0.1 {
                continue;
            }
            n += 1;
            let mut w = Walker::new();
            w.put(at, height);
            let way = Vec2::from_angle(k as f32 * 1.7);
            let (actors, play) = w.0.stage();
            let actors = actors.clone();
            play.lay(
                items::Thing::new(items::index("A01").unwrap()),
                at,
                height,
                &actors,
            );
            play.lay(
                items::Thing::new(items::index("U05").unwrap()),
                at,
                height,
                &actors,
            );
            w.0.shove(0, crate::draw::pos(way * 420., 260.));
            for _ in 0..240 {
                w.pad(Pad::default());
            }
            let p = w.me();
            assert!(WORLD.room(p.at, p.lift), "{i} {k}: {} {}", p.at, p.lift);
            let play = w.0.snapshot().play.as_ref().unwrap();
            assert!(play.fighters[0].doll.is_none(), "still down");
            let item = play.items.last().unwrap();
            assert!(
                (item.lift - height).abs() < 0.05 && inn.inside(item.at, i),
                "{item:?}"
            );
            let log = play.land.drops.last().unwrap().at;
            assert!(
                (log.y - height - 0.145).abs() < 0.06,
                "log at {log} on {height}"
            );
        }
    }
    assert!(n > 4, "{n}");
}

#[test]
fn a_blast_cannot_throw_a_body_through_the_cave_ceiling() {
    for at in [vec2(-230.60, -77.90), vec2(-216.68, -91.66)] {
        let mut w = Walker::new();
        w.put(at, cave::FLOOR);
        w.0.shove(0, crate::draw::pos(vec2(-520., -280.), 1020.));
        let mut hit = false;
        for _ in 0..180 {
            w.pad(Pad::default());
            let p = w.me();
            assert!(cave::PLAN.under(p.at) && p.lift == cave::FLOOR, "{p:?}");
            if let Some(d) = &w.0.snapshot().play.as_ref().unwrap().fighters[0].doll {
                let y = p.lift + d.joints[0].y;
                hit |= y > -1.5;
                assert!(y < 0., "{at}: hips at {y}");
            }
        }
        assert!(hit, "{at}");
    }
}
#[test]
fn a_hip_over_the_edge_of_a_passage_keeps_the_body_below() {
    for door in [cave::MINE, cave::GREAT[1]] {
        let from = cave::foot(door) - Vec2::Y * 1.5;
        let steps = (0..400).map(|i| from + Vec2::X * 0.05 * i as f32);
        let outside = { steps }.find(|p| !cave::PLAN.under(*p)).unwrap();
        let inside = outside - Vec2::X * 0.05;
        assert!(cave::PLAN.under(inside) && !cave::PLAN.under(outside));
        let mut w = Walker::new();
        w.put(inside, cave::FLOOR);
        let s = w.0.snapshot();
        let mut joints = s.controlled().joints(&s.actors[0], s.tick);
        let shift = crate::draw::pos(outside - joints[0].xz(), 0.);
        joints.iter_mut().for_each(|p| *p += shift);
        assert!(w.0.lay(0, joints, glam::Quat::IDENTITY, true));
        for _ in 0..3 {
            w.pad(Pad::default());
            let a = w.me();
            assert!(cave::PLAN.under(a.at) && a.lift == cave::FLOOR, "{a:?}");
            let d = w.0.snapshot().controlled().doll.as_ref().unwrap();
            assert!(d.joints[0].xz().distance(a.at) < 1e-4);
        }
    }
}

#[test]
fn a_fall_in_a_cave_leaves_everything_underground() {
    for at in [
        vec2(-252.51, -394.98),
        vec2(-217.79, -105.18),
        vec2(-255.46, 33.81),
        vec2(-264.30, 34.58),
    ] {
        assert_eq!(WORLD.fallen(at, cave::FLOOR, 1.), cave::FLOOR);
        assert!(WORLD.fallen(at, 0., -1.) >= 0.);
    }
    for (i, door) in cave::mouths().enumerate() {
        let at = cave::foot(door) - Vec2::Y * 2.;
        let mut w = Walker::new();
        w.put(at, cave::FLOOR);
        let way = Vec2::from_angle(i as f32 * 1.7);
        let (actors, play) = w.0.stage();
        for id in ["A01", "U05"] {
            play.lay(
                items::Thing::new(items::index(id).unwrap()),
                at,
                cave::FLOOR,
                actors,
            );
        }
        w.0.shove(0, crate::draw::pos(way * 420., 260.));
        for tick in 0..240 {
            w.pad(Pad::default());
            let p = w.me();
            assert!(
                cave::below(p.at, p.lift),
                "{door}: {tick} {} {}",
                p.at,
                p.lift
            );
        }
        let p = w.me();
        let play = w.0.snapshot().play.as_ref().unwrap();
        assert!(
            WORLD.room(p.at, p.lift) && play.fighters[0].doll.is_none(),
            "{door}: {p:?}"
        );
        let item = play.items.last().unwrap();
        assert_eq!(item.lift, cave::FLOOR, "{item:?}");
        let log = play.land.drops.last().unwrap().at;
        assert!(
            (log.y - cave::FLOOR - 0.145).abs() < 0.06,
            "log at {log} by {door}"
        );
    }
}
/// The open view of a building changes once per storey, also for someone who dawdles on the border.
#[test]
fn the_view_opens_and_closes_once() {
    let inn = TOWN.iter().position(|p| p.name == "inn").unwrap();
    let place = &TOWN[inn];
    let mut goals: Vec<_> = {
        let reach = Reach::new(street(place).unwrap(), 0., bounds(place));
        let up = reach
            .from
            .iter()
            .filter(|(_, v)| v.2 > STOREY && place.inside(v.1, 1));
        up.map(|(k, _)| reach.path(*k)).collect()
    };
    goals.sort_by_key(|p| p.len());
    let up = goals.pop().unwrap();
    let mut w = Walker::new();
    let mut frame = crate::Frame::default();
    let mut seen = vec![];
    let mut look = |w: &Walker, seen: &mut Vec<Option<(usize, u8)>>| {
        frame.enter(w.0.snapshot());
        if seen.last() != Some(&frame.open) {
            seen.push(frame.open);
        }
    };
    w.put(up[0].0, up[0].1);
    look(&w, &mut seen);
    // Two steps on and one back, all the way up, and then down again.
    let back: Vec<_> = up.iter().rev().copied().collect();
    for way in [&up, &back] {
        for k in 0..way.len() {
            for to in [way[k], way[k.saturating_sub(1)], way[k]] {
                for _ in 0..40 {
                    let gap = to.0 - w.me().at;
                    if gap.length() < 0.1 {
                        break;
                    }
                    w.step(gap.normalize(), false);
                    look(&w, &mut seen);
                }
            }
        }
    }
    let inside = |storey| Some((inn, storey));
    assert_eq!(seen, [None, inside(0), inside(1), inside(0), None]);
}

#[test]
fn a_hill_is_walked_over_from_every_side() {
    for h in &TERRAIN.hills {
        assert!((WORLD.floor(h.at, 90.) - h.height).abs() < 0.1, "{h:?}");
        assert!(super::super::foot::walkable(h.at), "{h:?}");
        let mut free = 0;
        for i in 0..24 {
            let out = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 24.);
            // Rocks and the like stand on some hills.
            let near = |m: &&crate::terrain::Landmark| {
                let far = (m.at - h.at).dot(out).clamp(-h.foot - 3., h.foot + 3.);
                m.at.distance(h.at + out * far) < m.radius() + 0.6
            };
            if TERRAIN.landmarks.iter().any(|m| near(&m)) {
                continue;
            }
            free += 1;
            let (mut at, mut lift) = (h.at + out * (h.foot + 3.), 0.);
            assert_eq!(WORLD.floor(at, 90.), 0., "{at}");
            for _ in 0..((h.foot + 3.) * 20.) as i32 {
                let next = WORLD.slide(at, at - out * 0.1, lift).0;
                let up = WORLD.stand(next, lift);
                assert!((up - lift).abs() < STEP * 0.1, "{at} {lift} {up}");
                assert!(super::super::foot::walkable(next), "{next}");
                (at, lift) = (next, up);
            }
            assert!(
                at.distance(h.at + out * -(h.foot + 3.)) < 0.2 && lift == 0.,
                "{at}"
            );
        }
        assert!(free > 3, "{h:?}: {free}");
        // Neighbours on a slope reach each other, people behind the hill do not.
        let side = h.at + Vec2::X * (h.top + h.foot) * 0.5;
        let (a, b) = (side - Vec2::X * 3.5, side + Vec2::X * 3.5);
        let on = |p: Vec2| WORLD.floor(p, 90.);
        assert!(on(a) - on(b) > 1.5, "{} {}", on(a), on(b));
        assert!(reaches(Some(&WORLD), a, on(a), b, on(b)));
        let (a, b) = (h.at - Vec2::X * h.foot, h.at + Vec2::X * h.foot);
        assert!(!reaches(Some(&WORLD), a, on(a), b, on(b)));
    }
    assert!(!TERRAIN.hills.is_empty());
}

/// Places in the gorge of Deepgate, from the middle of its bridge.
fn deep(path: &[(f32, f32, f32)]) -> Vec<(Vec2, f32)> {
    let place = |&(x, z, drop): &(f32, f32, f32)| (cave::GATE + vec2(x, z), cave::FLOOR - drop);
    path.iter().map(place).collect()
}
/// The same way with a place at least every two metres.
fn dense(path: &[(Vec2, f32)]) -> Vec<(Vec2, f32)> {
    let mut out = vec![path[0]];
    for w in path.windows(2) {
        let n = (w[0].0.distance(w[1].0) / 2.).ceil().max(1.) as usize;
        out.extend((1..=n).map(|i| {
            let at = w[0].0.lerp(w[1].0, i as f32 / n as f32);
            (
                at,
                cave::ground(at, w[0].1.min(w[1].1).max(w[1].1 - 0.1) + 0.5),
            )
        }));
    }
    out
}
#[test]
fn deepgate_leads_over_its_bridge_and_under_it() {
    let low = cave::DROP;
    let round = deep(&[
        (-10., 0., 0.),
        (10., 0., 0.),
        (10., 4., 0.),
        (5.6, 4., 0.),
        (5.6, 11.4, low),
        (0., 11.4, low),
        (1.2, 3.5, low),
        (1.2, 0., low),
        (1.2, -3.6, low),
        (-1.2, 0., low),
        (-1.2, 4., low),
        (-3., 12., low),
        (-5.6, 12., low),
        (-5.6, 5., 0.),
        (-10., 5., 0.),
        (-10., 0., 0.),
    ]);
    for sprint in [false, true] {
        let mut w = Walker::new();
        w.follow(&dense(&round), sprint).unwrap();
        let mut back = round.clone();
        back.reverse();
        w.follow(&dense(&back), sprint).unwrap();
    }
    // The lake carries, and only the lake.
    let at = cave::GATE - Vec2::Y * 9.;
    assert!(depth_at(at, cave::FLOOR - low) > 1.);
    assert_eq!(depth_at(cave::GATE, cave::FLOOR), 0.);
    assert_eq!(depth_at(cave::GATE, cave::FLOOR - low), 0.);
}
#[test]
fn nobody_falls_into_the_gorge() {
    let starts = deep(&[
        (0., 0., 0.),
        (-9., 0., 0.),
        (9., 0., 0.),
        (-5.6, 5., 0.),
        (5.6, 4., 0.),
        (-9., -8., 0.),
        (9., 9., 0.),
        (5.6, 7.8, 1.4),
    ]);
    for (n, (at, lift)) in starts.into_iter().enumerate() {
        let lift = WORLD.stand(at, lift);
        for i in 0..24 {
            let mut w = Walker::new();
            w.put(at, lift);
            for t in 0..260 {
                let before = w.me();
                let turn = i as f32 * 0.2618 + if t > 130 { 1.9 } else { 0. };
                w.step(Vec2::from_angle(turn), i % 2 == 0);
                let now = w.me();
                assert!(
                    (now.lift - before.lift).abs() < 0.25,
                    "{n} {i} {before:?} {now:?}"
                );
                check(before, now).unwrap();
            }
        }
    }
}
