//! Healing must paint repeatable geometry that matches the simulated reach and never jumps.
//! Run with `--nocapture` for vertices per frame.
mod fixed;
use bellward_effects::{
    Frame, Vertex,
    sim::{Action::Cast, Kind::*, LIVE, Pad, Server, Spell, Spell::*, play::CueKind, size},
};
use glam::{Vec2, Vec3};

const KINDS: [f32; 7] = [121., 129., 132., 134., 137., 170., 171.];

fn paint(s: &Server) -> Frame {
    let mut f = Frame::default();
    f.cam.update(LIVE, s.snapshot());
    f.paint(s.snapshot());
    f
}
fn at(s: &Server, id: usize) -> Vec2 {
    s.snapshot().actors[id].at
}
fn pad(s: &Server, id: usize, spell: Spell, power: u8) -> Pad {
    Pad {
        aim: at(s, id),
        ground: at(s, id),
        power,
        action: Some(Cast(spell)),
        ..Default::default()
    }
}
fn step(s: &mut Server, p: Pad) {
    s.play_step([p, Pad::default()]);
}
/// A scene with a fallen character when the spell needs one.
fn scene(spell: Spell) -> Server {
    let mut s = fixed::sandbox(35);
    if spell == Revive {
        for t in 0..375 {
            let p = if t < 165 {
                pad(&s, 2, Beam, 1)
            } else {
                Pad::default()
            };
            step(&mut s, p);
        }
        assert!(s.snapshot().actors[2].hp <= 0.);
    }
    s
}
fn healing(f: &Frame) -> impl Iterator<Item = &Vertex> {
    f.fx.iter().filter(|v| KINDS.contains(&v.ink[2]))
}
/// Opacity of all healing drawn within `r` of a point on the ground.
fn weight(f: &Frame, p: Vec2, r: f32) -> f32 {
    healing(f)
        .filter(|v| Vec2::new(v.position[0], v.position[2]).distance(p) < r)
        .map(|v| v.color[3])
        .sum()
}

#[test]
fn healing_is_repeatable_and_richer_with_power() {
    for spell in [Link, Mend, Revive] {
        let mut last = 0;
        for power in 1..=3 {
            let mut s = scene(spell);
            let (mut peak, mut whole) = (0, 0);
            for t in 0..130 {
                let p = pad(&s, 2, spell, power);
                let on = spell == Link || t == 0;
                step(&mut s, if on { p } else { Pad::default() });
                let (f, again) = (paint(&s), paint(&s));
                assert_eq!(
                    bytemuck::cast_slice::<_, u8>(&f.fx),
                    bytemuck::cast_slice::<_, u8>(&again.fx)
                );
                assert!(f.fx.iter().chain(&f.solid).all(|v| {
                    let all = v.position.iter().chain(&v.color).chain(&v.ink);
                    all.copied().all(f32::is_finite)
                }));
                peak = peak.max(healing(&f).count());
                whole = whole.max(f.fx.len() + f.solid.len());
            }
            println!("{spell:?} power {power}: healing {peak}, whole frame {whole}");
            assert!(peak > last, "{spell:?} power {power} adds nothing");
            last = peak;
        }
    }
}

#[test]
fn the_marked_edge_is_the_simulated_radius() {
    for spell in [Mend, Revive] {
        for power in 1..=3 {
            let mut s = fixed::sandbox(35);
            let mut widest = 0f32;
            for t in 0..75 {
                let p = pad(&s, 2, spell, power);
                step(&mut s, if t == 0 { p } else { Pad::default() });
                let wave = s.snapshot().effects.iter().find(|v| v.kind == Wave(spell));
                let Some(&v) = wave else { continue };
                assert_eq!(v.stack, power);
                let f = paint(&s);
                let edge = f.fx.iter().filter(|v| v.ink[2] == 132. && v.color[2] == 0.);
                let reach = edge.fold(0f32, |r, e| r.max((e.position[0] - v.a.x).abs()));
                if reach > 0. {
                    assert!((reach - v.radius()).abs() < 0.001, "{spell:?} {power}");
                    widest = widest.max(reach);
                }
            }
            assert!((widest - 4.1 * size(power)).abs() < 0.01, "{widest}");
        }
    }
}

/// The strands swing further out with power, by the hit size once and not twice.
#[test]
fn a_held_heal_widens_once() {
    let open = |power: u8| {
        let mut s = fixed::sandbox(35);
        let mut widest = 0f32;
        for _ in 0..70 {
            let p = pad(&s, 2, Link, power);
            step(&mut s, p);
            let ray = s.snapshot().effects.iter().find(|v| v.kind == Ray(Link));
            let Some(&v) = ray.filter(|v| v.direct == Some(2)) else {
                continue;
            };
            let dir = (v.b - v.a).normalize();
            let f = paint(&s);
            // Centre line of each strand: the middle of every pair of edge vertices.
            for q in f.fx.chunks_exact(6).filter(|q| q[0].ink[2] == 134.) {
                let mid = (Vec3::from(q[0].position) + Vec3::from(q[2].position)) / 2.;
                let side = (Vec2::new(mid.x, mid.z) - v.a).perp_dot(dir).abs();
                widest = widest.max(side);
            }
        }
        widest
    };
    let one = open(1);
    for power in 2..=3 {
        let grown = open(power) / one;
        println!("power {power}: strands open {grown:.2} times as far");
        assert!((grown / size(power) - 1.).abs() < 0.25, "{power}: {grown}");
    }
}

fn largest_step(track: &[f32]) -> f32 {
    let peak = track.iter().copied().fold(0., f32::max);
    assert!(peak > 0.);
    let steps = track.windows(2).map(|w| (w[1] - w[0]).abs());
    steps.fold(0., f32::max) / peak
}

#[test]
fn changing_the_healed_character_does_not_jump() {
    for power in 1..=3 {
        let mut s = fixed::sandbox(35);
        let mut tracks = [vec![], vec![]];
        let mut seen = [false; 2];
        for t in 0..150 {
            let id = if t < 70 { 2 } else { 1 };
            let p = pad(&s, id, Link, power);
            // One tick without the button lets go of the first character.
            step(&mut s, if t == 70 { Pad::default() } else { p });
            let f = paint(&s);
            for (i, id) in [2, 1].into_iter().enumerate() {
                tracks[i].push(weight(&f, at(&s, id), 0.9));
                seen[i] |= s.snapshot().effects.iter().any(|v| v.direct == Some(id));
            }
        }
        assert_eq!(seen, [true; 2]);
        for track in &tracks {
            let step = largest_step(track);
            println!("power {power}: largest step {step:.3}");
            assert!(step < 0.3, "power {power}: {step}");
        }
    }
}

#[test]
fn a_potion_glow_eases_in() {
    let mut s = fixed::sandbox(35);
    s.equip(0, "T01");
    while s.snapshot().actors[0].hp > 60. {
        let beam = pad(&s, 0, Beam, 1);
        s.play_step([Pad::default(), beam]);
    }
    for _ in 0..60 {
        step(&mut s, Pad::default());
    }
    let mut track = vec![];
    for t in 0..50 {
        let quaff = t == 2;
        step(
            &mut s,
            Pad {
                quaff,
                ..Default::default()
            },
        );
        track.push(weight(&paint(&s), at(&s, 0), 1.5));
    }
    assert_eq!(track[..2], [0.; 2]);
    let step = largest_step(&track);
    println!("potion: largest step {step:.3}");
    assert!(step < 0.2, "{step}");
}

#[test]
fn a_rise_is_drawn_at_the_power_of_its_revive() {
    let mut last = 0.;
    for power in 1..=3 {
        let mut s = scene(Revive);
        let mut reach = 0f32;
        for t in 0..130 {
            let p = pad(&s, 2, Revive, power);
            step(&mut s, if t == 0 { p } else { Pad::default() });
            let cues = &s.snapshot().play.as_ref().unwrap().cues;
            let Some(c) = cues.iter().find(|c| matches!(c.kind, CueKind::Rise(_))) else {
                continue;
            };
            let (n, home) = (c.kind, c.at);
            assert!(matches!(n, CueKind::Rise(n) if n == power));
            // Sheets centred on the risen character, not on the caster.
            let f = paint(&s);
            for q in f.fx.chunks_exact(6).filter(|q| q[0].ink[2] == 132.) {
                let x = q.iter().map(|v| v.position[0]);
                let (low, high) = (
                    x.clone().fold(f32::MAX, f32::min),
                    x.fold(f32::MIN, f32::max),
                );
                if ((low + high) / 2. - home.x).abs() < 0.3 {
                    reach = reach.max((high - low) / 2.);
                }
            }
        }
        println!("rise at power {power}: {reach:.2} wide");
        assert!(reach > last * 1.15, "power {power}: {reach}");
        last = reach;
    }
}

#[test]
fn grass_leans_as_the_front_passes() {
    let grass = |on: bool| {
        let mut s = fixed::sandbox(35);
        for t in 0..20 {
            let p = pad(&s, 2, Mend, 1);
            step(&mut s, if on && t == 0 { p } else { Pad::default() });
        }
        let blades = paint(&s).solid;
        let blades = blades.iter().filter(|v| v.ink[2] == 146.);
        blades.map(|v| v.position).collect::<Vec<_>>()
    };
    let (still, blown) = (grass(false), grass(true));
    assert_eq!(still.len(), blown.len());
    let moved = still.iter().zip(&blown).filter(|(a, b)| a != b).count();
    assert!(moved > 20, "{moved}");
}
