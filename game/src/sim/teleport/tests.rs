use super::*;
use crate::{
    build::{TOWN, land::LAND},
    sim::{Part, ails::Bout, items::ITEMS, start},
    terrain::{to_rim, within},
};

/// Points of a grid over the sigil's square.
fn cells(n: usize) -> impl Iterator<Item = Vec2> {
    (0..n * n).map(move |i| (vec2((i % n) as f32, (i / n) as f32) + 0.5) / n as f32 - 0.5)
}
fn inked(c: &Circle, p: Vec2) -> bool {
    c.sigil.iter().any(|o| within(o, p))
}

#[test]
fn every_row_of_the_file_makes_a_circle() {
    assert_eq!((rings().len(), TERRAIN.circles.len()), (11, 11));
    for (name, id, color, at) in [
        ("Meadows", "S06", 0xe893b6, vec2(150., -205.)),
        ("Beach", "S07", 0xf08a72, vec2(-34., 148.)),
        ("Swamp", "S09", 0x98aa56, vec2(-385., 30.)),
        ("Tundra", "S10", 0x9fd3f2, vec2(-20., -345.)),
        ("Forest edge", "S11", 0x5fae4a, vec2(-420., -122.)),
    ] {
        let c = &CIRCLES[named(name).unwrap()];
        assert_eq!(ITEMS[usize::from(c.tablet)].id, id);
        assert_eq!((c.color, c.at), (color, at));
    }
    let desert = &CIRCLES[named("Desert").unwrap()];
    assert_eq!(ITEMS[usize::from(desert.tablet)].id, "S08");
    assert_eq!(desert.color, 0xf0df5c);
    assert_eq!(desert.at, vec2(-235., 60.));
    assert_eq!(desert.turn, Vec2::X);
    assert!(
        CIRCLES.len() <= 32,
        "a circle is a bit of `Fighter::circles`"
    );
    for (i, c) in CIRCLES.iter().enumerate() {
        let tablet = &ITEMS[usize::from(c.tablet)];
        let high = i == island();
        let kind = if high {
            items::Kind::Relic
        } else {
            items::Kind::Tablet
        };
        assert_eq!(tablet.kind, kind);
        assert_eq!(tablet.name, format!("{} teleport tablet", c.name));
        assert_eq!(
            (of(c.tablet), named(&c.name.to_uppercase())),
            (Some(i), Some(i))
        );
        assert_eq!(inside(c.at), Some(i).filter(|_| !high));
    }
    // Every tablet leads somewhere.
    let tablets = (0..ITEMS.len() as items::ItemIndex)
        .filter(|i| ITEMS[usize::from(*i)].kind == items::Kind::Tablet);
    assert!(tablets.into_iter().all(|t| of(t).is_some()));
    assert_eq!((of(0), named("Nowhere")), (None, None));
}

/// A party on the road, the first with a tablet to the Castle and everything for the way.
fn party(count: usize) -> Server {
    let part = |i: usize| Part {
        name: String::new(),
        at: start::START + Vec2::X * i as f32,
        dir: Vec2::X,
        human: 0,
        kit: if i == 0 { vec!["S01"] } else { vec![] },
        runes: 7,
        skills: Default::default(),
    };
    let mut s = Server::river(&(0..count).map(part).collect::<Vec<_>>());
    for f in &mut s.stage().1.fighters[..count] {
        (f.party, f.circles) = (1, u32::MAX);
    }
    s
}
#[test]
fn no_teeth_and_no_web_hold_whoever_is_gone() {
    let mut s = party(2);
    let pick = Pick::Travel {
        tablet: CIRCLES[0].tablet,
        party: true,
    };
    let cast = Pad {
        pick: Some(pick),
        ..Default::default()
    };
    s.play_step([cast, Pad::default()]);
    let fighters = |s: &Server| s.snapshot().play.as_ref().unwrap().fighters.clone();
    assert!(fighters(&s)[0].travel.is_some());
    let bout = |left| Bout::new(left, 0, Action::Punch, 1.);
    let mut ticks = 0;
    while fighters(&s)[0].travel.is_some() {
        let f = &mut s.stage().1.fighters[1];
        f.ails.give(Ail::Hold, bout(300));
        f.ails.give(Ail::Poison, bout(300));
        s.play_step([Pad::default(); 2]);
        ticks += 1;
        assert!(ticks < 400);
    }
    let there = |s: &Server, i: usize| s.snapshot().actors[i].at.distance(CIRCLES[0].at);
    assert!(there(&s, 1) < INSIDE);
    let ails = fighters(&s)[1].ails;
    // The poison is in the blood and comes along.
    assert!(!ails.has(Ail::Hold) && ails.has(Ail::Poison));
    let away = Pad {
        movement: Vec2::X,
        ..Default::default()
    };
    (0..60).for_each(|_| s.play_step([Pad::default(), away]));
    assert!(there(&s, 1) > 2.);
}
/// Whoever comes later in a tick goes on where the search before it ended.
#[test]
fn a_crowd_finds_its_places_in_one_look() {
    const MANY: usize = 200;
    let s = party(MANY);
    let s = s.snapshot();
    for (to, c) in CIRCLES.iter().enumerate() {
        let (mut play, mut actors) = (s.play.clone().unwrap(), s.actors.clone());
        let mut search = Search::default();
        for i in 0..MANY {
            let before = search.next;
            let place = play.places(&actors, to, &[i], &mut search)[0];
            assert!(search.next >= before && (search.full || search.next == 0));
            for a in &actors[..i] {
                let off = place.0.distance(a.at);
                assert!(off > a.radius() + APART / 2., "{} {i}: {off}", c.name);
            }
            (actors[i].at, actors[i].lift) = place;
            play.land.stray(i);
        }
        assert!(search.full);
    }
}

/// Chisel, light, map and tablet fill the outlines as they are.
#[test]
fn a_sigil_is_a_few_plain_outlines_that_keep_apart() {
    for c in CIRCLES.iter() {
        for (k, o) in c.sigil.iter().enumerate() {
            let n = o.len();
            let side = |i: usize| (o[i % n], o[(i + 1) % n]);
            assert!(n > 3 && o.iter().all(|p| p.abs().max_element() <= 0.5));
            for i in 0..n {
                let (a, b) = side(i);
                assert!(
                    a.distance(b) > 0.03,
                    "{} {k}: a corner too many at {a}",
                    c.name
                );
                for j in i + 2..n.min(n + i - 1) {
                    let (p, q) = side(j);
                    let parts = |a: Vec2, b: Vec2, p: Vec2, q: Vec2| {
                        (b - a).perp_dot(p - a) * (b - a).perp_dot(q - a) < -1e-7
                    };
                    let crosses = parts(a, b, p, q) && parts(p, q, a, b);
                    assert!(!crosses, "{} {k}: it crosses itself at {a}", c.name);
                }
            }
            for other in &c.sigil[..k] {
                let near = o.iter().map(|p| to_rim(other, *p));
                let near = near.chain(other.iter().map(|p| to_rim(o, *p)));
                let gap = near.map(f32::abs).fold(f32::MAX, f32::min);
                assert!(gap > 0.025, "{} {k}: {gap}", c.name);
                assert!(!within(other, o[0]) && !within(o, other[0]));
            }
        }
        // Measure the outlines directly: the bare tree covers just over 28%.
        let area = |o: &Vec<Vec2>| {
            o.iter()
                .zip(o.iter().cycle().skip(1))
                .map(|(a, b)| a.perp_dot(*b))
                .sum::<f32>()
                .abs()
                / 2.
        };
        let ink = c.sigil.iter().map(area).sum::<f32>();
        assert!((0.28..0.6).contains(&ink), "{}: {ink}", c.name);
    }
}

/// By their outline alone, wherever they are cut, and by color as well.
#[test]
fn no_two_sigils_look_alike() {
    for (i, a) in CIRCLES.iter().enumerate() {
        for b in &CIRCLES[..i] {
            let (mut both, mut any) = (0., 0.);
            for p in cells(50) {
                let (x, y) = (inked(a, p), inked(b, p));
                both += f32::from(x && y);
                any += f32::from(x || y);
            }
            assert!(
                both / any < 0.62,
                "{} and {}: {}",
                a.name,
                b.name,
                both / any
            );
            let part = |c: &Circle, k: u32| (c.color >> k & 255) as f32;
            let far = [16, 8, 0].map(|k| part(a, k) - part(b, k));
            let far = Vec3::from(far).length();
            // These pairs use close shades on the approved tablets.
            let pair = (a.color, b.color);
            match (a.name, b.name) {
                ("Desert", "Castle") => assert_eq!(pair, (0xf0df5c, 0xe0b04a)),
                ("Beach", "Castle") => assert_eq!(pair, (0xf08a72, 0xe0b04a)),
                ("Forest edge", "Swamp") => assert_eq!(pair, (0x5fae4a, 0x98aa56)),
                _ => assert!(far > 60., "{} and {}: {far}", a.name, b.name),
            }
        }
    }
}

/// The rule cannot read models everywhere, so it has a table of the stones.
#[cfg(feature = "native")]
#[test]
fn the_stones_of_the_rule_are_those_of_the_model() {
    let facets = crate::models::facets(include_bytes!("../../../assets/world/circle.glb"));
    let ring = Circle {
        at: Vec2::ZERO,
        turn: Vec2::X,
        ..Circle::read(FILE.lines().find(|l| l.starts_with("Castle")).unwrap()).unwrap()
    };
    let mut stones = 0;
    for (i, foot) in ring.stones().enumerate() {
        let name = format!("full/stone {}", i + 1);
        let model: Vec<Vec3> = (facets.iter().filter(|f| f.part == name))
            .flat_map(|f| f.corners)
            .collect();
        assert!(!model.is_empty(), "{name}");
        stones += 1;
        for k in 0..24 {
            let way = Vec2::from_angle(k as f32 * 0.2618);
            let far = |all: &mut dyn Iterator<Item = Vec2>| {
                all.map(|p| p.dot(way)).fold(f32::MIN, f32::max)
            };
            let rule = far(&mut foot.iter().copied());
            let seen = far(&mut model.iter().map(|p| p.xz()));
            assert!((rule - seen).abs() < 0.12, "{name}: {rule} and {seen}");
        }
        let high = model.iter().map(|p| p.y).fold(0., f32::max);
        assert!(
            (STONE - 0.2..STONE + 0.05).contains(&high),
            "{name}: {high}"
        );
    }
    let built = |f: &&crate::models::Facet| f.part.starts_with("full/stone");
    let names: std::collections::HashSet<_> = facets
        .iter()
        .filter(built)
        .map(|f| f.part.clone())
        .collect();
    assert_eq!((stones, names.len()), (7, 7));
    // Nothing of it reaches onto the ground that is not cleared.
    let far = facets
        .iter()
        .flat_map(|f| f.corners)
        .map(|p| p.xz().length());
    assert!(far.fold(0., f32::max) < CLEAR);
}

/// No circle stands on a way, a field or a yard, in the water, before a door, on a place where
/// something is found, or where animals graze.
#[test]
fn nothing_is_built_over() {
    for c in rings().iter() {
        let near =
            |p: Vec2, by: f32| assert!(c.at.distance(p) > CLEAR + by, "{} stands on {p}", c.name);
        for i in 0..4000 {
            let p = c.at + Vec2::from_angle(i as f32 * 2.4) * (i as f32 / 4000.).sqrt() * CLEAR;
            assert_eq!(TERRAIN.depth(p), 0., "{} in the water at {p}", c.name);
            let free = TERRAIN.field(p).is_none()
                && TERRAIN.deck(p).is_none()
                && TERRAIN.cliff(p).is_none();
            assert!(free, "{} at {p}", c.name);
            // Trodden ground, gravel, mulch and buildings. The stones stand within 4.1 m.
            if p.distance(c.at) < 4.1 {
                assert!(
                    LAND.at(p).iter().all(|d| *d > 0.),
                    "{} on a way at {p}",
                    c.name
                );
            }
            assert!(TOWN.iter().all(|b| !b.is_building() || !b.inside(p, 0)));
        }
        WORLD.openings.iter().for_each(|o| near(o.at, 1.));
        TERRAIN.lanterns.iter().for_each(|p| near(*p, 0.3));
        TERRAIN.benches.iter().for_each(|b| near(b.0, 1.));
        TERRAIN.scarecrows.iter().for_each(|p| near(*p, 1.));
        TERRAIN.fences.iter().flatten().for_each(|p| near(*p, 0.5));
        TERRAIN.orchard.iter().for_each(|p| near(*p, 1.));
        TERRAIN.spots.iter().for_each(|s| near(s.1, 1.));
        TERRAIN
            .herds
            .iter()
            .filter(|h| h.4 == 0.)
            .for_each(|h| near(h.2, h.3));
        let goods = start::goods(&Numbers::default());
        goods.iter().for_each(|l| near(l.at, 1.));
        near(start::START, 10.);
        let world = Server::world();
        let all = world.snapshot().actors.iter();
        all.filter(|a| a.kind.living() && !crate::terrain::cave::below(a.at, a.lift))
            .for_each(|a| near(a.at, 3.));
        // And the circles keep apart.
        let others = CIRCLES.iter().filter(|o| o.name != c.name);
        others.for_each(|o| near(o.at, 20.));
    }
}
