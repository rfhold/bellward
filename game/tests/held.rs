//! What is held shows where it reaches and never stands still.
//! `--nocapture` prints how even the pictures between two ticks are.
use bellward_effects::{
    Frame, Vertex,
    sim::{Action::Cast, Kind::*, LIVE, Pad, Server, Snapshot, Spell, Spell::*},
};
use glam::{Vec2, Vec3};

fn paint(s: &Snapshot) -> Frame {
    let mut f = Frame::default();
    f.cam.update(LIVE, s);
    f.paint(s);
    f
}
fn hold(spell: Spell, power: u8) -> Pad {
    Pad {
        aim: Vec2::new(3., 0.5),
        ground: Vec2::new(3., 0.5),
        power,
        action: Some(Cast(spell)),
        ..Default::default()
    }
}
fn of(f: &Frame, kind: f32) -> impl Iterator<Item = &Vertex> {
    f.fx.iter().filter(move |v| v.ink[2] == kind)
}

#[test]
fn a_held_field_ends_where_its_waves_reach() {
    for spell in [Nova, Burst, Flash, Mend, Revive] {
        for power in 1..=3 {
            let mut s = Server::sandbox(35);
            let (mut reach, mut drawn, mut far) = (0f32, 0f32, 0f32);
            for t in 0..260 {
                s.play_step([hold(spell, power), Pad::default()]);
                if t < 125 {
                    continue;
                }
                let v = s.snapshot();
                let me = v.actors[0].at;
                let waves = v.effects.iter();
                let waves = waves.filter(|e| e.kind == Wave(spell) && e.owner == 0);
                reach = waves.map(|e| e.radius()).fold(reach, f32::max);
                if t > 200 && t % 7 == 0 {
                    let f = paint(v);
                    let kind = if spell == Flash { 166. } else { 172. };
                    drawn = of(&f, kind).next().expect("no field").color[0];
                    let strokes = if spell == Nova { 173. } else { kind };
                    for p in of(&f, strokes) {
                        let at = Vec2::new(p.position[0], p.position[2]);
                        if strokes == 173. {
                            far = far.max(at.distance(me));
                        }
                    }
                }
            }
            println!("{spell:?} {power}: reach {reach:.2}, border {drawn:.2}, strokes {far:.2}");
            assert!((drawn - reach).abs() < 0.25, "{spell:?} {power}");
            assert!(far < reach + 0.25, "{spell:?} {power}");
        }
    }
}

#[test]
fn a_held_shield_moves_all_the_time() {
    for (spell, kind) in [(Shield, 9.), (Wall, 32.), (Dome, 33.)] {
        let mut s = Server::sandbox(35);
        let mut old: Option<Vec<Vec3>> = None;
        for t in 0..240 {
            s.play_step([hold(spell, 1), Pad::default()]);
            if t < 80 || t % 10 != 0 {
                continue;
            }
            let f = paint(s.snapshot());
            let now: Vec<_> = of(&f, kind).map(|v| Vec3::from(v.position)).collect();
            assert!(!now.is_empty());
            if let Some(old) = old {
                let moved = now.iter().zip(&old).map(|(a, b)| a.distance(*b));
                let most = moved.fold(0., f32::max);
                assert!((0.005..0.08).contains(&most), "{spell:?} at {t}: {most}");
            }
            old = Some(now);
        }
    }
}

/// How far pictures between two ticks lie from the even way between them, in shares of a tick.
#[test]
fn spell_parts_follow_the_time_between_ticks() {
    type Look = fn(&Frame) -> f32;
    let cases: [(&str, [Option<Spell>; 2], [u32; 2], Look); 4] = [
        // Age of the contact on a guard, in its own vertices.
        ("ward contact", [Some(Shield), Some(Beam)], [100, 60], |f| {
            of(f, 9.).next().map_or(-1., |v| v.ink[3])
        }),
        ("heal release", [Some(Link), None], [60, 0], |f| {
            of(f, 171.).chain(of(f, 12.)).map(|v| v.color[3]).sum()
        }),
        ("touch of a heal", [Some(Link), None], [60, 0], |f| {
            f.character_light[1][3]
        }),
        ("chain phase", [Some(Chain), None], [100, 0], |f| {
            of(f, 6.).map(|v| v.color[3]).fold(0., f32::max)
        }),
    ];
    for (name, spells, until, look) in cases {
        let mut shots = vec![];
        let mut s = Server::sandbox(35);
        for t in 0..67 {
            let v = s.snapshot();
            let (me, foe) = (v.actors[0].at, v.actors[1].at);
            if t == 0 {
                let near = me + (foe - me).normalize() * 3.;
                s.stage().0[1].at = near;
                continue;
            }
            let aims = [foe, me];
            let pads: [Pad; 2] = std::array::from_fn(|i| Pad {
                aim: aims[i],
                ground: aims[i],
                action: spells[i].filter(|_| t < until[i]).map(Cast),
                power: 1,
                ..Default::default()
            });
            s.play_step(pads);
            if t >= 60 || until[0] == 100 && t > 40 {
                shots.push(s.snapshot().clone());
            }
        }
        for rate in [50., 75., 144., 165.] {
            let (mut worst, mut n) = (0f32, 0);
            for k in 0..400 {
                let time = k as f32 * 60. / rate;
                let (i, t) = (time as usize, time.fract());
                if i + 1 >= shots.len() {
                    break;
                }
                let (a, b) = (look(&paint(&shots[i])), look(&paint(&shots[i + 1])));
                // Contacts that start over, and parts that are cut or join at a tick, have no way
                // between them.
                if a <= 0.001
                    || b <= 0.001
                    || (a - b).abs() < 0.0001
                    || name == "ward contact" && b < a
                    || name == "chain phase" && b > a
                {
                    continue;
                }
                let Some(mid) = shots[i + 1].since(&shots[i], t) else {
                    continue;
                };
                let m = look(&paint(&mid));
                n += 1;
                worst = worst.max((m - (a + (b - a) * t)).abs() / (b - a).abs());
            }
            println!("{name} at {rate} Hz: {:.0}% of {n}", worst * 100.);
            assert!(n > 3, "{name} was never on screen");
        }
    }
}

/// A held guard keeps its weak spot fresh while a stream hits it, and also while the loose end of
/// that stream still arrives after the hand has let go.
#[test]
fn a_held_guard_wears_under_a_stream_and_its_tail() {
    let mut s = Server::sandbox(35);
    let (mut held, mut tail) = (0, 0);
    for t in 0..200 {
        let v = s.snapshot();
        let (me, foe) = (v.actors[0].at, v.actors[1].at);
        let guard = Pad {
            aim: foe,
            ground: foe,
            ..hold(Shield, 1)
        };
        let beam = Pad {
            aim: me,
            ground: me,
            action: (60..110).contains(&t).then_some(Cast(Beam)),
            ..hold(Beam, 1)
        };
        s.play_step([guard, beam]);
        let v = s.snapshot();
        let lands = |held: bool| {
            v.effects.iter().any(|e| {
                e.owner == 1 && e.arrived() && e.kind == if held { Ray(Beam) } else { Tail(Beam) }
            })
        };
        // How far the freshest mark has healed.
        let f = paint(v);
        let healed = of(&f, 174.).map(|v| v.color[1]).fold(1., f32::min);
        if t > 80 && lands(true) {
            held += 1;
            assert!(healed < 0.1, "under the stream at {t}: {healed}");
        }
        if t >= 110 && lands(false) {
            tail += 1;
            assert!(healed < 0.1, "under the tail at {t}: {healed}");
        }
        if t == 199 {
            assert_eq!(healed, 1., "the weak spot stays");
        }
    }
    println!("ticks under the stream {held}, under its tail {tail}");
    assert!(held > 20 && tail > 0);
}

/// Runes run out while a stream hits the caster: the field shows the hits and goes in its own time.
#[test]
fn a_held_field_runs_out_under_a_stream() {
    for spell in [Nova, Burst, Flash, Mend] {
        let mut s = Server::grounds(35);
        s.stage().1.fighters[1].endless = true;
        let me = s.snapshot().actors[0].at;
        s.stage().0[1].at = me + Vec2::new(-0.3, 3.);
        let runes = &mut s.stage().1.fighters[0].gear.pack[0].runes;
        *runes = runes.map(|_| 3);
        let (kind, slot) = if spell == Flash { (166., 1) } else { (172., 1) };
        let (mut last, mut shown, mut hits) = (0f32, vec![], 0);
        for t in 0..420 {
            let stream = Pad {
                aim: me,
                ground: me,
                action: (60..400).contains(&t).then_some(Cast(Beam)),
                ..hold(Beam, 1)
            };
            let before = s.snapshot().actors[0].hp;
            s.play_step([hold(spell, 1), stream]);
            let f = paint(s.snapshot());
            last = of(&f, kind).map(|v| v.color[slot]).fold(0., f32::max);
            hits += usize::from(s.snapshot().actors[0].hp < before);
            shown.push(last);
        }
        let full = shown.iter().copied().fold(0., f32::max);
        let end = shown.iter().rposition(|a| *a > 0.01).unwrap();
        let from = shown.iter().rposition(|a| *a > 0.95 * full).unwrap();
        println!("{spell:?}: full {full:.2}, goes from tick {from} to {end}, hit in {hits} ticks");
        assert!(hits > 20, "the stream never landed");
        assert!(full > 0.4 && last == 0., "{spell:?} never ends");
        assert!((8..45).contains(&(end - from)), "{spell:?} switches off");
    }
}
