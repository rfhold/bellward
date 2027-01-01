//! What a led mob does among houses and water.
use super::{keys::Led, *};
use crate::sim::{beasts::ground::sky, foot, items::Loose, rules::Refusal};

/// Places on this storey of all houses to which somebody can walk, some paces apart.
fn rooms(storey: usize) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = vec![];
    for t in TOWN.iter().filter(|t| t.is_building()) {
        let all = (-9..=9).flat_map(|z| (-9..=9).map(move |x| vec2(x as f32, z as f32) * 1.3));
        let there = all.map(|by| t.middle() + by);
        out.extend(there.filter(|p| t.inside(*p, storey) && foot::reached(*p, storey)));
    }
    out
}
/// Its feet, or its wings, are there now.
fn set(t: &mut Led, at: Vec2, lift: f32, place: Place) {
    t.seat(0, at, lift);
    let floor = WORLD.stand(at, lift);
    let b = t.part();
    (b.place, b.base, b.act, b.next) = (place, floor, None, None);
}
/// Whether it stands still. There is a gap in a house in which nobody does.
fn rests(t: &mut Led) -> bool {
    let from = t.me().at;
    t.tick();
    t.me().at.distance(from) < 0.001
}
/// Whoever lives in a house would join in, and comes back after a while.
fn nobody_home(t: &mut Led) {
    let lair = |a: &Actor| a.kind == Body::Beast(Beast::Dracula);
    for a in t.s.stage().0.iter_mut().skip(2).filter(|a| lair(a)) {
        (a.kind, a.hp) = (Body::Gone, 0.);
    }
}
#[test]
fn a_scorpion_cannot_dig_through_a_house_floor() {
    let mut t = Led::outside(Beast::Scorpion);
    let at = rooms(0).into_iter().find(|p| !sky(*p)).unwrap();
    set(&mut t, at, 0., Place::Ground);
    t.tap(Button::Space);
    assert!(t.told(Refusal::Nowhere(Place::Sand)));
    assert!(t.body().act.is_none());
}
#[test]
fn a_thread_goes_straight_up_under_a_floor() {
    let mut t = Led::outside(Beast::Spider);
    let all: Vec<Vec2> = rooms(0).into_iter().filter(|p| !sky(*p)).collect();
    let (mut worst, mut many) = (0f32, 0);
    for &at in all.iter().step_by(7) {
        nobody_home(&mut t);
        set(&mut t, at, 0., Place::Ground);
        t.s.stage().1.fighters[0].stamina = 100.;
        t.aim = at + t.me().dir * 9.;
        // Where it finds room to stand.
        t.wait(10);
        let (still, from) = (rests(&mut t), t.me().at);
        t.tap(Button::Space);
        if !still || t.body().place != Place::Thread {
            continue;
        }
        t.wait(150);
        assert!(
            t.is_at(Place::Thread) || t.me().lift > 1.,
            "it hangs at {}",
            t.me().lift
        );
        worst = worst.max(t.me().at.distance(from));
        many += 1;
    }
    println!("{many} rooms, at most {worst} m to the side");
    assert!(many > 30 && worst < 0.001, "{many} rooms, {worst} m");
}
/// Frozen, it comes down along its thread, and not through the wall beside it.
#[test]
fn whoever_freezes_on_a_thread_falls_straight_down() {
    let mut t = Led::outside(Beast::Spider);
    let (mut worst, mut many) = (0f32, 0);
    for at in rooms(0).into_iter().filter(|p| !sky(*p)).step_by(7) {
        nobody_home(&mut t);
        set(&mut t, at, 0., Place::Ground);
        (t.aim, t.key) = (at + t.me().dir * 9., None);
        t.s.stage().1.fighters[0].stamina = 100.;
        t.wait(10);
        let still = rests(&mut t);
        t.tap(Button::Space);
        t.wait(150);
        if !still || t.body().place != Place::Thread {
            continue;
        }
        let from = t.me();
        t.s.stage().1.fighters[0].frozen = 1.2;
        assert!(
            t.until(60, |t| t.body().place == Place::Ground),
            "it hangs on"
        );
        t.wait(10);
        let p = t.me();
        let floor = WORLD.stand(p.at, p.lift);
        assert!(
            from.lift - p.lift > 1. && p.lift - floor < 0.01,
            "{} m up",
            p.lift
        );
        worst = worst.max(p.at.distance(from.at));
        many += 1;
        t.s.stage().1.fighters[0].frozen = 0.;
        t.wait(5);
    }
    println!("{many} rooms, at most {worst} m to the side");
    assert!(many > 30 && worst < 0.001, "{many} rooms, {worst} m");
}
#[test]
fn what_a_raven_drops_over_a_house_can_be_picked_up() {
    let mut t = Led::outside(Beast::Raven);
    let thing = Thing::new(items::index("A02").unwrap());
    // Also walls and eaves.
    let mut all: Vec<Vec2> = vec![];
    for at in rooms(0).into_iter().step_by(5) {
        all.extend((0..8).map(|k| at + Vec2::from_angle(k as f32 * 0.785) * 0.9));
    }
    all.retain(|p| !sky(*p));
    let fine = |l: &Loose| {
        let there = foot::reached(l.at, foot::storey(l.lift));
        assert!(there, "nobody gets to {} at {} m", l.at, l.lift);
        let floor = WORLD.stand(l.at, l.lift);
        assert!((floor - l.lift).abs() < 0.05, "it hangs in the air");
    };
    for &at in &all {
        let (actors, play) = t.s.stage();
        play.items.clear();
        play.shed(thing.clone(), at, 9., actors);
        fine(&t.play().items[0]);
    }
    println!("{} places", all.len());
    assert!(all.len() > 100);
    // One dies on its way.
    t.s.stage().1.items.clear();
    set(&mut t, all[0], 9., Place::Air);
    t.part().holds = Some(thing);
    t.s.stage().0[0].hp = 0.;
    t.tick();
    fine(&t.play().items[0]);
    // What a dead body leaves falls down as well.
    let mut t = Led::outside(Beast::Stag);
    let kind = t.me().kind;
    for &at in all.iter().step_by(20) {
        set(&mut t, at, 9., Place::Ground);
        let (actors, play) = t.s.stage();
        play.items.clear();
        (actors[0].kind, actors[0].hp) = (kind, 0.);
        t.part().dead = 60.;
        t.s.tend();
        assert!(!t.play().items.is_empty());
        t.play().items.iter().for_each(fine);
    }
}

#[test]
fn wings_are_told_that_they_cannot_come_down_there() {
    for kind in [Beast::Raven, Beast::Dragon] {
        let mut t = Led::outside(kind);
        let roof = *rooms(0).iter().find(|p| !sky(**p)).unwrap();
        let world = (0..60).flat_map(|z| (0..60).map(move |x| vec2(x as f32, z as f32) / 60.));
        let mut wet = world.map(|k| WORLD.low + (WORLD.high - WORLD.low) * k);
        let wet = wet.find(|p| TERRAIN.shore(*p) > 4. && sky(*p)).unwrap();
        for at in [roof, wet] {
            let lift = kind.row().flies.unwrap().height + 6.;
            set(&mut t, at, lift, Place::Air);
            t.aim = at;
            t.tap(Button::Space);
            assert!(t.told(Refusal::Nowhere(Place::Ground)), "a {}", kind.name());
            t.wait(60);
            assert_eq!(t.body().place, Place::Air);
            assert!(t.body().next.is_none(), "it comes down later by itself");
        }
    }
}
/// Told to land just before the shore it flies on over the water. The one press is over with that, and
/// a key that stays down lands behind the water.
#[test]
fn a_landing_that_the_water_prevents_is_given_up_or_tried_again() {
    let dry = |p: Vec2| open(p) && sky(p);
    let size = (WORLD.high - WORLD.low) / 2.;
    let all = (0..size.y as i32)
        .flat_map(|z| (0..size.x as i32).map(move |x| vec2(x as f32, z as f32) * 2.));
    let mut all = all.flat_map(|k| (0..8).map(move |w| (k, Vec2::from_angle(w as f32 * 0.785))));
    // Metres on the way to the water and through it, and the land behind it.
    let crossing = |&(k, way): &(Vec2, Vec2)| {
        let at = |m: i32| WORLD.low + k + way * m as f32 * 0.5;
        let wet = |m: i32| !open(at(m)) && sky(at(m)) && TERRAIN.shore(at(m)) > 0.;
        (0..30).all(|m| dry(at(m))) && (31..42).all(wet) && (70..140).all(|m| dry(at(m)))
    };
    let (k, way) = all.find(crossing).expect("no such place");
    let from = WORLD.low + k;
    for holds in [false, true] {
        let mut t = Led::outside(Beast::Raven);
        set(
            &mut t,
            from,
            Beast::Raven.row().flies.unwrap().height,
            Place::Air,
        );
        t.s.stage().0[0].dir = way;
        (t.go, t.aim) = (way, from + way * 90.);
        let shore = t.until(300, |t| !open(t.me().at + way));
        assert!(shore, "no water at {} on the way {way}", t.me().at);
        t.tap(Button::Space);
        assert!(t.body().next.is_some(), "it does not try");
        t.key = holds.then_some(Button::Space);
        let mut told = 0;
        for _ in 0..400 {
            t.tick();
            told += usize::from(t.told(Refusal::Nowhere(Place::Ground)));
        }
        assert_eq!(told, 1, "one answer to one press");
        let down = t.body().place == Place::Ground;
        assert_eq!(down, holds, "at {}", t.me().at);
        assert!(t.body().next.is_none());
    }
}
/// Pairs of places on both sides of a wall that is this wide on either hand: the first is at least
/// so far before its outer face, where there is room, the second so far behind its inner one.
pub(super) fn walls(before: f32, behind: f32, wide: f32) -> Vec<(Vec2, Vec2)> {
    let mut out = vec![];
    for at in rooms(0) {
        for k in 0..16 {
            let way = Vec2::from_angle(k as f32 * 0.3927);
            let Some((far, _)) = WORLD.reach(at, way, 4., 0.) else {
                continue;
            };
            let Some((back, _)) = WORLD.reach(at + way * (far + 2.), -way, 2., 0.) else {
                continue;
            };
            let (thick, q) = (2. - back, at + way * (far - behind));
            // Its foot and its beams stand out.
            let steps = (0..8).map(|k| at + way * (far + thick + before + k as f32 * 0.05));
            let Some(p) = steps.into_iter().find(|p| WORLD.room(*p, 0.)) else {
                continue;
            };
            // No door and no slit in it, and it does not end there. Another wall further in is no help.
            let len = p.distance(q) - behind + 0.05 + wide * 0.25;
            let whole = (-20..=20).all(|k| {
                let from = p + way.perp() * (wide * k as f32 / 20.);
                WORLD.reach(from, -way, len, 0.).is_some()
            });
            let free = WORLD.stand(p, 0.) < 0.1
                && (behind < 0.2 || WORLD.reach(q, way, behind - 0.1, 0.).is_none());
            if thick < 0.6 && whole && free {
                out.push((p, q));
            }
        }
    }
    out
}
#[test]
fn no_bill_takes_a_thing_through_a_wall() {
    let mut t = Led::outside(Beast::Raven);
    let thing = Thing::new(items::index("A02").unwrap());
    // Whether it has the thing afterwards, and whether it stood where it should.
    let mut takes = |p: Vec2, q: Vec2| {
        let (actors, play) = t.s.stage();
        play.items.clear();
        play.lay(thing.clone(), q, 0., actors);
        set(&mut t, p, 0., Place::Ground);
        t.part().holds = None;
        t.aim = q;
        t.s.stage().0[0].dir = (q - p).normalize();
        t.wait(20);
        let there = t.me().at.distance(p) < 0.1;
        t.tap(Button::Right);
        t.wait(70);
        (t.body().holds.is_some(), there)
    };
    // How far it reaches without a wall.
    let open = START + vec2(3., 0.);
    let mut far = (4..30).map(|k| k as f32 * 0.05);
    let far = far.find(|d| takes(open, open + Vec2::X * *d) != (true, true));
    let far = far.unwrap() - 0.05;
    let mut all = walls(0.3, 0.05, 0.3);
    all.retain(|(p, q)| p.distance(*q) < far);
    let mut many = 0;
    for (p, q) in all {
        let (has, there) = takes(p, q);
        assert!(!has, "from {q} to {p}");
        many += usize::from(there);
    }
    println!("{many} walls, it reaches {far} m");
    // Most walls are thicker than that.
    assert!(many > 5, "{many} walls, it reaches {far} m");
}

#[test]
fn no_breath_goes_through_a_wall() {
    let mut t = Led::outside(Beast::Dragon);
    // Its mouth reaches 4.8 m ahead, so without the wall it would burn whoever stands there.
    let mut all = walls(1.9, 3.4, 2.);
    all.retain(|(p, q)| sky(*p) && WORLD.room(*q, 0.));
    let mut many = 0;
    for &(p, q) in all.iter().step_by(3) {
        nobody_home(&mut t);
        set(&mut t, p, 0., Place::Ground);
        t.seat(1, q, 0.);
        t.s.stage().0[1].hp = 100.;
        t.aim = q;
        t.s.stage().0[0].dir = (q - p).normalize();
        t.s.stage().1.fighters[0].stamina = 100.;
        t.part().rests = Default::default();
        t.tick();
        // The trunk of a tree or a corner pushed it to another place.
        if t.me().at.distance(p) > 0.3 || t.other().at.distance(q) > 0.3 {
            continue;
        }
        t.key = Some(Button::Right);
        t.wait(200);
        t.key = None;
        t.wait(200);
        assert_eq!(t.other().hp, 100., "from {p} to {q}");
        many += 1;
    }
    println!("{many} walls");
    assert!(many > 3, "{many} walls");
}
#[test]
fn a_led_mob_comes_back_on_the_ground() {
    let mut t = Led::outside(Beast::Wolf);
    let born = t.me().at;
    let up = rooms(1)[0];
    t.seat(0, up, 3.);
    t.wait(20);
    assert!(t.me().lift > 2., "it stands on the upper floor");
    t.s.stage().0[0].hp = 0.;
    assert!(t.until(1500, |t| t.me().hp > 0.), "it never comes back");
    let p = t.me();
    assert!(p.at.distance(born) < 0.1);
    assert!(
        (p.lift - WORLD.stand(born, 0.)).abs() < 0.01,
        "{} m up",
        p.lift
    );
}

/// A plan that names no lair keeps every animal out and shelters everybody in it. One that does opens
/// its rooms to those it names and to nobody else.
#[test]
fn only_a_lair_lets_its_own_animals_in() {
    use crate::sim::beasts::ground::Ground;
    let s = world();
    let land = &s.snapshot().play.as_ref().unwrap().land;
    let (mut rooms, mut own) = (0, 0);
    for t in TOWN.iter().filter(|t| t.is_building()) {
        let n = (t.reach * 2.) as i32;
        let cells = (-n..=n).flat_map(|z| (-n..=n).map(move |x| vec2(x as f32, z as f32) * 0.5));
        for p in cells.map(|by| t.middle() + by) {
            let there = (0..t.site.plan.storeys.len()).any(|i| t.inside(p, i));
            if !there {
                continue;
            }
            rooms += 1;
            for &kind in Beast::ALL.iter() {
                let ground = Ground::of(kind, land);
                let lives = t.site.plan.lair.contains(&kind);
                assert_eq!(ground.shelters(p), !lives, "{} {kind:?} {p}", t.label);
                if t.inside(p, 0) && !lives {
                    assert!(!ground.free(p), "{kind:?} goes into {} at {p}", t.label);
                }
                own += usize::from(lives && t.inside(p, 0) && ground.free(p));
            }
        }
    }
    println!("{rooms} places under a roof, {own} open to those who live there");
    assert!(own > 1500);
    let lairs = TOWN.iter().filter(|t| !t.site.plan.lair.is_empty());
    assert_eq!(lairs.map(|t| &*t.label).collect::<Vec<_>>(), ["mansion"]);
}
