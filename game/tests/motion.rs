//! Every action as it is really played: limbs keep their length, feet stay where they are put
//! and nothing jumps.
mod fixed;
use bellward_effects::sim::{Action::*, Spell::*, *};
use glam::{Vec2, Vec3, Vec3Swizzles, vec2};

const PARENT: [usize; 17] = [0, 0, 1, 2, 3, 0, 5, 6, 2, 8, 9, 0, 11, 12, 2, 14, 15];

fn actions() -> Vec<(Action, &'static str)> {
    let mut all = vec![
        (Sword, "A03"),
        (Knife, "B03"),
        (Bow, "C01+D03"),
        (Staff, "E03"),
        (Wand, "F02"),
        (Axe, "I01"),
        (Pick, "I02"),
        (Punch, ""),
        (Block, "H04"),
    ];
    for spell in [
        Fire, Beam, Orb, Nova, Spark, Chain, Lance, Push, Gust, Burst, Flash, Vortex, Strike,
        Revive, Mend, Wall, Dome, Link, Ice, Shield, Inferno,
    ] {
        all.push((Cast(spell), ""));
    }
    all
}
fn server(gear: &str) -> Server {
    let mut s = fixed::sandbox(35);
    let actors = s.stage().0;
    // Nothing to walk into.
    actors.retain(|a| a.kind == Body::Person);
    actors[0].at = vec2(0., 9.);
    for id in gear.split('+').filter(|id| !id.is_empty()) {
        s.equip(0, id);
    }
    s
}
fn body(s: &Server) -> (Actor, Fighter, [Vec3; 17]) {
    let snap = s.snapshot();
    let f = snap.play.as_ref().unwrap().fighters[0].clone();
    let a = snap.actors[0];
    let joints = f.joints(&a, snap.tick);
    (a, f, joints)
}
fn play(s: &mut Server, action: Option<Action>, walk: Vec2, sprint: bool) {
    let aim = s.snapshot().actors[0].at + Vec2::Y * 4.;
    let pad = Pad {
        aim,
        ground: aim,
        movement: walk,
        sprint,
        action,
        power: 1,
        ..Default::default()
    };
    s.play_step([pad, Pad::default()]);
}
fn check_limbs(j: &[Vec3; 17], what: &str) {
    for (joint, len) in [
        (6, 0.432),
        (7, 0.376),
        (12, 0.432),
        (13, 0.376),
        (9, 0.286),
        (10, 0.245),
        (15, 0.286),
        (16, 0.245),
    ] {
        let d = j[joint].distance(j[PARENT[joint]]);
        assert!((d - len).abs() < 0.002, "{what}: joint {joint} is {d}");
    }
}

#[test]
fn limbs_keep_their_length_in_every_action() {
    for (action, gear) in actions() {
        for walk in [Vec2::ZERO, Vec2::Y, Vec2::X, Vec2::NEG_Y] {
            let mut s = server(gear);
            for t in 0..90 {
                play(&mut s, (8..50).contains(&t).then_some(action), walk, false);
                check_limbs(&body(&s).2, &format!("{action:?} {walk} {t}"));
            }
        }
    }
}

/// The largest step of hips, head, a wrist and a foot between two ticks, without the walking.
fn step(a: &(Actor, Fighter, [Vec3; 17]), b: &(Actor, Fighter, [Vec3; 17])) -> [f32; 4] {
    let way = b.0.at - a.0.at;
    let d = |i: usize| (b.2[i] - a.2[i] - Vec3::new(way.x, 0., way.y)).length();
    [d(0), d(4), d(10).max(d(16)), d(7).max(d(13))]
}
#[test]
fn nothing_jumps_when_actions_begin_or_are_cut_short() {
    let mut worst = [
        (0., String::new()),
        (0., String::new()),
        (0., String::new()),
        (0., String::new()),
    ];
    let mut stab = 0f32;
    for (action, gear) in actions() {
        for cut in [1, 3, 5, 8, 13, 45] {
            for walk in [Vec2::ZERO, Vec2::Y] {
                let mut s = server(gear);
                let mut last = body(&s);
                for t in 0..90 {
                    let now = match t {
                        t if (8..8 + cut).contains(&t) => Some(action),
                        t if (8 + cut..12 + cut).contains(&t) => Some(Cast(Spark)),
                        _ => None,
                    };
                    play(&mut s, now, if t > 30 { Vec2::ZERO } else { walk }, false);
                    let next = body(&s);
                    // The character first turns to the aim.
                    let mut steps = if t < 8 { [0.; 4] } else { step(&last, &next) };
                    // Three ticks from the key to the hit: the stab itself is one quick tick.
                    let hand = next.1.gesture;
                    if hand.action == Some(Knife) && hand.age + hand.release == 3 {
                        stab = steps[2].max(stab);
                        steps[2] = 0.;
                    }
                    for (w, d) in worst.iter_mut().zip(steps) {
                        if d > w.0 {
                            *w = (d, format!("{action:?} cut {cut} walk {walk} tick {t}"));
                        }
                    }
                    last = next;
                }
            }
        }
    }
    println!("{worst:#?}");
    for (w, most) in worst.iter().zip([0.098, 0.17, 0.56, 0.23]) {
        assert!(w.0 < most, "{w:?} over {most}");
    }
    println!("stab {stab}");
    assert!(stab < 0.66, "stab {stab}");
}

/// How far feet slide while they carry weight, for each metre walked.
#[test]
fn planted_feet_do_not_slide_in_walk_and_sprint() {
    for (walk, sprint) in [
        (Vec2::Y, false),
        (Vec2::Y, true),
        (Vec2::X, false),
        (Vec2::NEG_Y, false),
    ] {
        let mut s = server("");
        for _ in 0..40 {
            play(&mut s, None, walk, sprint);
        }
        let (mut slid, mut gone, mut last) = (0., 0., body(&s));
        for _ in 0..60 {
            play(&mut s, None, walk, sprint);
            let next = body(&s);
            gone += next.0.at.distance(last.0.at);
            // The lower foot carries the body, unless both are in the air.
            let foot = if next.2[7].y < next.2[13].y { 7 } else { 13 };
            if next.2[foot].y < 0.125 && last.2[foot].y < 0.125 {
                slid += next.2[foot].xz().distance(last.2[foot].xz());
            }
            last = next;
        }
        println!("{walk} sprint {sprint}: {slid} of {gone}");
        assert!(
            gone > 1.5 && slid / gone < 0.06,
            "{walk} {sprint}: {slid} of {gone}"
        );
    }
}
#[test]
fn feet_are_planted_when_a_strike_lands() {
    for (action, gear, contact) in [
        (Sword, "A03", 6),
        (Knife, "B03", 3),
        (Punch, "", 4),
        (Staff, "E03", 10),
        (Wand, "F02", 6),
        (Axe, "I01", 17),
        (Pick, "I02", 17),
    ] {
        let mut s = server(gear);
        // Let the character turn to the aim first.
        for _ in 0..24 {
            play(&mut s, None, Vec2::ZERO, false);
        }
        let mut last = body(&s);
        for t in 0..40 {
            play(&mut s, (t >= 8).then_some(action), Vec2::ZERO, false);
            let next = body(&s);
            if next.1.gesture.age == contact && next.1.gesture.release == 0 {
                let moved = [7, 13].map(|i| next.2[i].xz().distance(last.2[i].xz()));
                println!("{action:?} {moved:?}");
                assert!(moved.iter().all(|d| *d < 0.045), "{action:?}: {moved:?}");
            }
            last = next;
        }
    }
}

/// Damage and spell starts over time. Prints a table to compare with another version.
#[test]
fn hits_and_spell_starts() {
    for (action, gear) in actions() {
        let mut s = server(gear);
        let at = s.snapshot().actors[0].at;
        s.stage().0[1].at = at + Vec2::Y * 1.1;
        let mut hits = vec![];
        let mut origin = None;
        let mut hp = s.snapshot().actors[1].hp;
        for t in 0..120 {
            play(
                &mut s,
                (8..70).contains(&t).then_some(action),
                Vec2::ZERO,
                false,
            );
            let now = s.snapshot().actors[1].hp;
            if now != hp {
                hits.push((t, ((hp - now) * 100.).round() / 100.));
                hp = now;
            }
            if origin.is_none() && !s.snapshot().effects.is_empty() {
                let (a, f, j) = body(&s);
                let p = j[[16, 10][f.gesture.lead()]] - Vec3::new(a.at.x, 0., a.at.y);
                origin = Some((t, p));
            }
        }
        println!("HIT {action:?} {hits:?}");
        println!("ORIGIN {action:?} {origin:.3?}");
    }
}
