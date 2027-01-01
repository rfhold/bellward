//! What animals do in the game.
use super::{ground::open, herds::*, mind::watched, *};
use crate::{
    build::TOWN,
    sim::{
        Actor, BOOK, Body, DT, Numbers, Part, Server, Snapshot, Spell, WORLD, foot,
        items::{self, Thing},
        play::{Action, Fighter, Pad},
        start::START,
    },
    terrain::TERRAIN,
};
use glam::{Vec2, Vec3, vec2};

mod boss;
mod duel;
mod island;
mod keys;
mod minds;
mod places;
mod returning;
mod upright;
mod watch;
mod wings;

const AT: Vec2 = Vec2::new(-1., 1.2);

#[test]
fn the_desert_opens_with_fifty_five_mobs_on_sand() {
    let world = Server::world();
    for (kind, want) in [(Beast::Camel, 20), (Beast::Scorpion, 35)] {
        let herd = world
            .snapshot()
            .actors
            .iter()
            .filter(|a| a.kind == Body::Beast(kind));
        assert_eq!(herd.clone().count(), want);
        for p in herd {
            assert!(TERRAIN.soil(p.at).sand > 0.5, "{kind:?} at {}", p.at);
            assert!(WORLD.room(p.at, p.lift));
            assert_eq!(TERRAIN.depth(p.at), 0.);
            assert_eq!(WORLD.stand(p.at, p.lift), p.lift);
        }
    }
}

fn whole(kind: Beast) -> f32 {
    Numbers::default().animal(kind).health
}

fn part(name: &str, at: Vec2, kit: &[&'static str]) -> Part {
    Part {
        name: name.into(),
        at,
        dir: Vec2::X,
        human: 0,
        kit: kit.to_vec(),
        runes: 0,
        skills: Default::default(),
    }
}
/// Two people on the small field, without trees between them. The second is an animal if asked for.
fn pair(kind: Option<Beast>, gap: f32, kit: &[&'static str]) -> Server {
    let people = [part("One", AT, kit), part("Two", AT + Vec2::X * gap, &[])];
    let mut s = Server::crowd(5, &people);
    s.endless(0, true);
    let (actors, play) = s.stage();
    play.items.clear();
    for a in actors.iter_mut().filter(|a| a.kind.rooted()) {
        (a.kind, a.hp) = (Body::Gone, 0.);
    }
    if let Some(kind) = kind {
        let at = actors[1].at;
        actors[1] = body(kind, at, Vec2::Y, 0., &Numbers::default());
        play.fighters[1] = fighter(Animal::new(kind, 1), at);
    }
    s
}
/// Leads the first one as an animal.
fn led(kind: Beast) -> Server {
    let mut s = pair(None, 6., &[]);
    s.become_beast(kind);
    s
}
fn step(s: &mut Server, pad: Pad) {
    s.play_step([pad, Pad::default()]);
}
fn hp(s: &Server) -> f32 {
    s.snapshot().actors[1].hp
}

#[test]
fn every_body_has_its_own_gaits() {
    assert_eq!(Beast::ALL.len(), 33);
    for &kind in Beast::ALL {
        let m = kind.model();
        assert!(!kind.upright());
        let moves = |clip| {
            let start = m.sample(clip, 0.);
            let later = m.sample(clip, m.length(clip) * 0.31);
            assert!(
                start.hips != later.hips || start.turns != later.turns,
                "{kind:?} {clip:?}"
            );
        };
        for clip in [Clip::Walking, Clip::Running, Clip::Falling, Clip::Rising] {
            moves(clip);
        }
        if kind == Beast::Vampire {
            moves(Clip::ToBat);
            moves(Clip::Landing);
            for clip in [Clip::Flying, Clip::Gliding] {
                assert_ne!(BAT.sample(clip, 0.).turns, BAT.sample(clip, 0.3).turns);
            }
        } else if kind.row().flies.is_some() {
            for clip in [Clip::TakeOff, Clip::Flying, Clip::Landing] {
                moves(clip);
            }
        }
    }
}

#[test]
fn a_goblin_walks_falls_and_gets_up_with_its_own_joints() {
    let mut s = led(Beast::Goblin);
    let first = s.snapshot().actors[0];
    let pad = Pad {
        movement: Vec2::X,
        ..Default::default()
    };
    for _ in 0..40 {
        step(&mut s, pad);
    }
    let (actors, play) = s.stage();
    let p = &actors[0];
    assert!(p.at.x > first.at.x + 0.4);
    let f = &mut play.fighters[0];
    let m = Beast::Goblin.model();
    assert_eq!(f.limbs(p).len(), m.joints.len());
    f.impulse = Vec3::X * 2.;
    for _ in 0..12 {
        step(&mut s, Pad::default());
    }
    let (actors, play) = s.stage();
    let (p, f) = (&actors[0], &play.fighters[0]);
    let limbs = f.limbs(p);
    let pose = m.sample(Clip::Falling, f.down_ticks as f32 * DT);
    let expected = m.limbs(&pose, Vec3::ZERO, pose::yaw(p.dir));
    assert!(f.doll.is_some());
    for (limb, want) in limbs.iter().zip(expected) {
        assert!(limb.turn.abs_diff_eq(want.turn, 0.0001));
    }
    for _ in 0..300 {
        step(&mut s, Pad::default());
        let f = &s.stage().1.fighters[0];
        if f.doll.is_none() {
            assert_eq!(f.clips().unwrap().act.unwrap().clip, Clip::Rising);
            return;
        }
    }
    panic!("the goblin never got up");
}
/// How much health the first takes from the second with this, in three seconds.
fn harm(kind: Option<Beast>, act: Action, gap: f32, kit: &[&'static str]) -> f32 {
    let mut s = pair(kind, gap, kit);
    let first = hp(&s);
    let mut low = first;
    for t in 0..240 {
        let at = s.snapshot().actors[1].at;
        let pad = Pad {
            aim: at,
            ground: at,
            power: 1,
            action: (t % 100 < 70).then_some(act),
            ..Default::default()
        };
        step(&mut s, pad);
        low = low.min(hp(&s));
    }
    first - low
}

#[test]
fn whatever_hurts_a_human_hurts_every_animal() {
    let mut hurting = 0;
    let all = BOOK.into_iter().chain([Spell::Lance, Spell::Vortex]);
    for spell in all {
        for gap in [1.1, 3.2] {
            let human = harm(None, Action::Cast(spell), gap, &["G04"]);
            if human <= 0. {
                continue;
            }
            hurting += 1;
            for &kind in Beast::ALL {
                let got = harm(Some(kind), Action::Cast(spell), gap, &["G04"]);
                println!(
                    "{spell:?} at {gap}: human {human:.1}, {} {got:.1}",
                    kind.name()
                );
                assert!(
                    got > 0.,
                    "{spell:?} does nothing to a {} at {gap}",
                    kind.name()
                );
            }
        }
    }
    assert!(hurting > 14, "{hurting}");
    let arms: [(Action, f32, &[&str]); 4] = [
        (Action::Sword, 0.9, &["A03"]),
        (Action::Knife, 0.8, &["B03"]),
        (Action::Punch, 0.7, &[]),
        (Action::Bow, 5., &["C01", "D01"]),
    ];
    for (act, gap, kit) in arms {
        let human = harm(None, act, gap, kit);
        assert!(human > 0., "{act:?} does nothing to a human");
        for &kind in Beast::ALL {
            let got = harm(Some(kind), act, gap, kit);
            println!("{act:?}: human {human:.1}, {} {got:.1}", kind.name());
            assert!(got > 0., "{act:?} does nothing to a {}", kind.name());
        }
    }
}

#[test]
fn the_threefold_pendant_counts_against_animals_too() {
    let first = |kind, act, gap, kit: &[&'static str]| {
        let mut s = pair(Some(kind), gap, kit);
        let whole = hp(&s);
        for _ in 0..200 {
            let at = s.snapshot().actors[1].at;
            let pad = Pad {
                aim: at,
                ground: at,
                power: 1,
                action: Some(act),
                ..Default::default()
            };
            step(&mut s, pad);
            if hp(&s) < whole {
                return whole - hp(&s);
            }
        }
        panic!("{act:?} did not hit a {}", kind.name());
    };
    for &kind in Beast::ALL {
        for (act, gap) in [(Action::Punch, 0.7), (Action::Cast(Spell::Beam), 1.6)] {
            let plain = first(kind, act, gap, &[]);
            let worn = first(kind, act, gap, &[items::THREEFOLD]);
            let want = (3. * plain).min(whole(kind));
            // A large body has so much health that the last digits of a blow are lost.
            let near = 0.001 + whole(kind) * f32::EPSILON * 4.;
            assert!((worn - want).abs() < near, "{act:?} {plain} {worn}");
        }
    }
}

#[test]
fn animals_freeze_burn_fall_and_heal() {
    for &kind in Beast::ALL {
        let mut s = pair(Some(kind), 3., &[]);
        s.stage().1.fighters[1].frozen = 1.2;
        step(&mut s, Pad::default());
        let at = s.snapshot().actors[1].at;
        assert!(s.snapshot().play.as_ref().unwrap().fighters[1].frozen > 0.);
        s.stage().1.fighters[1].frozen = 0.;
        for _ in 0..60 {
            let pad = Pad {
                aim: at,
                ground: at,
                action: Some(Action::Cast(Spell::Fire)),
                ..Default::default()
            };
            step(&mut s, pad);
            s.stage().0[1].hp = whole(kind);
        }
        assert!(
            s.snapshot().actors[1].heat > 0.,
            "a {} does not burn",
            kind.name()
        );
        (0..120).for_each(|_| step(&mut s, Pad::default()));
        s.stage().0[1].hp = whole(kind) * 0.4;
        let mass = kind.model().mass;
        s.shove(1, Vec3::new(3., 2., 0.) * mass);
        step(&mut s, Pad::default());
        let doll = |s: &Server| {
            s.snapshot().play.as_ref().unwrap().fighters[1]
                .doll
                .is_some()
        };
        assert!(doll(&s), "{} stands like a rock", kind.name());
        let up = (0..400).find(|_| {
            step(&mut s, Pad::default());
            !doll(&s)
        });
        assert!(up.is_some(), "{} never gets up", kind.name());
        // Healing works, and stops at its own health.
        let near = hp(&s).max(whole(kind) - 25.);
        s.stage().0[1].hp = near;
        for _ in 0..600 {
            let at = s.snapshot().actors[1].at;
            let pad = Pad {
                aim: at,
                ground: at,
                power: 3,
                action: Some(Action::Cast(Spell::Link)),
                ..Default::default()
            };
            step(&mut s, pad);
        }
        assert_eq!(hp(&s), whole(kind), "{}", kind.name());
    }
}

#[test]
fn a_heavy_body_does_not_amplify_a_shove() {
    let mut worst = 0f32;
    for kind in [Beast::Donkey, Beast::Crocodile, Beast::Dragon] {
        let mut s = pair(Some(kind), 4., &[]);
        let at = s.snapshot().actors[1].at;
        s.shove(1, Vec3::new(3., 2., 0.) * kind.model().mass);
        let mut far: f32 = 0.;
        for _ in 0..(1. / DT) as usize {
            step(&mut s, Pad::default());
            far = far.max(at.distance(s.snapshot().actors[1].at));
        }
        println!("{}: {far:.2} m", kind.name());
        worst = worst.max(far);
    }
    assert!(worst < 4., "a body flew {worst:.2} m");
}

/// The corners of each hoof or claw, against its joint.
fn soles(kind: Beast) -> Vec<(usize, Vec<Vec3>)> {
    let m = kind.model();
    let foot = |name: &str| match m.build {
        Build::Bird => name.starts_with("Toes"),
        Build::Upright if matches!(kind, Beast::Werewolf | Beast::Imp) => name.starts_with("Toes"),
        _ => name.starts_with("ForeFoot") || name.starts_with("Foot"),
    };
    let glb = Glb::open(kind.file());
    let mut out: Vec<(usize, Vec<Vec3>)> = (m.joints.iter().enumerate())
        .filter(|(_, j)| foot(&j.name))
        .map(|(i, _)| (i, vec![]))
        .collect();
    for piece in glb.pieces() {
        let from = &piece["attributes"];
        let places = glb.vectors(&from["POSITION"]);
        let slots = glb.slots(&from["JOINTS_0"]);
        let weights = glb.floats::<4>(&from["WEIGHTS_0"]);
        for ((p, slots), weights) in places.into_iter().zip(slots).zip(weights) {
            for (joint, corners) in &mut out {
                let mine = (0..4).any(|k| usize::from(slots[k]) == *joint && weights[k] > 0.95);
                if mine {
                    corners.push(p - m.joints[*joint].rest);
                }
            }
        }
    }
    out
}
/// How far a hoof on the ground moves over it, at an even speed.
#[test]
fn feet_do_not_slide() {
    // The skeleton takes a person's steps and the ghost floats.
    for &kind in Beast::ALL
        .iter()
        .filter(|k| !k.upright() && **k != Beast::Ghost)
    {
        let row = kind.row();
        let m = kind.model();
        let soles = soles(kind);
        let feet = match m.build {
            Build::Bird | Build::Upright => 2,
            Build::ManyLegs => 8,
            _ => 4,
        };
        assert_eq!(soles.len(), feet);
        assert!(soles.iter().all(|(_, corners)| corners.len() > 5));
        for (speed, sprint, share) in [
            (row.paces[0], false, row.paces[0] / row.paces[1]),
            (m.walk.speed, false, m.walk.speed / row.paces[1]),
            (row.paces[1], false, 1.),
            (row.paces[2], true, 1.),
        ] {
            let mut s = led(kind);
            s.stage().0[1].at = vec2(9., 9.);
            // Limbs of two ticks, and how far each foot slid since it came down.
            let mut old: Option<Vec<Limb>> = None;
            let mut slid = vec![0f32; soles.len()];
            let mut most = 0f32;
            let mut steps = 0;
            // A running biped spends fewer ticks in contact with the ground.
            let ticks = if m.build == Build::Upright { 300 } else { 150 };
            for t in 0..ticks {
                let a = s.snapshot().actors[0];
                if t > 60 {
                    let f = &s.snapshot().play.as_ref().unwrap().fighters[0];
                    let limbs = f.limbs(&a);
                    if let Some(old) = &old {
                        for (slid, (joint, corners)) in slid.iter_mut().zip(&soles) {
                            let two = corners
                                .iter()
                                .map(|c| [old, &limbs].map(|l| l[*joint].point(*c)));
                            let low =
                                two.min_by(|a, b| (a[0].y + a[1].y).total_cmp(&(b[0].y + b[1].y)));
                            let [was, now] = low.unwrap();
                            // The corner that carries it stays where it is. The claws of a dragon
                            // dig in as its foot comes down and rolls off, and carry nothing then.
                            let tall = m.shoulder.max(0.5);
                            let carries =
                                m.build != Build::Dragon || (now.y - was.y).abs() < 0.0015 * tall;
                            if was.y.max(now.y) >= 0.004 * tall {
                                *slid = 0.;
                            } else if carries {
                                *slid += now.x - was.x;
                                most = most.max(slid.abs());
                                steps += 1;
                            }
                        }
                    }
                    old = Some(limbs);
                    assert!((a.locomotion.length() - speed).abs() < 0.1 * speed, "{a:?}");
                }
                // A field without an end.
                s.stage().0[0].at.x = 0.;
                for limb in old.iter_mut().flatten() {
                    limb.at.x -= a.at.x;
                }
                let pad = Pad {
                    movement: Vec2::X * share,
                    aim: Vec2::X * 50.,
                    sprint,
                    ..Default::default()
                };
                step(&mut s, pad);
            }
            println!(
                "{} at {speed:.2} m/s: {:.1} cm, {steps} steps",
                kind.name(),
                most * 100.
            );
            assert!(steps > 40, "a {} at {speed}: {steps}", kind.name());
            assert!(most < 0.02, "a {} slides {most} at {speed}", kind.name());
        }
    }
}

#[test]
fn an_animal_can_be_played_and_is_refused_what_it_cannot_do() {
    for &kind in Beast::ALL {
        let row = kind.row();
        let mut s = led(kind);
        s.stage().0[1].at = vec2(9., 9.);
        let me = |s: &Server| s.snapshot().actors[0];
        let body = |s: &Server| {
            let f = &s.snapshot().play.as_ref().unwrap().fighters[0];
            (*f.beast.clone().unwrap(), f.gear.clone())
        };
        let go = |sprint| Pad {
            movement: Vec2::X,
            sprint,
            ..Default::default()
        };
        for (sprint, pace) in [(false, row.paces[1]), (true, row.paces[2])] {
            s.stage().0[0].at = vec2(-7., 1.2);
            (0..50).for_each(|_| step(&mut s, go(sprint)));
            let speed = me(&s).locomotion.length();
            assert!((speed - pace).abs() < 0.05 * pace, "{speed} for {pace}");
        }
        s.stage().0[0].at = AT;
        (0..60).for_each(|_| step(&mut s, Pad::default()));
        // A leap on the roll key.
        if row.moves.iter().any(|m| matches!(m.what, What::Leap)) {
            let from = me(&s).at;
            let roll = Pad {
                roll: true,
                ..Default::default()
            };
            step(&mut s, roll);
            assert!(body(&s).0.leaping());
            (0..90).for_each(|_| step(&mut s, Pad::default()));
            assert!(me(&s).at.distance(from) > 0.2 * row.paces[1], "no leap");
        }
        // It eats on the key that picks up, and the thing stays where it is.
        let thing = Thing::new(items::index("A02").unwrap());
        let (p, lift) = (me(&s).at, me(&s).lift);
        let (actors, play) = s.stage();
        play.lay(thing, p, lift, actors);
        let lying = play.items.len();
        let pickup = Pad {
            pickup: true,
            ..Default::default()
        };
        step(&mut s, pickup);
        (0..40).for_each(|_| step(&mut s, Pad::default()));
        assert_eq!(body(&s).0.eating, !kind.upright());
        assert_eq!(s.snapshot().play.as_ref().unwrap().items.len(), lying);
        // No spell, no weapon, no guard, no ring, no potion.
        let effects = s.snapshot().effects.len();
        for act in [
            Action::Cast(Spell::Fire),
            Action::Cast(Spell::Mend),
            Action::Block,
        ] {
            // For some that is the key of a move.
            if act == Action::Block && row.moves.iter().any(|m| m.button == Button::Right) {
                continue;
            }
            for _ in 0..40 {
                let pad = Pad {
                    action: Some(act),
                    ring: Some(0),
                    quaff: true,
                    power: 3,
                    ..Default::default()
                };
                step(&mut s, pad);
            }
        }
        let (b, gear) = body(&s);
        assert_eq!(s.snapshot().effects.len(), effects);
        assert!(gear.pack.is_empty() && b.striking().is_none());
        // Its blow lands and throws nobody's gear about.
        if kind == Beast::Skeleton {
            keys::arm(&mut s, &["A01", "H01"]);
        }
        let (at, dir) = (me(&s).at, me(&s).dir);
        let left = row.moves.iter().position(|m| m.button == Button::Left);
        let rear =
            left.is_some_and(|i| matches!(row.moves[i].what, What::Blow(b) if b.way == Way::Rear));
        let way = if rear { -dir } else { dir };
        s.stage().0[1].at = at + way * (kind.arm() + 0.1);
        (0..60).for_each(|_| step(&mut s, Pad::default()));
        let mut took = 0.;
        for t in 0..150 {
            let pad = Pad {
                aim: s.snapshot().actors[1].at,
                action: (t == 0).then_some(Action::Sword),
                ..Default::default()
            };
            step(&mut s, pad);
            if took == 0. {
                // Poison takes more later.
                took = 100. - hp(&s);
            }
        }
        let damage = left.map_or(0., |i| Numbers::default().animal(kind).moves[i].damage);
        assert!((took - damage).abs() < 0.01, "{} takes {took}", kind.name());
    }
}

/// The world with the player far off.
fn world() -> Server {
    Server::river(&[part("One", START, &[])])
}
fn animals(s: &Snapshot) -> impl Iterator<Item = (usize, &Actor, &Fighter)> {
    let play = s.play.as_ref().unwrap();
    let all = s.actors.iter().zip(&play.fighters).enumerate();
    all.filter(|(_, (_, f))| f.beast.is_some())
        .map(|(i, (a, f))| (i, a, f))
}

#[test]
fn herds_stand_on_free_ground() {
    let s = world();
    let count: usize = HERDS.iter().map(|h| h.count).sum();
    assert_eq!(animals(s.snapshot()).count(), count);
    for (_, a, f) in animals(s.snapshot()) {
        let kind = f.beast.as_ref().unwrap().kind;
        assert_eq!((a.kind, a.hp), (Body::Beast(kind), whole(kind)));
        let ground =
            ground::Ground::of(kind, &s.snapshot().play.as_ref().unwrap().land).at_lift(a.lift);
        assert!(
            ground.free(a.at) && START.distance(a.at) > 12.,
            "{kind:?} at {}",
            a.at
        );
        assert!(f.name.is_empty() && !f.led && f.gear.pack.is_empty());
    }
}
/// An effect knows whom it has hit already, however many there are.
#[test]
fn whoever_comes_after_the_64th_is_hit_like_the_first() {
    let taken = |spell: Spell, id: usize| {
        let place = |i: usize| match i {
            0 => START,
            i if i == id => START + Vec2::X * 1.4,
            i => {
                let round = Vec2::from_angle(i as f32 * 2.4) * (1.2 * (i as f32).sqrt());
                foot::nearest(vec2(44., 6.) + round, open).unwrap().0
            }
        };
        let people: Vec<Part> = (0..90)
            .map(|i| part(&format!("P{i}"), place(i), &["G04"]))
            .collect();
        let mut s = Server::river(&people);
        s.endless(0, true);
        let first = s.snapshot().actors[id];
        // Health lost, cold and metres thrown.
        let mut most = [0_f32; 3];
        for t in 0..150 {
            let at = s.snapshot().actors[id].at;
            let mut pads = vec![Pad::default(); people.len()];
            pads[0] = Pad {
                aim: at,
                ground: at,
                power: 1,
                action: (t < 100).then_some(Action::Cast(spell)),
                ..Default::default()
            };
            s.play_step(pads);
            let a = s.snapshot().actors[id];
            let now = [first.hp - a.hp, a.chill, a.at.distance(first.at)];
            (most.iter_mut().zip(now)).for_each(|(most, now)| *most = most.max(now));
        }
        most
    };
    let mut felt = 0;
    for spell in BOOK {
        let (first, late) = (taken(spell, 1), taken(spell, 80));
        println!("{spell:?}: {first:.2?} and {late:.2?}");
        assert_eq!(first, late, "{spell:?}");
        felt += usize::from(first.iter().any(|x| *x > 0.));
    }
    assert!(felt > 12, "{felt}");
}

#[test]
fn animals_sleep_until_somebody_can_see_them() {
    let mut s = world();
    let wait = |s: &mut Server, n: u32| (0..n).for_each(|_| s.play_step([Pad::default()]));
    let asleep = |s: &Server, id: usize| {
        let play = s.snapshot().play.as_ref().unwrap();
        Beast::asleep(&play.fighters[id])
    };
    wait(&mut s, 130);
    let all: Vec<(usize, Vec2)> = animals(s.snapshot()).map(|(i, a, _)| (i, a.at)).collect();
    let far: Vec<_> = (all.iter().copied())
        .filter(|(_, at)| at.distance(START) > 75.)
        .collect();
    assert!(far.len() > 8 && far.len() < all.len(), "{}", far.len());
    for &(id, at) in &all {
        let gap = at.distance(START);
        let beast = s.snapshot().play.as_ref().unwrap().fighters[id]
            .beast
            .as_ref()
            .unwrap();
        assert!(
            gap < 75. || asleep(&s, id),
            "{gap} m to {} #{id} at {at}: {:?} {:?}",
            beast.kind.name(),
            beast.place,
            beast.act
        );
        assert!(gap > 60. || !asleep(&s, id), "{gap}");
    }
    wait(&mut s, 1200);
    for &(id, at) in &far {
        assert_eq!(s.snapshot().actors[id].at, at);
    }

    // Somebody comes, and it goes on with its life before it can be seen.
    let (id, at) = far[0];
    let place = foot::nearest(at + vec2(40., 0.), open).unwrap().0;
    s.stage().0[0].at = place;
    wait(&mut s, 7);
    assert!(!asleep(&s, id));
    let mut moved = false;
    for _ in 0..3600 {
        wait(&mut s, 1);
        moved |= s.snapshot().actors[id].at.distance(at) > 0.5;
    }
    assert!(moved);

    // Whatever touches one wakes it at once.
    let far = |s: &Server| {
        let mut all = animals(s.snapshot());
        let found = all.find(|(i, a, _)| asleep(s, *i) && a.at.distance(place) > 75.);
        found.unwrap().0
    };
    let id = far(&s);
    s.stage().0[id].velocity = vec2(3., 0.);
    wait(&mut s, 1);
    assert!(!asleep(&s, id));
    let id = far(&s);
    s.stage().0[id].heat = 2.;
    wait(&mut s, 1);
    assert!(!asleep(&s, id));
}

#[test]
fn a_dead_animal_gives_what_it_has_goes_away_and_another_comes() {
    let mut s = world();
    let herds: Vec<usize> = vec![0, 3, 5];
    let first: Vec<usize> = herds
        .iter()
        .map(|h| 1 + HERDS[..*h].iter().map(|h| h.count).sum::<usize>())
        .collect();
    for &id in &first {
        s.stage().0[id].hp = 0.;
    }
    let lying = s.snapshot().play.as_ref().unwrap().items.len();
    let at: Vec<Vec2> = first.iter().map(|&i| s.snapshot().actors[i].at).collect();
    (0..60 * 5).for_each(|_| s.play_step([Pad::default()]));
    for &id in &first {
        let play = s.snapshot().play.as_ref().unwrap();
        assert!(play.fighters[id].doll.is_some() && play.fighters[id].ghost.is_none());
        assert_eq!(play.items.len(), lying);
        assert!(play.graves.is_empty());
    }
    (0..60 * 5).for_each(|_| s.play_step([Pad::default()]));
    let play = s.snapshot().play.as_ref().unwrap();
    let n = Numbers::default();
    for ((&id, &at), &h) in first.iter().zip(&at).zip(&herds) {
        let kind = HERDS[h].kind;
        assert_eq!(s.snapshot().actors[id].kind, Body::Gone);
        assert!(play.fighters[id].doll.is_none());
        for y in (n.animal(kind).drops.iter()).filter(|y| y.percent == 100.) {
            let near = |l: &&items::Loose| l.item == y.item && l.at.distance(at) < 4.;
            let there: u16 = (play.items[lying..].iter().filter(near))
                .map(|l| l.count)
                .sum();
            let name = items::ITEMS[usize::from(y.item)].name;
            assert_eq!(there, y.pieces, "{name} of a {}", kind.name());
        }
    }
    // Nobody comes while somebody looks.
    let soon = |s: &mut Server, id: usize| {
        let f = &mut s.stage().1.fighters[id];
        f.beast.as_mut().unwrap().dead += 60. * 8.;
    };
    let home = HERDS[0].at;
    s.stage().0[0].at = home;
    soon(&mut s, first[0]);
    (0..130).for_each(|_| s.play_step([Pad::default()]));
    assert_eq!(s.snapshot().actors[first[0]].kind, Body::Gone);
    s.stage().0[0].at = START;
    first.iter().for_each(|&id| soon(&mut s, id));
    (0..130).for_each(|_| s.play_step([Pad::default()]));
    for (&id, &h) in first.iter().zip(&herds) {
        let (a, herd) = (s.snapshot().actors[id], &HERDS[h]);
        assert_eq!((a.kind, a.hp), (Body::Beast(herd.kind), whole(herd.kind)));
        assert!(a.at.distance(herd.at) < herd.radius + 2.);
        let play = s.snapshot().play.as_ref().unwrap();
        assert!(!watched(
            &s.snapshot().actors[..1],
            &play.fighters[..1],
            a.at,
            40.
        ));
    }
}
#[test]
fn half_of_the_stags_give_an_antler() {
    let n = Numbers::default();
    let given = |k: usize| {
        let mut b = Animal::new(Beast::Stag, k);
        b.born = vec2(k as f32 * 0.37, 3.);
        leaves(&b, Vec2::ZERO, &n).len() - 2
    };
    let antlers: usize = (0..2000).map(given).sum();
    assert!((900..1100).contains(&antlers), "{antlers}");
}

#[test]
fn a_hundred_thousand_kills_of_each_kind_match_the_drop_table() {
    const KILLS: usize = 100_000;
    let n = crate::sim::Balance::read(include_str!("../../../assets/balance.txt")).unwrap();
    let mut rare = 0;
    for &kind in Beast::ALL {
        let drops = &n.animal(kind).drops;
        assert!(!drops.is_empty(), "{kind:?}");
        let mut totals = vec![0usize; items::ITEMS.len()];
        for k in 0..KILLS {
            let b = Animal::new(kind, k);
            let given = leaves(&b, AT, &n);
            if k < 10 {
                assert_eq!(given, leaves(&b, AT, &n));
            }
            for (thing, at) in given {
                assert!(at.is_finite());
                if thing.info().id == items::DRAGON_BOOK {
                    assert_eq!(kind, Beast::Dragon);
                    assert_eq!(
                        thing.pages,
                        [items::Page {
                            item: items::index(items::BREATH_PAGE).unwrap(),
                            uses: n.page_uses(items::BREATH_PAGE),
                        }]
                    );
                }
                totals[usize::from(thing.item)] += usize::from(thing.count);
            }
        }
        for d in drops {
            let i = usize::from(d.item);
            let info = &items::ITEMS[i];
            rare += usize::from(info.rare());
            let pieces = usize::from(d.pieces);
            let actual = std::mem::take(&mut totals[i]);
            assert_eq!(actual % pieces, 0);
            let rate = f64::from(d.percent) / 100.;
            let mean = KILLS as f64 * rate;
            let sigma = (mean * (1. - rate)).sqrt();
            let count = actual / pieces;
            assert!(
                count > 0 && (count as f64 - mean).abs() <= 6. * sigma,
                "{kind:?}: {} in {count} kills, expected {mean}",
                info.name
            );
            println!("{kind:?} {}: {count} of {KILLS}", info.id);
        }
        assert!(totals.iter().all(|&n| n == 0));
    }
    assert_eq!(rare, 27);
}

/// Twelve people chase the grazing herds for ten minutes, without predators or swimmers.
#[test]
fn animals_run_only_where_they_can() {
    let grazes = |k| matches!(k, Beast::Stag | Beast::Sheep | Beast::Chicken);
    let around: Vec<Vec2> = HERDS
        .iter()
        .filter(|h| grazes(h.kind))
        .map(|h| h.at)
        .collect();
    let mut people = vec![part("One", START, &[])];
    for i in 0..12 {
        let near = around[i % around.len()] + Vec2::from_angle(i as f32) * 14.;
        let at = crate::sim::foot::nearest(near, open).unwrap().0;
        people.push(part(&format!("P{i}"), at, &[]));
    }
    let mut s = Server::river_with(&people, grazes);
    let first = people.len();
    let (mut fled, mut stuck) = (0u32, 0u32);
    let count = s.snapshot().play.as_ref().unwrap().fighters.len();
    let mut still = vec![0u32; count];
    let (mut shoved, mut astray) = (vec![false; count], 0u32);
    let mut way = vec![Vec2::X; first];
    let mut dice = 1usize;
    for t in 0..36_000u32 {
        let pads: Vec<Pad> = (0..first)
            .map(|i| {
                let p = &s.snapshot().actors[i];
                if (t + i as u32 * 17).is_multiple_of(110) {
                    dice += 1;
                    let roll = crate::draw::rand(dice);
                    way[i] = if i == 0 {
                        Vec2::ZERO
                    } else if roll < 0.55 {
                        let to = animals(s.snapshot()).min_by(|a, b| {
                            (a.1.at.distance(p.at)).total_cmp(&b.1.at.distance(p.at))
                        });
                        (to.unwrap().1.at - p.at).normalize_or(Vec2::X)
                    } else {
                        Vec2::from_angle(roll * 40.)
                    };
                }
                Pad {
                    movement: way[i],
                    aim: p.at + way[i],
                    sprint: (t / 300 + i as u32).is_multiple_of(3),
                    ..Default::default()
                }
            })
            .collect();
        let old: Vec<Vec2> = s.snapshot().actors[..still.len()]
            .iter()
            .map(|a| a.at)
            .collect();
        s.play_step(pads);
        for (i, a, f) in animals(s.snapshot()) {
            let kind = f.beast.as_ref().unwrap();
            let who = kind.kind.name();
            assert!(a.hp > 0., "{who} died at {} in {t}", a.at);
            let inside = a.at.cmpge(WORLD.low).all() && a.at.cmple(WORLD.high).all();
            assert!(inside, "{who} left the world at {}", a.at);
            let house = TOWN.iter().any(|t| t.is_building() && t.inside(a.at, 0));
            let wrong = house || f.depth > 0. || TERRAIN.shore(a.at) >= 0.;
            // Whoever runs into it may push it in, also one of its herd. Then it has to come out by
            // itself.
            let touched = || {
                s.snapshot().actors[..count]
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .any(|(_, q)| {
                        let gap = q.at.distance(a.closest(q.at));
                        gap < q.radius() + a.radius() + 0.1
                    })
            };
            shoved[i] = !open(a.at) && (shoved[i] || touched());
            assert!(!wrong || shoved[i], "{who} {i} went to {} in {t}", a.at);
            astray += u32::from(wrong);
            if kind.doing == Doing::Fleeing {
                fled += 1;
                let slow = a.at.distance(old[i]) / DT < 0.15 * kind.kind.row().paces[2];
                still[i] = if slow { still[i] + 1 } else { 0 };
                stuck += u32::from(still[i] > 45);
            } else {
                still[i] = 0;
            }
        }
    }
    println!("ticks of flight {fled}, against something {stuck}, pushed into water {astray}");
    assert!(astray < fled / 200, "{astray}");
    assert!(fled > 5000, "{fled}");
    assert!((stuck as f32) < 0.01 * fled as f32, "{stuck} of {fled}");
    // They have not run away for good.
    for (_, a, f) in animals(s.snapshot()) {
        let kind = f.beast.as_ref().unwrap();
        let home = &HERDS[kind.mind.as_ref().unwrap().home];
        let far = a.at.distance(home.at) - home.radius;
        assert!(far < 45., "{} is {far} m from home", kind.kind.name());
    }
}

/// Its way home cuts the ground that a tree takes, it turns back from there, and all begins again.
/// A stag once spent a quarter of an hour on this spot.
#[test]
fn a_stag_among_trees_finds_its_way_home() {
    let home = HERDS
        .iter()
        .position(|h| h.kind == Beast::Stag && h.at == vec2(0., -24.))
        .unwrap();
    let mut s = Server::river_with(&[part("One", vec2(30., -30.), &[])], |k| k == Beast::Stag);
    let ours: Vec<usize> = animals(s.snapshot())
        .filter(|(_, _, f)| f.beast.as_ref().unwrap().mind.as_ref().unwrap().home == home)
        .map(|(i, ..)| i)
        .collect();
    // One at a time, or they push each other free.
    let (stag, other) = (ours[0], ours[1]);
    let mut slow = vec![];
    for k in 0..64 {
        // Seen in play: here, and facing one way after another.
        let from = vec2(
            -6.74 + (k % 4) as f32 * 0.03,
            -54.08 + (k % 4) as f32 * 0.045,
        );
        let (actors, _) = s.stage();
        actors[stag].at = from;
        actors[stag].dir = Vec2::from_angle(k as f32 * 0.41);
        actors[other].at = HERDS[home].at;
        let mut seconds = 0;
        while s.snapshot().actors[stag].at.distance(HERDS[home].at) > HERDS[home].radius + 2. {
            for _ in 0..60 {
                s.play_step([Pad::default()]);
            }
            seconds += 1;
            if seconds == 120 {
                slow.push((from, s.snapshot().actors[stag].at));
                break;
            }
        }
    }
    assert!(slow.is_empty(), "{} of 64 stay away: {slow:?}", slow.len());
}

#[test]
fn the_same_seed_gives_the_same_course() {
    let run = || {
        let near = HERDS[3].at + Vec2::X * 9.;
        let mut s = Server::river(&[part("One", near, &[])]);
        s.endless(0, true);
        for t in 0..900 {
            let to = s.snapshot().actors[2].at;
            let pad = Pad {
                aim: to,
                ground: to,
                movement: Vec2::from_angle(t as f32 * 0.01),
                power: 2,
                action: (t % 90 > 40).then_some(Action::Cast(Spell::Fire)),
                ..Default::default()
            };
            s.play_step([pad]);
        }
        let all = animals(s.snapshot()).map(|(_, a, f)| (a.at, a.dir, a.hp, f.limbs(a)));
        format!("{:?}", all.collect::<Vec<_>>())
    };
    assert!(run() == run());
}

/// Prints what animals add to a tick. Run it with `--ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn tick_cost() {
    let people: Vec<Part> = (0..12)
        .map(|i| {
            part(
                &format!("P{i}"),
                START + Vec2::from_angle(i as f32) * 6.,
                &[],
            )
        })
        .collect();
    let near: Vec<Part> = (0..12)
        .map(|i| {
            let h = &HERDS[i % HERDS.len()];
            let at = crate::sim::foot::nearest(h.at + Vec2::from_angle(i as f32) * 13., open);
            part(&format!("P{i}"), at.unwrap().0, &[])
        })
        .collect();
    let took = |people: &[Part], with: bool| {
        let mut best = vec![f64::MAX; 3000];
        for _ in 0..5 {
            let mut s = Server::river(people);
            if !with {
                let (actors, play) = s.stage();
                let n = play.fighters.len();
                play.fighters.truncate(people.len());
                actors.drain(people.len()..n);
                play.land.grove = Some(std::sync::Arc::new(crate::sim::land::Grove::new(actors)));
            }
            for (t, best) in best.iter_mut().enumerate() {
                let pads: Vec<Pad> = (0..people.len())
                    .map(|i| Pad {
                        movement: Vec2::from_angle(t as f32 * 0.013 + i as f32),
                        ..Default::default()
                    })
                    .collect();
                let start = std::time::Instant::now();
                s.play_step(pads);
                *best = best.min(start.elapsed().as_secs_f64() * 1e3);
            }
        }
        best.sort_by(f64::total_cmp);
        let mean = best.iter().sum::<f64>() / best.len() as f64;
        (mean, best[best.len() * 99 / 100], best[best.len() - 1])
    };
    for (name, people) in [("around the start", &people), ("among the herds", &near)] {
        for with in [false, true] {
            let (mean, most, worst) = took(people, with);
            let what = if with {
                "with 24 animals"
            } else {
                "without animals"
            };
            println!(
                "12 characters {name}, {what}: mean {mean:.3} ms, 99% {most:.3} ms, longest {worst:.3} ms"
            );
        }
    }
}
#[test]
fn a_dead_ogre_stays_down() {
    let m = Beast::Ogre.model();
    for push in [Vec3::ZERO, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let mut s = pair(Some(Beast::Ogre), 3., &[]);
        for _ in 0..5 {
            step(&mut s, Pad::default());
        }
        s.stage().0[1].hp = 0.;
        s.shove(1, push * m.mass * 1.5);
        for _ in 0..200 {
            step(&mut s, Pad::default());
        }
        let snap = s.snapshot();
        let limbs = snap.play.as_ref().unwrap().fighters[1].limbs(&snap.actors[1]);
        let high = ["Hips", "Chest", "Head"].map(|n| limbs[m.joint(n)].at.y / m.shoulder);
        assert!(high.iter().all(|h| *h < 0.35), "{push}: {high:?}");
    }
}

/// Their files write down when they hit and fly. Without that the game would take the moment when the
/// head is furthest ahead, and a new movement would change the rules.
#[test]
fn stag_sheep_and_chicken_hit_and_leap_at_the_times_of_the_rules() {
    for (kind, hit, air) in [
        (Beast::Stag, 16, [12, 19]),
        (Beast::Sheep, 16, [12, 19]),
        (Beast::Chicken, 9, [8, 18]),
    ] {
        let file: &[u8] = kind.file();
        let written = |key: &[u8]| file.windows(key.len()).any(|w| w == key);
        assert!(written(b"\"hits\"") && written(b"\"air\""), "{kind:?}");
        let model = kind.model();
        let near = |a: f32, frame: i32| (a - frame as f32 / 30.).abs() < 1e-4;
        let hits = model.hits(Clip::Striking);
        assert!(hits.len() == 1 && near(hits[0], hit), "{kind:?} {hits:?}");
        let [up, down] = model.air(Clip::Leaping);
        assert!(
            near(up, air[0]) && near(down, air[1]),
            "{kind:?} {up} {down}"
        );
    }
}
