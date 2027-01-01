//! Healing must paint repeatable geometry that matches the simulated reach and never jumps.
//! Run with `--nocapture` for pieces per frame.
mod fixed;
use bellward_effects::{
    Frame, Vertex,
    plume::{Plume, Show},
    sim::{Action::Cast, Kind::*, LIVE, Pad, Server, Spell, Spell::*, play::CueKind, size},
};
use glam::Vec2;

/// Silk over the ground.
const FOLDS: f32 = 194.;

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
fn show(f: &Frame, show: Show) -> impl Iterator<Item = &Plume> {
    f.plumes.iter().filter(move |p| p.show == show as u8 as f32)
}
/// Cloth and light.
fn healing(f: &Frame) -> impl Iterator<Item = &Plume> {
    let silk = show(f, Show::Cloth);
    silk.chain(show(f, Show::Shine))
}
/// Silk over the ground, as its four corners.
fn ground(f: &Frame) -> impl Iterator<Item = &[Vertex]> {
    let cards = f.fx.chunk_by(|a, b| a.ink[2] == b.ink[2]);
    let cards = cards.filter(|c| c[0].ink[2] == FOLDS);
    cards.flat_map(|c| c.chunks_exact(6))
}
/// How much of the picture healing fills.
fn area(f: &Frame) -> f32 {
    let cards = ground(f).map(|q| 0.25 * (q[0].position[0] - q[2].position[0]).powi(2));
    let pieces = healing(f).map(|p| p.x.length() * p.y.length());
    pieces.chain(cards).sum()
}
/// Strength of all healing drawn within `r` of a point on the ground.
fn weight(f: &Frame, p: Vec2, r: f32) -> f32 {
    healing(f)
        .filter(|v| Vec2::new(v.at.x, v.at.z).distance(p) < r)
        .map(|v| {
            if v.show == Show::Shine as u8 as f32 {
                v.heat
            } else {
                v.cover
            }
        })
        .sum()
}

#[test]
fn healing_is_repeatable_and_richer_with_power() {
    for spell in [Link, Mend, Revive] {
        let mut last = 0.;
        for power in 1..=3 {
            let mut s = scene(spell);
            let (mut peak, mut whole) = (0f32, 0);
            for t in 0..130 {
                let p = pad(&s, 2, spell, power);
                let on = spell == Link || t == 0;
                step(&mut s, if on { p } else { Pad::default() });
                let (f, again) = (paint(&s), paint(&s));
                assert_eq!(
                    bytemuck::cast_slice::<_, u8>(&f.fx),
                    bytemuck::cast_slice::<_, u8>(&again.fx)
                );
                assert_eq!(
                    bytemuck::cast_slice::<_, u8>(&f.plumes),
                    bytemuck::cast_slice::<_, u8>(&again.plumes)
                );
                assert!(f.plumes.iter().all(|p| {
                    let sides = p.at.is_finite() && p.x.is_finite() && p.y.is_finite();
                    sides && p.cover.is_finite() && p.heat.is_finite() && p.age.is_finite()
                }));
                assert!(f.fx.iter().chain(&f.solid).all(|v| {
                    let all = v.position.iter().chain(&v.color).chain(&v.ink);
                    all.copied().all(f32::is_finite)
                }));
                peak = peak.max(area(&f));
                whole = whole.max(f.plumes.len());
            }
            println!("{spell:?} power {power}: healing {peak:.2}, all gas and light {whole}");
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
                let sides = ground(&f).map(|q| {
                    let x = q.iter().map(|e| e.position[0] - v.a.x);
                    (x.clone().fold(0., f32::min), x.fold(0., f32::max))
                });
                let reach = sides.filter(|(low, high)| (low + high).abs() < 0.001);
                let reach = reach.fold(0f32, |r, (_, high)| r.max(high));
                // All else lies inside the reach, except on somebody who stands at its edge.
                let people = &s.snapshot().actors;
                for m in healing(&f) {
                    let at = Vec2::new(m.at.x, m.at.z);
                    if people.iter().any(|a| a.at.distance(at) < 1.1) {
                        continue;
                    }
                    let far = at.distance(v.a);
                    assert!(far < 4.1 * size(power), "{spell:?} {power}: silk at {far}");
                }
                if reach > 0. {
                    assert!((reach - v.radius()).abs() < 0.001, "{spell:?} {power}");
                    widest = widest.max(reach);
                }
            }
            assert!((widest - 4.1 * size(power)).abs() < 0.01, "{widest}");
        }
    }
}

/// The silk grows wider with power, by the hit size once and not twice.
#[test]
fn a_held_heal_widens_once() {
    let open = |power: u8| {
        let mut s = fixed::sandbox(35);
        // Far enough that a strong one needs no care for the space between the two.
        let (me, you) = (at(&s, 0), at(&s, 2));
        s.stage().0[2].at = me + (you - me).normalize() * 3.2;
        let mut widest = 0f32;
        for _ in 0..70 {
            let p = pad(&s, 2, Link, power);
            step(&mut s, p);
            let mut rays = s.snapshot().effects.iter();
            if !rays.any(|v| v.kind == Ray(Link) && v.direct == Some(2)) {
                continue;
            }
            let f = paint(&s);
            // Pieces side by side in one row left the hand at the same time.
            let cloth: Vec<_> = show(&f, Show::Cloth).collect();
            let rows = cloth.chunk_by(|a, b| a.heat == b.heat && a.age < b.age);
            let wide = rows.map(|r| r.iter().map(|p| 2. * p.y.length()).sum());
            widest = wide.fold(widest, f32::max);
        }
        widest
    };
    let one = open(1);
    for power in 2..=3 {
        let grown = open(power) / one;
        println!("power {power}: the cloth is {grown:.2} times as wide");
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

/// Healing keeps nothing between two pictures, so somebody who comes in the middle of a cast sees what those
/// see who watched from its start.
#[test]
fn a_newcomer_sees_a_cast_as_it_is() {
    for spell in [Link, Mend, Revive] {
        for power in 1..=3 {
            let mut s = scene(spell);
            let (mut there, mut seen) = (Frame::default(), 0);
            for t in 0..130 {
                let p = pad(&s, 2, spell, power);
                let on = spell == Link && t < 90 || t == 0;
                step(&mut s, if on { p } else { Pad::default() });
                there.cam.update(LIVE, s.snapshot());
                there.paint(s.snapshot());
                let new = paint(&s);
                let pieces = |f: &Frame| -> Vec<Plume> { healing(f).copied().collect() };
                let (a, b) = (pieces(&there), pieces(&new));
                assert_eq!(
                    bytemuck::cast_slice::<_, u8>(&a),
                    bytemuck::cast_slice::<_, u8>(&b),
                    "{spell:?} {power} at {t}"
                );
                let (a, b) = (ground(&there).flatten(), ground(&new).flatten());
                assert!(
                    a.map(bytemuck::bytes_of).eq(b.map(bytemuck::bytes_of)),
                    "{spell:?} {power} at {t}"
                );
                assert_eq!(there.soothed, new.soothed, "{spell:?} {power} at {t}");
                seen += usize::from(healing(&new).next().is_some());
            }
            println!("{spell:?} power {power}: {seen} pictures alike");
            assert!(seen > 40, "{spell:?} {power}: {seen}");
        }
    }
}

/// Where strong cloth of two casts lies over each other it gives way. One cast alone never does, nor does
/// the cloth of a single rune.
#[test]
fn only_strong_cloth_of_several_casts_shares_its_light() {
    let plain = Show::Cloth as u8 as f32;
    for (power, casts) in [(1, 2), (3, 1), (3, 2)] {
        let mut s = fixed::sandbox(35);
        let mut most = 0f32;
        for t in 0..60 {
            let on = |id: usize| {
                let p = pad(&s, id, Mend, power);
                if t == 0 { p } else { Pad::default() }
            };
            let other = if casts > 1 { on(1) } else { Pad::default() };
            s.play_step([on(0), other]);
            let f = paint(&s);
            let cloth = f.plumes.iter().filter(|p| p.show.floor() == plain);
            most = cloth.map(|p| p.show - plain).fold(most, f32::max);
        }
        println!("{casts} Mend at power {power}: gives way by {most:.2}");
        assert_eq!(most > 0.1, power > 1 && casts > 1);
        assert!(power > 1 && casts > 1 || most == 0.);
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
            // The light that rises round the risen character, not round the caster.
            let f = paint(&s);
            let near = |p: &&Plume| Vec2::new(p.at.x, p.at.z).distance(home) < 1.;
            for p in show(&f, Show::Shine).filter(near) {
                reach = reach.max(p.x.length() * p.y.length());
            }
        }
        println!("rise at power {power}: {reach:.2} large");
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
