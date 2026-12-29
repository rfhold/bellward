//! On a hill everything works as it does on flat ground.
mod fixed;
use bellward_effects::{
    bots::{Bots, Brain, Dice, Fault, Orders, Target, Temper, View, Walk},
    link::moment::Moment,
    sim::{
        Action, Beast, Body, Pad, Part, Server, Spell, WORLD, foot,
        items::{Pick, Thing},
        mounts::Order,
        start::START,
    },
    terrain::{Hill, TERRAIN},
};
use glam::{Vec2, vec2};
use std::sync::{Arc, Mutex};

/// Meadow without a hill, a tree or a fence.
const FLAT: Vec2 = vec2(110., -172.);

fn hill() -> &'static Hill {
    &TERRAIN.hills[0]
}
fn floor(p: Vec2) -> f32 {
    WORLD.floor(p, 90.)
}
fn put(s: &mut Server, id: usize, at: Vec2) {
    let a = &mut s.stage().0[id];
    (a.at, a.lift) = (at, floor(at));
}
fn ash() -> Part {
    Part {
        name: "Ash".into(),
        at: START,
        dir: Vec2::X,
        human: 0,
        kit: vec!["A03"],
        runes: 0,
        skills: Default::default(),
    }
}
/// Two people, the first with everything for a fight.
fn pair(a: Vec2, b: Vec2) -> Server {
    let mut s = fixed::world();
    put(&mut s, 0, a);
    put(&mut s, 1, b);
    s.endless(0, true);
    s
}
/// What one attack takes from the second: health, and seconds of cold.
/// Nothing is staged on the way, for that would cut off a held spell.
fn harm(a: Vec2, b: Vec2, kit: &[&'static str], action: Action, held: u32) -> (f32, f32) {
    let mut s = pair(a, b);
    for item in kit {
        s.equip(0, item);
    }
    let (mut low, mut cold) = (f32::MAX, 0f32);
    for t in 0..180 {
        let pad = Pad {
            aim: b,
            ground: b,
            power: 1,
            action: (t < held).then_some(action),
            ..Pad::default()
        };
        s.play_step([pad, Pad::default()]);
        let p = &s.snapshot().actors[1];
        (low, cold) = (low.min(p.hp), cold.max(p.chill));
    }
    (100. - low, cold)
}
/// Places on the slope toward the east: the lower and the upper one, so far apart.
fn slope(gap: f32) -> (Vec2, Vec2) {
    let h = hill();
    let middle = h.at + Vec2::X * (h.top + h.foot) * 0.5;
    (middle + Vec2::X * gap * 0.5, middle - Vec2::X * gap * 0.5)
}

#[test]
fn weapons_and_spells_reach_up_and_down_as_far_as_on_flat_ground() {
    const WAND: [&str; 4] = ["A03", "G02", "X01", "X02"];
    const BOW: [&str; 2] = ["C01", "D01"];
    let cases: [(&str, &[&'static str], Action, u32, f32); 9] = [
        ("sword", &["A03"], Action::Sword, 4, 1.3),
        ("bow", &BOW, Action::Bow, 80, 7.),
        ("beam", &WAND, Action::Cast(Spell::Beam), 90, 7.),
        ("fire", &WAND, Action::Cast(Spell::Fire), 90, 6.),
        ("ice", &WAND, Action::Cast(Spell::Ice), 90, 6.),
        ("orb", &WAND, Action::Cast(Spell::Orb), 60, 7.),
        ("lance", &WAND, Action::Cast(Spell::Lance), 60, 7.),
        ("strike", &WAND, Action::Cast(Spell::Strike), 60, 7.),
        ("chain", &WAND, Action::Cast(Spell::Chain), 60, 7.),
    ];
    let mut wrong = vec![];
    for (name, kit, action, held, gap) in cases {
        let flat = harm(FLAT, FLAT + Vec2::X * gap, kit, action, held);
        let (low, high) = slope(gap);
        let up = harm(low, high, kit, action, held);
        let down = harm(high, low, kit, action, held);
        println!("{name}: flat {flat:?}, up {up:?}, down {down:?}");
        let same = |x: (f32, f32)| x.0 >= flat.0 * 0.8 && x.1 >= flat.1 * 0.8;
        if flat.0 + flat.1 <= 0. || !same(up) || !same(down) {
            wrong.push(format!("{name}: flat {flat:?}, up {up:?}, down {down:?}"));
        }
    }
    let (low, high) = slope(7.);
    assert!(floor(high) - floor(low) > 1.6, "too flat to show anything");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

struct Act<F>(F);
impl<F: FnMut(&View, &mut Orders) + Send + Sync> Brain for Act<F> {
    fn think(&mut self, view: &View, orders: &mut Orders, _: &mut Dice) -> Result<(), Fault> {
        (self.0)(view, orders);
        Ok(())
    }
}

#[test]
fn scripts_find_their_way_over_it_and_onto_it() {
    let h = hill();
    let out = h.foot + 2.;
    for i in 0..6 {
        let way = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 6.);
        for to in [h.at, h.at - way * out] {
            let mut s = pair(h.at + way * out, START);
            let mut bots = Bots::default();
            let mut told = false;
            let brain = Act(move |_: &View, o: &mut Orders| {
                if !told {
                    o.go_up(to, floor(to), 0.5, true);
                    told = true;
                }
            });
            bots.add(0, Temper::default(), 1, Box::new(brain));
            let there = (0..30 * 60).any(|_| {
                let pads = bots.pads(s.snapshot());
                s.play_step(pads);
                s.snapshot().actors[0].at.distance(to) < 0.7
            });
            let a = s.snapshot().actors[0];
            assert!(there, "{way} to {to}: {} {}", a.at, a.lift);
            assert!((a.lift - floor(a.at)).abs() < 0.1, "{} {}", a.at, a.lift);
        }
    }
}

#[test]
fn scripts_see_who_stands_higher_and_the_spell_that_comes() {
    let (low, high) = slope(7.);
    for (me, foe) in [(low, high), (high, low)] {
        let mut s = pair(foe, me);
        for item in ["A03", "G02", "X01"] {
            s.equip(0, item);
        }
        let eyes = Arc::new(Mutex::new((false, false)));
        let mine = eyes.clone();
        let mut bots = Bots::default();
        let watch = Act(move |view: &View, o: &mut Orders| {
            let mut eyes = mine.lock().unwrap();
            eyes.0 |= view.person(0).is_some();
            eyes.1 |= view.spells.iter().any(|v| v.meets.is_some());
            o.walk = Walk::Stay;
        });
        let cast = Act(move |_: &View, o: &mut Orders| {
            o.hold(Spell::Beam, 1, Target::Place(me), 60.);
        });
        bots.add(0, Temper::default(), 1, Box::new(cast));
        bots.add(1, Temper::default(), 1, Box::new(watch));
        for _ in 0..240 {
            let pads = bots.pads(s.snapshot());
            s.play_step(pads);
        }
        assert_eq!(*eyes.lock().unwrap(), (true, true), "from {me}");
    }
}

#[test]
fn what_is_dropped_lies_on_the_slope_and_can_be_picked_up() {
    let (at, _) = slope(0.);
    let mut s = pair(at, START);
    s.stage().1.fighters[0].gear.pack = vec![Thing::new(3)];
    let drop = Pad {
        aim: at + Vec2::X,
        pick: Some(Pick::DropPack(0)),
        ..Pad::default()
    };
    s.play_step([drop, Pad::default()]);
    for _ in 0..90 {
        s.play_step([Pad::default(); 2]);
    }
    let near = |s: &Server| {
        let play = s.snapshot().play.as_ref().unwrap();
        let mut all = play.items.iter().filter(|l| l.at.distance(at) < 3.);
        all.next().map(|l| (l.at, l.lift))
    };
    let (lies, lift) = near(&s).expect("it is gone");
    assert!((lift - floor(lies)).abs() < 0.15, "{lies} {lift}");
    for t in 0..120 {
        let pad = Pad {
            aim: lies,
            pickup: t % 20 == 5,
            ..Pad::default()
        };
        s.play_step([pad, Pad::default()]);
    }
    assert_eq!(near(&s), None);
}

#[test]
fn a_body_falls_on_the_slope_and_the_grave_is_found() {
    for at in [slope(0.).0, hill().at] {
        fixed::numbers();
        let mut s = Server::river(&[ash()]);
        put(&mut s, 0, at);
        s.stage().0[0].hp = 0.;
        for _ in 0..600 {
            s.play_step([Pad::default()]);
        }
        let a = s.snapshot().actors[0];
        assert!(a.at.distance(at) < 6., "{at}: {}", a.at);
        assert!((a.lift - floor(a.at)).abs() < 0.3, "{} {}", a.at, a.lift);
        // Whoever holds the button gives up the body.
        for _ in 0..600 {
            let hold = Pad {
                aim: a.at + Vec2::X,
                hold: true,
                ..Pad::default()
            };
            s.play_step([hold]);
        }
        let play = s.snapshot().play.as_ref().unwrap();
        assert!(!play.graves.is_empty(), "no grave from {at}");
        for g in &play.graves {
            assert!(foot::walkable(g.at), "{}", g.at);
            assert!(g.at.distance(at) < 40., "{}", g.at);
        }
    }
}

#[test]
fn a_saved_world_wakes_up_on_the_top() {
    fixed::numbers();
    let ash = ash();
    for at in [hill().at, slope(0.).0] {
        let mut s = Server::river(std::slice::from_ref(&ash));
        put(&mut s, 0, at);
        s.play_step([Pad::default()]);
        let save = Moment::of(s.snapshot(), &Default::default(), &Default::default());
        let text = serde_json::to_vec(&save).unwrap();
        let again: Moment = serde_json::from_slice(&text).unwrap();
        let a = again.wake(vec![ash.clone()], 1).0.snapshot().actors[0];
        assert!(a.at.distance(at) < 0.1, "{at}: {}", a.at);
        assert!((a.lift - floor(a.at)).abs() < 0.1, "{at}: {}", a.lift);
    }
}

/// Rider and animal stay together on the ground, up one side and down the other.
#[test]
fn a_rider_comes_over_the_hill() {
    let h = hill();
    // Beside the middle, for things stand on the top.
    let begin = h.at + vec2(h.top + 3., -h.foot - 2.);
    fixed::numbers();
    let mut s = Server::river(&[ash()]);
    let (a, p) = s.stage();
    let j = (0..p.fighters.len())
        .find(|&j| a[j].kind == Body::Beast(Beast::Donkey) && p.fighters[j].mount.is_none())
        .unwrap();
    p.fighters[j].mount = Some(Box::default());
    p.fighters[j].mount.as_mut().unwrap().owner = "Ash".into();
    put(&mut s, 0, begin);
    put(&mut s, j, begin + Vec2::X);
    s.play_step([Pad {
        pick: Some(Pick::Mount(Order::Ride(j))),
        ..Pad::default()
    }]);
    assert_eq!(
        s.snapshot().play.as_ref().unwrap().fighters[0].saddle,
        Some(j)
    );
    let mut high = 0f32;
    for t in 0..60 * 60 {
        s.play_step([Pad {
            aim: s.snapshot().actors[0].at + Vec2::Y * 4.,
            movement: Vec2::Y,
            ..Pad::default()
        }]);
        let (me, animal) = (s.snapshot().actors[0], s.snapshot().actors[j]);
        for b in [me, animal] {
            let off = b.lift - floor(b.at);
            assert!(
                off.abs() < 0.15,
                "tick {t}: {} is {off} off the ground",
                b.at
            );
        }
        assert!(me.at.distance(animal.at) < 1., "{} {}", me.at, animal.at);
        high = high.max(me.lift);
        if me.at.y > h.at.y + h.foot {
            assert!(high > h.height * 0.5, "only {high} high");
            return;
        }
    }
    panic!("got only to {}", s.snapshot().actors[0].at);
}

/// A push throws a little less far uphill and a little farther downhill, and nobody ends up in the
/// earth or the air.
#[test]
fn who_is_pushed_slides_along_the_slope() {
    let thrown = |a: Vec2, b: Vec2| {
        let mut s = pair(a, b);
        for item in ["A03", "G02", "X01", "X02"] {
            s.equip(0, item);
        }
        for t in 0..180 {
            let pad = Pad {
                aim: b,
                ground: b,
                power: 2,
                action: (t < 60).then_some(Action::Cast(Spell::Push)),
                ..Pad::default()
            };
            s.play_step([pad, Pad::default()]);
            let p = &s.snapshot().actors[1];
            let off = p.lift - floor(p.at);
            assert!(off > -0.1, "tick {t}: {} is {off} under the ground", p.at);
        }
        let p = &s.snapshot().actors[1];
        let off = p.lift - floor(p.at);
        assert!(off.abs() < 0.1, "{} ends {off} off the ground", p.at);
        p.at.distance(b)
    };
    let flat = thrown(FLAT, FLAT + Vec2::X * 2.);
    let (low, high) = slope(2.);
    let (up, down) = (thrown(low, high), thrown(high, low));
    println!("flat {flat}, up {up}, down {down}");
    assert!(flat > 0.5, "{flat}");
    for way in [up, down] {
        assert!(
            (way / flat - 1.).abs() < 0.35,
            "flat {flat}, up {up}, down {down}"
        );
    }
}

/// Everything that grows or was built on the hill stands on the slope, not under it.
#[test]
fn what_stands_on_the_hill_stands_on_its_ground() {
    let hill = TERRAIN.hills[0];
    let near = |p: Vec2| p.distance(hill.at) < hill.foot;
    let set: Vec<_> = TERRAIN.landmarks.iter().filter(|m| near(m.at)).collect();
    assert!(set.len() >= 3, "{}", set.len());
    for m in set {
        let (foot, ground) = (m.foot(), TERRAIN.hill(m.at));
        assert!(foot <= ground + 0.01, "{}: {foot} over {ground}", m.at);
        assert!(ground - foot < 1.2, "{}: {foot} under {ground}", m.at);
    }
    let s = Server::world();
    let world = s.snapshot();
    for a in world.actors.iter().filter(|a| a.kind.rooted()) {
        let ground = TERRAIN.hill(a.at);
        if a.lift >= 0. && ground > 0. {
            assert!(
                (0. ..0.8).contains(&(ground - a.lift)),
                "{} {}",
                a.at,
                a.lift
            );
        }
    }
}
