//! Fire must paint valid, repeatable geometry from the same snapshots.
//! Run with `--nocapture` for vertices per frame.
mod fixed;
use bellward_effects::{
    Range, Vertex,
    sim::{Action::Cast, Kind::*, LIVE, Pad, Spell, Spell::*, size},
};
use glam::Vec2;

fn drill(
    spell: Spell,
    hold: u32,
    ticks: u32,
    target: usize,
    power: u8,
) -> Vec<(usize, usize, u64)> {
    let mut g = Range::default();
    g.server = fixed::sandbox(35);
    let mut out = vec![];
    for t in 0..ticks {
        let aim = g.server.snapshot().actors[target].at;
        let pad = Pad {
            aim,
            ground: aim,
            power,
            action: (t < hold).then_some(Cast(spell)),
            ..Default::default()
        };
        g.server.play_step([pad, Pad::default()]);
        let view = g.server.snapshot();
        g.frame.cam.update(LIVE, view);
        let mut hash = 0u64;
        for pass in 0..2 {
            g.frame.paint(g.server.snapshot());
            let mut next = 0u64;
            for v in g.frame.fx.iter().chain(&g.frame.solid) {
                for x in v.position.iter().chain(&v.color).chain(&v.ink) {
                    assert!(x.is_finite(), "{spell:?} tick {t}");
                    next = next.wrapping_mul(1099511628211) ^ u64::from(x.to_bits());
                }
            }
            assert!(
                pass == 0 || next == hash,
                "{spell:?} tick {t} repaints differently"
            );
            hash = next;
        }
        assert_eq!(g.frame.fx.len() % 3, 0);
        assert_eq!(g.frame.solid.len() % 3, 0);
        out.push((g.frame.fx.len(), g.frame.solid.len(), hash));
    }
    out
}

#[test]
fn fire_paints_valid_repeatable_geometry() {
    for power in 1..=3 {
        for (name, spell, hold, ticks, target) in [
            ("stream", Fire, 70, 70, 1),
            ("bolt", Spark, 2, 45, 1),
            ("inferno", Inferno, 52, 95, 1),
            ("pine", Fire, 110, 110, 6),
        ] {
            let v = drill(spell, hold, ticks, target, power);
            let total = |f: &(usize, usize, u64)| f.0 + f.1;
            let mean = v.iter().map(total).sum::<usize>() / v.len();
            let peak = v.iter().map(total).max().unwrap();
            println!("power {power} {name:8} mean {mean:6} peak {peak:6}");
        }
    }
}

/// How far the tips of long tongues lie from `at` on the ground.
fn tips(fx: &[Vertex], at: Vec2) -> f32 {
    fx.iter()
        .filter(|v| v.ink[2] == 108. && v.ink[0] == 1. && v.color[0] > 0.8)
        .map(|v| Vec2::new(v.position[0], v.position[2]).distance(at))
        .fold(0., f32::max)
}

/// The ground mark and the fire itself must show the area that the simulation burns.
#[test]
fn drawn_blast_reaches_the_simulated_radius_at_each_power() {
    for spell in [Spark, Inferno] {
        for power in 1..=3 {
            let mut g = Range::default();
            g.server = fixed::sandbox(35);
            let mut fire = 0f32;
            let mut seen = 0;
            for t in 0..95 {
                let aim = g.server.snapshot().actors[1].at;
                let pad = Pad {
                    aim,
                    ground: aim,
                    power,
                    action: (t < if spell == Spark { 2 } else { 52 }).then_some(Cast(spell)),
                    ..Default::default()
                };
                g.server.play_step([pad, Pad::default()]);
                let view = g.server.snapshot();
                let Some(v) = view.effects.iter().find(|v| v.kind == Hit(spell)) else {
                    continue;
                };
                let (at, radius) = (v.a, v.radius());
                assert_eq!(v.stack, power);
                g.frame.cam.update(LIVE, view);
                g.frame.paint(g.server.snapshot());
                let mut mark = 0f32;
                for v in &g.frame.fx {
                    let out = (v.position[0] - at.x).abs();
                    if v.ink[2] == 104. && (v.color[1] - radius).abs() < 1e-4 {
                        mark = mark.max(out);
                    }
                }
                if v.age > 0.12 {
                    // By now the tail of the shot has gone out, so only the blast has tongues.
                    fire = fire.max(tips(&g.frame.fx, at) / radius);
                }
                if mark > 0. {
                    seen += 1;
                    assert!(
                        (mark - radius).abs() < 1e-3,
                        "{spell:?} {power}: {mark} {radius}"
                    );
                }
            }
            println!("{spell:?} power {power}: fire reaches {fire:.3} of the radius");
            assert!(seen > 5, "{spell:?} {power}");
            assert!((0.8..1.1).contains(&fire), "{spell:?} {power}: {fire}");
        }
    }
    assert_eq!([1, 2, 3].map(size), [1., 1.35, 1.7]);
}
