mod fixed;
use bellward_effects::{
    LIVE, Range,
    plume::{Plume, Show},
    sim::{
        BOOK, BURST_RADIUS, Command, DT, DURATION, HERO,
        Kind::*,
        Server,
        Spell::{self, *},
    },
};
use glam::{Vec2, vec2};

fn flat(v: glam::Vec3) -> Vec2 {
    vec2(v.x, v.z)
}
fn cast(spell: Spell, aim: Vec2) -> Command {
    Command {
        pressed: true,
        ..Command::idle(spell, aim)
    }
}
fn pose(scene: usize, ticks: u32) -> Server {
    let mut sim = fixed::new(scene);
    for _ in 0..ticks {
        sim.demo_step()
    }
    sim
}

#[test]
fn guard_pins_position_and_direction_until_release() {
    let mut sim = fixed::new(LIVE);
    let origin = sim.snapshot().actors[0].at;
    for i in 0..210 {
        let aim = origin + if i == 0 { Vec2::X } else { Vec2::Y };
        sim.step(
            Command {
                movement: Vec2::X,
                ..cast(Shield, aim)
            },
            None,
        );
        let s = sim.snapshot();
        let p = s.actors[0];
        assert_eq!((p.at, p.dir, p.speed), (origin, Vec2::X, 0.));
        let guard = s
            .effects
            .iter()
            .find(|w| matches!(w.kind, Ward(Shield)))
            .unwrap();
        assert_eq!((guard.a, guard.b), (origin, Vec2::X));
        assert!(guard.roof(origin + Vec2::X).is_some());
        assert!(guard.roof(origin - Vec2::X).is_none());
    }
    sim.step(
        Command {
            movement: Vec2::Y,
            ..Command::idle(Shield, origin + Vec2::Y)
        },
        None,
    );
    let s = sim.snapshot();
    assert!(s.actors[0].at.y > origin.y);
    assert!(s.actors[0].dir.abs_diff_eq(Vec2::Y, 1e-6));
    assert!(!s.effects.iter().any(|w| matches!(w.kind, Ward(Shield))));
}

#[test]
fn lightning_burst_hits_once_in_all_directions_and_respects_cover() {
    let mut sim = fixed::new(7);
    for i in 0..90 {
        sim.step(cast(Burst, Vec2::X), None);
        let s = sim.snapshot();
        assert_eq!(s.actors[0].hp, 100.);
        for p in &s.actors[1..4] {
            assert_eq!(p.hp, if i < 5 { 100. } else { 78. });
        }
        assert_eq!(s.actors[4].hp, 100.);
        assert!(!s.effects.iter().any(|w| matches!(w.kind, Ray(_))));
    }
    for ward in [Shield, Dome, Wall] {
        let mut sim = fixed::new(25);
        let a = sim.snapshot().actors[0].at;
        for _ in 0..30 {
            sim.step(
                cast(Burst, a),
                Some(cast(ward, a.lerp(sim.snapshot().actors[1].at, 0.55))),
            );
        }
        assert_eq!(sim.snapshot().actors[1].hp, 100., "{ward:?}");
        assert_eq!(sim.snapshot().actors[2].hp, 78.);
    }
}

#[test]
fn strikes_follow_the_roof_and_stop_there() {
    for angle in 0..16 {
        for radius in [0., 0.48, 0.95, 1.] {
            let mut sim = fixed::new(LIVE);
            let dome = sim.snapshot().effects[0];
            let at = dome.a + Vec2::from_angle(angle as f32 * 0.39) * dome.radius() * radius;
            sim.step(cast(Strike, at), None);
            let s = sim.snapshot();
            let hit = s
                .effects
                .iter()
                .find(|e| matches!(e.kind, Hit(Strike)))
                .unwrap();
            assert_eq!(s.reaction, "Strike grounded");
            assert!(hit.a.distance(at) < 0.00001);
            let expected = 0.033 + 2.55 * 1.045 * (1. - radius * radius).powf(0.405);
            assert!((hit.height - expected).abs() < 0.01);
            assert_eq!(s.actors[dome.owner].hp, 100.);
            assert_eq!(s.actors[dome.owner].shock, 0.);
        }
    }
    let mut sim = fixed::new(32);
    let mut hits = vec![];
    for _ in 0..DURATION {
        sim.demo_step();
        let s = sim.snapshot();
        hits.extend(
            s.effects
                .iter()
                .filter(|v| matches!(v.kind, Hit(Strike)) && v.age == 0. && v.height > 0.)
                .map(|v| v.a),
        );
        assert!(s.actors.iter().all(|p| p.hp == 100.));
    }
    assert_eq!(hits.len(), 3);
    assert!(hits[0].distance(hits[1]) > 2. && hits[1].distance(hits[2]) > 1.);
}

#[test]
fn free_cast_hits_the_visible_dome_under_the_cursor() {
    for yaw in [-1.9_f32, 0., 1.2] {
        let mut game = Range::default();
        game.select(LIVE);
        game.frame.cam.yaw = yaw;
        game.update(0., 1.6);
        let cam = game.frame.cam;
        let dome = game.server.snapshot().effects[0];
        let right = vec2(cam.right.x, cam.right.z);
        let toward = right.perp();
        for offset in [
            Vec2::ZERO,
            right * 1.55,
            toward * 2.,
            -toward * 0.48,
            -right * 2.2 + toward * 0.91,
        ] {
            let at = dome.a + offset;
            let height = dome.roof(at).unwrap();
            let uv = vec2(
                (at - cam.center).dot(right),
                ((at - cam.center).dot(toward) * cam.eye.y - (height - 0.8) * cam.up.y) * cam.ratio,
            ) * 2.
                / cam.width;
            assert!(cam.strike_aim(uv, game.server.snapshot()).distance(at) < 0.001);
        }
    }
}

#[test]
fn open_guard_has_no_invisible_side_for_the_cursor_to_hit() {
    let mut game = Range::default();
    game.select(LIVE);
    let at = game.server.snapshot().actors[0].at;
    game.server.step(cast(Shield, at - Vec2::Y), None);
    game.update(0., 1.6);
    let cam = game.frame.cam;
    let screen = |point: Vec2, h: f32| {
        let delta = point - cam.center;
        vec2(
            delta.x,
            (delta.y * cam.eye.y - (h - 0.8) * cam.up.y) * cam.ratio,
        ) * 2.
            / cam.width
    };
    let s = game.server.snapshot();
    let guard = s
        .effects
        .iter()
        .find(|v| matches!(v.kind, Ward(Shield)))
        .unwrap();
    assert!(cam.strike_aim(screen(at, 0.), s).distance(at) < 0.0001);
    assert!(guard.roof(at + Vec2::Y * 0.25).is_none());
    for point in [at, at - Vec2::Y * 1.05, at + vec2(0.33, -0.58)] {
        let uv = screen(point, guard.roof(point).unwrap());
        let hit = cam.strike_aim(uv, s);
        let back = screen(hit, guard.roof(hit).unwrap());
        assert!(back.distance(uv) < 0.0001);
    }
}

/// Whether no bolt is left. Small arcs may still crawl over whoever is shocked.
fn calm(g: &Range) -> bool {
    let shocked = |p: glam::Vec3| {
        let all = g.server.snapshot().actors.iter();
        let mut all = all.filter(|a| a.shock > 0.);
        all.any(|a| a.at.distance(vec2(p.x, p.z)) < 1.4)
    };
    strokes(g).iter().all(|&(p, _)| shocked(p))
}
/// The pieces of all strokes of lightning: middle, and light of the channel.
fn strokes(g: &Range) -> Vec<(glam::Vec3, f32)> {
    let all = g.frame.plumes.iter();
    all.filter(|p| p.show == Show::Bolt as u32 as f32)
        .map(|p| (p.at, p.lit))
        .collect()
}

#[test]
fn a_burst_stays_where_it_was_cast_while_the_caster_walks_on() {
    let mut game = Range::default();
    game.select(LIVE);
    let origin = game.server.snapshot().actors[0].at;
    game.server.step(cast(Burst, origin + Vec2::X), None);
    let walk = Command {
        movement: Vec2::Y,
        ..Command::idle(Burst, origin + Vec2::X)
    };
    for tick in 0..14 {
        game.server.step(walk, None);
        game.update(0., 1.6);
        let all = strokes(&game);
        assert!(!all.is_empty(), "tick {tick}");
        let far = |p: &glam::Vec3| vec2(p.x, p.z).distance(origin);
        assert!(all.iter().all(|(p, _)| far(p) < BURST_RADIUS + 0.9));
        assert!(all.iter().any(|(p, _)| far(p) < 1.2));
    }
    let s = game.server.snapshot();
    assert!(s.actors[0].at.distance(origin) > 0.8);
}

#[test]
fn guard_intercepts_sky_strikes_and_nearby_splash_while_held() {
    for offset in [Vec2::ZERO, Vec2::X * 0.95, -Vec2::X * 0.95] {
        let mut sim = fixed::new(LIVE);
        let a = sim.snapshot().actors[0].at;
        let b = sim.snapshot().actors[1].at;
        let aim = b + offset;
        sim.step(cast(Strike, aim), Some(cast(Shield, a)));
        let s = sim.snapshot();
        assert_eq!(s.actors[1].hp, 100.);
        assert_eq!(s.actors[1].shock, 0.);
        if offset == Vec2::ZERO {
            assert!(
                s.effects
                    .iter()
                    .any(|e| matches!(e.kind, Hit(Strike)) && e.height > 2. && e.a == b)
            );
        }
        for _ in 0..14 {
            sim.step(Command::idle(Strike, aim), None);
        }
        sim.step(cast(Strike, aim), None);
        let hp = sim.snapshot().actors[1].hp;
        if offset == Vec2::ZERO {
            assert_eq!(hp, 65.);
        } else {
            assert!(hp > 65. && hp < 100.);
        }
    }
}

#[test]
fn strike_leaves_only_char_and_wards_leave_the_ground_clean() {
    let mut game = Range::default();
    for scene in [6, 32, 33] {
        game.select(scene);
        game.update(0., 1.6);
        assert!(!strokes(&game).is_empty());
        game.seek(65);
        game.update(0., 1.6);
        assert!(calm(&game));
        let burnt = game.frame.plumes.iter();
        let burnt = burnt.filter(|p| p.show == Show::Scar as u32 as f32).count();
        assert_eq!(burnt > 0, scene == 6);
    }
    let mut sim = fixed::new(LIVE);
    let target = sim.snapshot().actors[1].at;
    sim.step(cast(Strike, target), None);
    for _ in 0..140 {
        assert_eq!(sim.snapshot().actors[1].hp, 65.);
        sim.step(Command::idle(Strike, target), None);
    }
    assert!(
        !sim.snapshot()
            .effects
            .iter()
            .any(|v| matches!(v.kind, Hit(Strike)))
    );
}

#[test]
fn moving_and_turning_does_not_drag_burst_channels() {
    let mut still = Range::default();
    let mut moving = Range::default();
    for g in [&mut still, &mut moving] {
        g.select(7);
        g.server = fixed::new(7);
        g.server.step(cast(Burst, Vec2::Y), None);
    }
    let channels = |g: &mut Range| {
        g.update(0., 1.6);
        strokes(g)
    };
    for tick in 1..15 {
        still.server.step(Command::idle(Burst, Vec2::Y), None);
        moving.server.step(
            Command {
                movement: Vec2::X,
                ..Command::idle(Burst, -Vec2::Y)
            },
            None,
        );
        let expected = channels(&mut still);
        assert!(!expected.is_empty());
        assert_eq!(channels(&mut moving), expected, "tick {tick}");
    }
}

#[test]
fn swinging_chain_leaves_old_segments_at_their_world_positions() {
    let mut game = Range::default();
    game.select(LIVE);
    game.playing = false;
    let aim = game.server.snapshot().actors[1].at;
    let origin = game.server.snapshot().actors[0].at;
    let mut sample = |aim| {
        game.server.step(cast(Chain, aim), None);
        game.update(0., 1.6);
        let centers = strokes(&game);
        (centers, game.server.snapshot().actors[1].hp)
    };
    let (before, hp) = sample(aim);
    assert!(hp < 100.);
    let away = origin - (aim - origin);
    let (after, next_hp) = sample(away);
    assert_eq!(hp, next_hp);
    let left_over = |pts: &[(glam::Vec3, f32)]| {
        pts.iter()
            .filter(|(p, light)| *light < 0.5 && before.iter().any(|(q, _)| q.distance(*p) < 1e-4))
            .count()
    };
    assert!(left_over(&after) >= 4);
    assert!(
        after
            .iter()
            .any(|(p, light)| *light > 0.5 && p.x < origin.x - 1.)
    );
    for _ in 0..6 {
        let (points, hp_now) = sample(away);
        assert_eq!(hp, hp_now);
        assert!(!points.is_empty(), "held discharge vanished");
    }
    assert_eq!(left_over(&sample(away).0), 0);
}

#[test]
fn chain_restrikes_are_repeatable_and_end_on_release() {
    let mut game = Range::default();
    game.select(8);
    let mut stroke = |tick| {
        game.seek(tick);
        game.update(0., 1.6);
        strokes(&game)
    };
    let first = stroke(32);
    assert!(!first.is_empty());
    assert_ne!(first, stroke(40));
    assert_eq!(first, stroke(32));
    stroke(134);
    assert!(calm(&game));
}

#[test]
fn electric_flinch_preserves_walk_facing_and_cast() {
    let mut sim = fixed::new(LIVE);
    let start = sim.snapshot().actors[0].at;
    for i in 0..20 {
        let p = sim.snapshot().actors[0];
        sim.step(
            Command {
                movement: Vec2::Y,
                ..cast(Beam, p.at + Vec2::X)
            },
            Some(cast(Chain, p.at)),
        );
        let s = sim.snapshot();
        let caster = s.actors[0];
        assert!(caster.shock > 0.);
        assert!(
            (caster.flinch - (0.15 - i as f32 * DT).max(0.)).abs() < 1e-6,
            "tick {i}"
        );
        assert!(caster.dir.x > 0.99 && caster.at.y > start.y);
        assert_eq!(caster.pose, 1.);
        assert!(
            s.effects
                .iter()
                .any(|e| matches!(e.kind, Ray(Beam)) && e.owner == 0 && e.a == caster.hand())
        );
    }
}

/// Whether a blow stirs the light in a raised guard. Its normals grow longer there.
fn stirred(f: &bellward_effects::Frame) -> bool {
    let guard = f.fx.iter().filter(|v| v.ink[2] == 9.);
    let long = guard.map(|v| glam::Vec3::from_slice(&v.color[..3]).length());
    long.fold(0., f32::max) > 1.2
}

#[test]
fn forward_shield_rests_before_contact_and_recovers_under_hold() {
    let mut game = Range::default();
    game.select(9);
    let mut resting = Vec::new();
    for (tick, flared) in [
        (HERO[9], false),
        (57, false),
        (65, true),
        (107, true),
        (125, false),
    ] {
        game.seek(tick);
        game.update(0., 1.6);
        let fx = &game.frame.fx;
        assert_eq!(stirred(&game.frame), flared, "tick {tick}");
        let surface: Vec<_> = fx
            .iter()
            .filter(|v| v.ink[2] == 9.)
            .map(|v| v.position)
            .collect();
        assert!(!surface.is_empty());
        if resting.is_empty() {
            resting = surface;
        } else {
            assert_eq!(surface.len(), resting.len());
            let displacement = surface
                .iter()
                .flatten()
                .zip(resting.iter().flatten())
                .map(|(a, b)| (a - b).abs())
                .fold(0.0_f32, f32::max);
            if flared {
                assert!(displacement > 0.1, "tick {tick}: {displacement}");
            } else {
                assert!(displacement < 0.00001, "tick {tick}: {displacement}");
            }
        }
    }
}

#[test]
fn all_arcane_ward_pairings_protect_the_defender() {
    for (scene, attack, ward) in [
        (19, Beam, Shield),
        (23, Orb, Shield),
        (25, Nova, Shield),
        (26, Beam, Wall),
        (27, Orb, Wall),
        (28, Nova, Wall),
        (29, Beam, Dome),
        (30, Orb, Dome),
        (31, Nova, Dome),
    ] {
        let mut server = fixed::new(scene);
        let defender = server.snapshot().actors[1].at;
        let mut seen = false;
        for _ in 0..DURATION {
            server.demo_step();
            let state = server.snapshot();
            if let Some(barrier) = state
                .effects
                .iter()
                .find(|v| matches!(v.kind,Ward(s) if s==ward))
            {
                seen |= state.effects.iter().any(|v| match (attack, v.kind) {
                    (Beam, Ray(Beam)) if v.owner == 0 => {
                        let offset = v.b - barrier.a;
                        if matches!(ward, Dome | Shield) {
                            (offset.length() - barrier.radius()).abs() < 0.001
                        } else {
                            offset.dot(barrier.b).abs() < 0.001
                        }
                    }
                    (Orb, OrbWard) => v.owner == 1,
                    (Nova, Wave(Nova)) => state.reaction == "Nova blocked",
                    _ => false,
                });
            }
            assert_eq!(state.actors[1].hp, 100., "scene {scene}");
            assert_eq!(state.actors[1].at, defender);
            if ward != Shield {
                assert!(
                    !state
                        .effects
                        .iter()
                        .any(|e| e.owner == 1 && matches!(e.kind, Ray(Beam) | Shot(Orb)))
                );
            }
        }
        assert!(seen, "no contact in scene {scene}");
        if attack == Nova {
            assert_eq!(server.snapshot().actors[2].hp, 75.);
            assert!(
                server.snapshot().actors[2]
                    .at
                    .distance(fixed::new(scene).snapshot().actors[2].at)
                    > 1.
            );
        }
    }
}

#[test]
fn nova_remembers_only_sectors_blocked_when_the_front_arrives() {
    for (start, end, front, expected) in [
        (0, 30, true, 100.),
        (0, 9, true, 100.),
        (10, 30, true, 75.),
        (0, 30, false, 75.),
    ] {
        let mut server = fixed::new(25);
        let caster = server.snapshot().actors[0].at;
        let target = server.snapshot().actors[1].at;
        for t in 0..30 {
            let guard = cast(Shield, if front { caster } else { target * 2. - caster });
            server.step(
                cast(Nova, target),
                (start..end).contains(&t).then_some(guard),
            );
        }
        assert_eq!(
            server.snapshot().actors[1].hp,
            expected,
            "start={start} end={end} front={front}"
        );
    }
}

#[test]
fn a_late_guard_does_not_show_a_false_nova_impact() {
    for (start, expected) in [(0, true), (10, false)] {
        let mut game = Range::default();
        game.select(25);
        game.seek(0);
        let origin = game.server.snapshot().actors[0].at;
        let target = game.server.snapshot().actors[1].at;
        for tick in 0..14 {
            game.server.step(
                cast(Nova, target),
                (tick >= start).then_some(cast(Shield, origin)),
            );
        }
        game.update(0., 1.6);
        assert!(game.frame.fx.iter().any(|v| v.ink[2] == 9.));
        assert_eq!(stirred(&game.frame), expected);
    }
}

#[test]
fn release_keeps_a_visual_afterglow_without_blocking_a_beam() {
    let mut server = fixed::new(LIVE);
    let origin = server.snapshot().actors[0].at;
    let target = server.snapshot().actors[1].at;
    server.step(Command::idle(Beam, target), Some(cast(Shield, origin)));
    for _ in 0..6 {
        server.step(cast(Beam, target), None);
    }
    assert!(
        server
            .snapshot()
            .effects
            .iter()
            .any(|e| matches!(e.kind, WardFade))
    );
    assert!(server.snapshot().actors[1].hp < 100.);
    assert_eq!(server.snapshot().actors[0].hp, 100.);
}

#[test]
fn practice_dome_survives_repeated_casts_and_rival_changes() {
    for attack in [Beam, Orb, Nova] {
        let mut server = fixed::new(LIVE);
        let dome = server
            .snapshot()
            .effects
            .iter()
            .find(|e| matches!(e.kind, Ward(Dome)))
            .copied()
            .unwrap();
        let origin = server.snapshot().actors[0].at;
        assert!(origin.distance(dome.a) > dome.radius() + 0.85);
        assert!(origin.distance(dome.a) < 4.25);
        let mut hits = 0;
        for tick in 0..640 {
            let rival = (tick % 200 == 50).then_some(cast(Dome, origin));
            let cmd = if tick % 80 == 79 {
                Command::idle(attack, dome.a)
            } else {
                cast(attack, dome.a)
            };
            server.step(cmd, rival);
            let state = server.snapshot();
            assert_eq!(state.actors[dome.owner].hp, 100.);
            assert_eq!(state.actors[dome.owner].at, dome.a);
            assert_eq!(
                state
                    .effects
                    .iter()
                    .filter(|e| matches!(e.kind, Ward(Dome))
                        && e.owner == dome.owner
                        && e.a == dome.a)
                    .count(),
                1
            );
            if state.reaction
                == if attack == Nova {
                    "Nova blocked"
                } else {
                    "Ward contact"
                }
            {
                hits += 1;
            }
        }
        assert!(hits > 300, "{attack:?} {hits}");
    }
}

#[test]
fn practice_dome_intercepts_at_arms_length_and_allows_casting_inside() {
    for spell in [Orb, Beam] {
        let mut sim = fixed::new(LIVE);
        let dome = sim.snapshot().effects[0];
        let dir = (dome.a - sim.snapshot().actors[0].at).normalize();
        let walk = Command {
            movement: dir,
            ..Command::idle(spell, dome.a)
        };
        for _ in 0..19 {
            sim.step(walk, None);
        }
        let p = sim.snapshot().actors[0];
        assert!(p.at.distance(dome.a) > dome.radius() && p.hand().distance(dome.a) < dome.radius());
        for _ in 0..15 {
            sim.step(cast(spell, dome.a), None);
        }
        assert_eq!(sim.snapshot().actors[dome.owner].hp, 100.);
        for _ in 0..15 {
            sim.step(walk, None);
        }
        assert!(sim.snapshot().actors[0].at.distance(dome.a) < dome.radius());
        for _ in 0..15 {
            sim.step(cast(spell, dome.a), None);
        }
        assert!(sim.snapshot().actors[dome.owner].hp < 100.);
    }
}

#[test]
fn aimed_casts_move_across_placed_wards() {
    for scene in [26, 27, 29, 30] {
        let mut server = fixed::new(scene);
        let mut points = Vec::new();
        for _ in 0..132 {
            server.demo_step();
            for fx in &server.snapshot().effects {
                match fx.kind {
                    Ray(Beam) if fx.power >= 1. => points.push(fx.b),
                    OrbWard if fx.age == 0. => points.push(fx.a),
                    _ => {}
                }
            }
        }
        assert!(
            points.iter().any(|p| points[0].distance(*p) > 1.),
            "scene {scene}"
        );
    }
}

#[test]
fn spellbook_order_and_cast_modes() {
    assert_eq!(
        BOOK,
        [
            Beam, Orb, Nova, Fire, Spark, Inferno, Strike, Burst, Chain, Shield, Wall, Dome, Mend,
            Link, Revive, Push, Gust, Ice, Flash
        ]
    );
    assert_eq!(
        BOOK.into_iter().filter(|s| s.held()).collect::<Vec<_>>(),
        [Beam, Orb, Fire, Chain, Shield]
    );
    for (i, spell) in BOOK.into_iter().enumerate() {
        let server = pose(i, HERO[i]);
        assert!(
            server
                .snapshot()
                .effects
                .iter()
                .any(|e| matches!(e.kind,Ray(s)|Shot(s)|Hit(s)|Ward(s)|Wave(s) if s==spell)),
            "{spell:?}"
        );
    }
}

/// The pieces of gas and light of these kinds. Kinds that come in two runs count with both.
fn gas(g: &Range, kinds: &[Show]) -> Vec<Plume> {
    let of = |p: &&Plume| {
        kinds.iter().any(|&k| {
            let runs = if k == Show::Burst { 2. } else { 1. };
            let first = f32::from(k as u8);
            (first..first + runs).contains(&p.show)
        })
    };
    g.frame.plumes.iter().filter(of).copied().collect()
}
fn finite(g: &Range) -> bool {
    let fx = g.frame.fx.iter();
    let mut fx = fx.flat_map(|v| v.position.iter().chain(&v.color).chain(&v.ink));
    fx.all(|x| x.is_finite())
        && g.frame.plumes.iter().all(|p| {
            let places = [p.at, p.x, p.y, p.tint, p.hollow];
            let rest = [
                p.deep, p.age, p.heat, p.cover, p.worn, p.seed, p.lit, p.open,
            ];
            places.iter().all(|v| v.is_finite()) && rest.iter().all(|x| x.is_finite())
        })
}
fn dark(g: &Range) -> bool {
    g.frame.fx.is_empty() && g.frame.plumes.is_empty() && g.frame.uniforms[3][2] == 0.
}
/// Whether arcane drops fly where the beam of the first caster ends.
fn sparks_at(g: &Range) -> bool {
    let s = g.server.snapshot();
    let mut rays = s.effects.iter();
    let Some(ray) = rays.find(|v| v.kind == Ray(Beam) && v.power >= 1.) else {
        return false;
    };
    let near = |p: &Plume| vec2(p.at.x, p.at.z).distance(ray.b) < 1.2;
    gas(g, &[Show::Drop]).iter().any(near)
}

#[test]
fn beam_charge_contact_and_cooling_follow_the_timeline() {
    let mut g = Range::default();
    g.seek(0);
    for tick in 0..=DURATION {
        g.update(0., 16. / 9.);
        assert_eq!(g.server.snapshot().tick, tick);
        // The jet comes apart as long as the rules keep its tail.
        let jet = !gas(&g, &[Show::Flow]).is_empty();
        let heat = g.frame.solid.iter().find(|v| v.ink[2] == 25.).unwrap().ink[3];
        assert_eq!(
            sparks_at(&g),
            (21..=132).contains(&tick),
            "impact at {tick}"
        );
        assert_eq!(jet, (19..=150).contains(&tick), "jet at {tick}");
        assert_eq!(heat > 0., (22..=151).contains(&tick), "heat at {tick}");
        if (12..=18).contains(&tick) {
            // It is drawn in before it leaves.
            assert!(gas(&g, &[Show::Shred]).len() > 10, "charge at {tick}");
        }
        if tick > 152 {
            assert!(dark(&g), "left at {tick}");
        }
        assert!(finite(&g));
        g.advance();
    }
}

#[test]
fn beam_debris_is_repeatable_and_specific_to_stone() {
    let mut g = Range::default();
    let chips = |g: &Range| {
        g.frame
            .solid
            .iter()
            .filter(|v| v.ink[2] == 2.)
            .map(|v| v.position)
            .collect::<Vec<_>>()
    };
    let dust = |g: &Range| g.frame.fx.iter().any(|v| v.ink[2] == 26.);
    g.seek(32);
    g.update(0., 1.6);
    let first = chips(&g);
    assert!(!first.is_empty() && dust(&g));
    g.seek(181);
    g.update(0., 1.6);
    assert!(chips(&g).is_empty() && !dust(&g));
    g.seek(32);
    g.update(0., 1.6);
    assert_eq!(first, chips(&g));
    g.select(LIVE);
    g.playing = false;
    let rival = g.server.snapshot().actors[1].at;
    for _ in 0..32 {
        g.server.step(cast(Beam, rival), None);
    }
    g.update(0., 1.6);
    assert!(sparks_at(&g));
    assert!(chips(&g).is_empty() && !dust(&g));
}

#[test]
fn sweeping_a_held_beam_onto_stone_starts_a_fresh_impact() {
    let mut g = Range::default();
    g.select(LIVE);
    g.playing = false;
    let rock = g.server.snapshot().actors[4].at;
    let open = vec2(-9., 0.8);
    let heat = |g: &Range| g.frame.solid.iter().find(|v| v.ink[2] == 25.).unwrap().ink[3];
    for _ in 0..2 {
        for _ in 0..60 {
            g.server.step(cast(Beam, open), None);
        }
        g.server.step(cast(Beam, rock), None);
        g.update(0., 1.6);
        assert!(heat(&g) > 0. && heat(&g) < 0.1);
        for _ in 0..16 {
            g.server.step(cast(Beam, rock), None);
        }
        g.update(0., 1.6);
        assert_eq!(heat(&g), 1.);
    }
}

#[test]
fn released_beam_leaves_light_but_stops_damage_including_reflections() {
    for reflect in [false, true] {
        let mut sim = fixed::new(LIVE);
        let a = sim.snapshot().actors[0].at;
        let b = sim.snapshot().actors[1].at;
        let ward = reflect.then(|| cast(Shield, a));
        for _ in 0..5 {
            sim.step(cast(Beam, b), ward);
        }
        let target = usize::from(!reflect);
        let hp = sim.snapshot().actors[target].hp;
        assert!(hp < 100.);
        let idle = Command::idle(Beam, b);
        sim.step(idle, ward);
        assert_eq!(
            sim.snapshot()
                .effects
                .iter()
                .filter(|e| matches!(e.kind, BeamTail))
                .count(),
            if reflect { 2 } else { 1 }
        );
        for _ in 0..20 {
            assert_eq!(sim.snapshot().actors[target].hp, hp);
            sim.step(idle, ward);
        }
        assert!(
            !sim.snapshot()
                .effects
                .iter()
                .any(|e| matches!(e.kind, BeamTail))
        );
    }
}

#[test]
fn recasting_preserves_hot_rock_and_reserves_light_for_new_spells() {
    let mut game = Range::default();
    game.select(LIVE);
    game.playing = false;
    let rock = game.server.snapshot().actors[4].at;
    let heat = |g: &Range| g.frame.solid.iter().find(|v| v.ink[2] == 25.).unwrap().ink[3];
    for _ in 0..40 {
        game.server.step(cast(Beam, rock), None);
    }
    game.server.step(Command::idle(Beam, rock), None);
    game.update(0., 1.6);
    assert!(heat(&game) > 0.97);
    for _ in 0..3 {
        game.server.step(cast(Beam, rock), None);
        game.update(0., 1.6);
        assert!(heat(&game) > 0.87);
        game.server.step(Command::idle(Beam, rock), None);
    }
    game.server.step(cast(Fire, rock), None);
    game.update(0., 1.6);
    assert_eq!(game.frame.uniforms[5][3], 1.85);
}

#[test]
fn held_spells_stop_and_single_casts_do_not_repeat() {
    for spell in BOOK {
        let mut sim = fixed::new(LIVE);
        let cmd = cast(spell, vec2(-3., 5.));
        for _ in 0..73 {
            sim.step(cmd, None)
        }
        let active = |sim: &Server| {
            sim.snapshot()
                .effects
                .iter()
                .filter(|v| v.age == 0.)
                .count()
        };
        match spell {
            Orb => assert_eq!(
                sim.snapshot()
                    .effects
                    .iter()
                    .filter(|e| matches!(e.kind, Shot(Orb)))
                    .count(),
                3
            ),
            _ if spell.held() => assert_eq!(active(&sim), 1, "{spell:?}"),
            _ => assert_eq!(active(&sim), 0, "{spell:?}"),
        }
        sim.step(Command::idle(spell, cmd.aim), None);
        assert!(
            !sim.snapshot()
                .effects
                .iter()
                .any(|v| matches!(v.kind, Ray(Beam | Fire | Chain) | Ward(Shield)))
        );
    }
}

#[test]
fn poses_can_be_replayed_at_any_speed() {
    let mut game = Range::default();
    for (scene, tick) in HERO.into_iter().enumerate() {
        game.select(scene);
        game.update(0., 1.67);
        // The strokes, and the gas that most spells are made of.
        let drawn = |g: &Range| {
            let gas = bytemuck::cast_slice::<_, u8>(&g.frame.plumes);
            [bytemuck::cast_slice::<_, u8>(&g.frame.fx), gas].concat()
        };
        let expected = drawn(&game);
        assert!(!expected.is_empty(), "{scene}");
        game.seek(0);
        game.playing = true;
        game.speed = 0.25;
        for _ in 0..tick {
            game.update(DT * 4., 1.67)
        }
        assert_eq!(game.server.snapshot().tick, tick);
        assert!(expected == drawn(&game), "{scene}");
        for v in game.frame.solid.iter().chain(&game.frame.fx) {
            assert!(
                v.position
                    .iter()
                    .chain(&v.color)
                    .chain(&v.ink)
                    .all(|x| x.is_finite()),
                "{scene}: {v:?}"
            );
        }
        game.seek(DURATION);
        game.advance();
        assert_eq!(game.server.snapshot().tick, 1);
    }
}

#[test]
fn first_cast_frames_have_valid_lights() {
    let mut game = Range::default();
    for scene in 0..HERO.len() {
        game.select(scene);
        for tick in [0, 11, 12, 21, 22] {
            game.seek(tick);
            game.update(0., 1.6);
            let rows = game.frame.uniforms;
            let count = rows[3][2] as usize;
            for i in 0..count {
                let width = rows[5 + 2 * i][3];
                if width < 0. {
                    assert!(game.server.snapshot().effects.iter().any(|e| matches!(
                        e.kind,
                        Wave(Nova | Burst) | Ward(Dome)
                    )
                        && (e.radius() - rows[4 + 2 * i][2]).abs() < 0.001));
                    assert!(rows[4 + 2 * i][2] > 0.);
                }
                assert_ne!(width, 0., "scene {scene} tick {tick}");
            }
            assert!(rows.iter().flatten().all(|v| v.is_finite()));
        }
    }
}

#[test]
fn loop_keeps_elapsed_time_across_the_boundary() {
    let mut game = Range::default();
    game.seek(DURATION - 1);
    game.playing = true;
    game.update(3.5 * DT, 1.6);
    assert_eq!(game.server.snapshot().tick, 2);
    game.update(0.6 * DT, 1.6);
    assert_eq!(game.server.snapshot().tick, 3);
}

#[test]
fn traveling_spells_stop_at_a_forward_shield() {
    for spell in [Ice, Push] {
        let mut sim = fixed::new(LIVE);
        let a = sim.snapshot().actors[0].at;
        let b = sim.snapshot().actors[1].at;
        for tick in 0..60 {
            sim.step(cast(spell, b), Some(cast(Shield, a)));
            let defender = sim.snapshot().actors[1];
            assert_eq!(defender.chill, 0.);
            assert_eq!(defender.at, b);
            assert_eq!(defender.hp, 100.);
            if tick == 0 || tick == 20 {
                assert_eq!(
                    sim.snapshot()
                        .effects
                        .iter()
                        .any(|e| matches!(e.kind, Ricochet)),
                    tick > 0
                );
            }
        }
    }
}

#[test]
fn reflection_changes_owner_and_delivers_damage() {
    for spell in [Beam, Orb] {
        let mut sim = fixed::new(LIVE);
        let a = sim.snapshot().actors[0].at;
        let b = sim.snapshot().actors[1].at;
        let mut seen = false;
        for _ in 0..55 {
            sim.step(cast(spell, b), Some(cast(Shield, a)));
            seen |= sim
                .snapshot()
                .effects
                .iter()
                .any(|e| e.owner == 1 && matches!(e.kind, Shot(Orb) | Ray(Beam)));
        }
        let actors = &sim.snapshot().actors;
        assert!(seen && actors[0].hp < 100., "{spell:?}");
        assert_eq!(actors[1].hp, 100.);
    }
}

#[test]
fn each_encounter_has_a_physical_result() {
    let beam = pose(19, HERO[19]);
    let segments: Vec<_> = beam
        .snapshot()
        .effects
        .iter()
        .filter(|v| matches!(v.kind, Ray(Beam)))
        .collect();
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[0].b, segments[1].a);
    assert!(segments[1].b.distance(beam.snapshot().actors[2].at) < 1.);
    let steam = pose(20, HERO[20]);
    let contact = steam
        .snapshot()
        .effects
        .iter()
        .find(|v| matches!(v.kind, Steam))
        .unwrap()
        .a;
    for v in &steam.snapshot().effects {
        if matches!(v.kind, Ray(_)) {
            assert_eq!(v.b, contact)
        }
    }
    let gust = pose(21, HERO[21]);
    assert!(
        gust.snapshot()
            .effects
            .iter()
            .any(|v| matches!(v.kind, Ray(Fire)) && v.power > 1.)
    );
    let shock = pose(22, HERO[22]);
    assert!(
        shock
            .snapshot()
            .effects
            .iter()
            .any(|v| matches!(v.kind, Arc))
    );
    assert!(shock.snapshot().actors.iter().skip(1).all(|a| a.shock > 0.));
    let rebound = pose(23, HERO[23]);
    assert!(
        rebound
            .snapshot()
            .effects
            .iter()
            .any(|v| matches!(v.kind, Shot(Orb)) && v.owner == 1 && v.b.x < 0.)
    );
    let dome = pose(24, HERO[24]);
    let impact = dome
        .snapshot()
        .effects
        .iter()
        .find(|v| matches!(v.kind, Hit(Inferno)))
        .unwrap();
    assert!((impact.a.distance(dome.snapshot().actors[0].at) - 2.55).abs() < 0.01);
    assert_eq!(dome.snapshot().actors[0].hp, 100.);
}

#[test]
fn heal_and_revive_respect_downed_state() {
    for spell in [Mend, Revive] {
        let mut sim = fixed::new(LIVE);
        for _ in 0..107 {
            sim.step(cast(spell, Vec2::X), None)
        }
        let actors = &sim.snapshot().actors;
        assert!(actors[2].hp > 42.);
        assert_eq!(actors[3].hp > 0., spell == Revive);
        assert_eq!(actors[3].down, if spell == Revive { 0. } else { 1. });
    }
    assert!(pose(12, 98).snapshot().actors[1].hp > 75.);
    assert!(pose(13, 80).snapshot().actors[1].hp > 75.);
}

#[test]
fn ice_waits_for_contact_and_fire_thaws_it() {
    let mut sim = fixed::new(LIVE);
    let aim = sim.snapshot().actors[1].at;
    for _ in 0..6 {
        sim.step(cast(Ice, aim), None)
    }
    assert_eq!(sim.snapshot().actors[1].chill, 0.);
    for _ in 0..56 {
        sim.step(Command::idle(Ice, aim), None)
    }
    assert!(sim.snapshot().actors[1].chill > 0.);
    for _ in 0..10 {
        sim.step(cast(Fire, aim), None)
    }
    assert_eq!(sim.snapshot().actors[1].chill, 0.);
    assert!(
        sim.snapshot()
            .effects
            .iter()
            .any(|v| matches!(v.kind, Steam))
    );
}

#[test]
fn beam_slows_as_it_extends_and_only_hits_after_contact() {
    let mut sim = fixed::new(LIVE);
    let origin = sim.snapshot().actors[0].at;
    let mut previous = 0.;
    let mut last_step = f32::INFINITY;
    for _ in 0..7 {
        sim.step(cast(Beam, origin - Vec2::X), None);
        let ray = sim
            .snapshot()
            .effects
            .iter()
            .find(|e| matches!(e.kind, Ray(Beam)))
            .unwrap();
        let length = ray.a.distance(ray.b);
        assert!(length > previous && length - previous < last_step);
        last_step = length - previous;
        previous = length;
    }
    assert!((previous - 12.).abs() < 1e-4);
    for reflect in [false, true] {
        let mut sim = fixed::new(LIVE);
        let rival = sim.snapshot().actors[1].at;
        let ward = reflect.then(|| cast(Shield, origin));
        let hit = if reflect { 4 } else { 2 };
        for tick in 1..=hit {
            sim.step(cast(Beam, rival), ward);
            let target = usize::from(!reflect);
            assert_eq!(
                sim.snapshot().actors[target].hp < 100.,
                tick == hit,
                "reflection={reflect} tick={tick}"
            );
            if reflect && tick == 1 {
                assert!(
                    !sim.snapshot()
                        .effects
                        .iter()
                        .any(|v| matches!(v.kind, Ray(Beam)) && v.owner == 1)
                );
            }
        }
    }
}

#[test]
fn distant_shield_still_gets_the_full_reflection() {
    let mut sim = fixed::new(LIVE);
    let rival = sim.snapshot().actors[1].at;
    let mut retreat = Command::idle(Beam, rival);
    retreat.movement = (sim.snapshot().actors[0].at - rival).normalize();
    for _ in 0..51 {
        sim.step(retreat, None);
    }
    let origin = sim.snapshot().actors[0].at;
    for _ in 0..12 {
        sim.step(cast(Beam, rival), Some(cast(Shield, origin)));
    }
    let rays: Vec<_> = sim
        .snapshot()
        .effects
        .iter()
        .filter(|v| matches!(v.kind, Ray(Beam)))
        .collect();
    assert_eq!(rays.len(), 2);
    assert!(rays[0].a.distance(rays[0].b) > 6.);
    assert!((rays[1].a.distance(rays[1].b) - 6.).abs() < 0.001);
}

#[test]
fn sweeping_a_live_beam_leaves_drops_at_their_emission_points() {
    let mut game = Range::default();
    game.select(LIVE);
    game.playing = false;
    let origin = game.server.snapshot().actors[0].at;
    // Where each was thrown from, and with what push. That never changes while it flies.
    let left = |game: &mut Range| {
        game.update(0., 1.6);
        let mut all = gas(game, &[Show::Drop]);
        all.retain(|p| p.at.x < origin.x - 1. && p.cover > 0.2);
        all.iter().map(|p| p.hollow).collect::<Vec<_>>()
    };
    for _ in 0..30 {
        game.server.step(cast(Beam, origin - Vec2::X), None);
    }
    let before = left(&mut game);
    assert!(before.len() >= 5, "{}", before.len());
    game.server.step(cast(Beam, origin + Vec2::Y), None);
    let after = left(&mut game);
    assert!(after.len() >= 5, "{}", after.len());
    assert!(after.iter().all(|p| before.contains(p)));
    // The jet itself has turned.
    let jets = gas(&game, &[Show::Flow]);
    assert!(!jets.is_empty() && jets.iter().all(|p| p.at.x > origin.x - 1.));
    for _ in 0..21 {
        game.server.step(cast(Beam, origin + Vec2::Y), None);
    }
    assert!(left(&mut game).is_empty());
}

#[test]
fn arcane_drops_fall_without_retracing_the_cast() {
    let mut game = Range::default();
    for (scene, tick) in [(0, 137), (1, 24), (2, 26)] {
        game.select(scene);
        let mut drops = |tick| {
            game.seek(tick);
            game.update(0., 1.6);
            let all = gas(&game, &[Show::Drop]);
            all.iter().map(|p| (p.hollow, p.at)).collect::<Vec<_>>()
        };
        let (first, second) = (drops(tick), drops(tick + 3));
        let third = drops(tick + 6);
        assert_eq!(first, drops(tick));
        let find =
            |all: &[(glam::Vec3, glam::Vec3)], id| all.iter().find(|d| d.0 == id).map(|d| d.1);
        let (mut tracked, mut bend, mut most) = (0, 0., 0f32);
        for (id, p) in first {
            let (Some(q), Some(r)) = (find(&second, id), find(&third, id)) else {
                continue;
            };
            // None jumps, and none turns back to where it came from.
            most = most.max(q.distance(p)).max(r.distance(q));
            let (a, b) = (flat(q - p), flat(r - q));
            assert!(a.dot(b) >= -1e-4, "scene {scene}: {p} -> {q} -> {r}");
            assert!(p.y >= 0. && q.y >= 0. && r.y >= 0.);
            bend += (r.y - q.y) - (q.y - p.y);
            tracked += 1;
        }
        println!("scene {scene}: {tracked} drops, {most} m in 3 ticks, bend {bend}");
        assert!(tracked >= 5, "scene {scene}: {tracked}");
        // The fastest leave a burst at 14 m/s.
        assert!(most < 0.75, "scene {scene}: {most}");
        // Thrown every way at first, they fall.
        assert!(
            bend < -0.005 * tracked as f32,
            "scene {scene}: {bend} of {tracked}"
        );
    }
}

#[test]
fn nova_slows_reaches_the_target_once_and_cannot_hurt_its_caster() {
    let mut sim = fixed::new(LIVE);
    let origin = sim.snapshot().actors[0].at;
    let target = sim.snapshot().actors[2];
    let dist = origin.distance(target.at);
    let mut last = 0.;
    let mut step = f32::INFINITY;
    let mut hit = false;
    for _ in 0..64 {
        sim.step(cast(Nova, target.at), None);
        let state = sim.snapshot();
        if let Some(wave) = state.effects.iter().find(|e| matches!(e.kind, Wave(Nova))) {
            assert_eq!(wave.a, origin);
            let r = wave.radius();
            assert!(r >= last && r - last <= step + 1e-5);
            if wave.age > 0. {
                step = r - last;
            }
            last = r;
            hit |= r >= dist;
        }
        assert_eq!(state.actors[0].hp, 100.);
        assert_eq!(state.actors[1].hp, 100.);
        assert_eq!(
            state.actors[2].hp,
            if hit { target.hp - 25. } else { target.hp }
        );
    }
    assert_eq!(last, 4.25);
    assert!(hit && sim.snapshot().actors[2].at.distance(origin) > dist + 1.);
}

#[test]
fn nova_lifts_above_its_ground_wave_and_clears() {
    const LIP: f32 = 188.;
    let mut g = Range::default();
    g.select(2);
    for tick in 0..=65 {
        g.seek(tick);
        g.update(0., 1.6);
        assert!(finite(&g));
        let lip = g.frame.fx.iter().any(|v| v.ink[2] == LIP);
        if tick == HERO[2] {
            let surges = gas(&g, &[Show::Surge]);
            assert!(surges.iter().any(|p| p.at.y > 0.3));
            assert!(lip);
            // The light of the wave runs where the wave hurts.
            let rows = &g.frame.uniforms;
            let lights = (0..rows[3][2] as usize).map(|i| (rows[4 + 2 * i], rows[5 + 2 * i]));
            let rings: Vec<_> = lights.filter(|l| l.1[3] < 0.).map(|l| l.0[2]).collect();
            assert_eq!(rings, [g.server.snapshot().effects[0].radius()]);
        } else if (47..=50).contains(&tick) {
            // The wave on the ground goes first, the rest hangs on for a moment.
            assert!(!lip && !g.frame.plumes.is_empty(), "at {tick}");
        } else if tick >= 58 {
            assert!(dark(&g), "left at {tick}");
        }
    }
}

#[test]
fn orb_cast_crosses_the_meadow_in_nine_ticks() {
    let mut sim = pose(1, 10);
    let origin = sim.snapshot().actors[0].hand();
    let rock = sim.snapshot().actors[1];
    for tick in 1..=9 {
        sim.demo_step();
        let fx = &sim.snapshot().effects;
        let shot = fx.iter().find(|e| matches!(e.kind, Shot(Orb)));
        let hit = fx.iter().find(|e| matches!(e.kind, Hit(Orb)));
        if tick < 9 {
            assert!(hit.is_none());
            let time = DT * tick as f32;
            let traveled = shot.unwrap().a.distance(origin);
            assert!((traveled - time * (55. - 60. * time)).abs() < 1e-4);
        } else {
            assert!(shot.is_none());
            assert!((hit.unwrap().a.distance(rock.at) - rock.radius() - 0.1).abs() < 1e-4);
        }
    }
}

#[test]
fn point_blank_orb_hits_the_near_face_of_the_rock() {
    let mut game = Range::default();
    game.select(LIVE);
    game.playing = false;
    let rock = game.server.snapshot().actors[4];
    for _ in 0..135 {
        let mut cmd = Command::idle(Orb, rock.at);
        cmd.movement = (rock.at - game.server.snapshot().actors[0].at).normalize();
        game.server.step(cmd, None);
    }
    let caster = game.server.snapshot().actors[0];
    assert!(caster.hand().distance(rock.at) < rock.radius());
    game.server.step(cast(Orb, rock.at), None);
    let hit = game
        .server
        .snapshot()
        .effects
        .iter()
        .find(|e| matches!(e.kind, Hit(Orb)))
        .unwrap();
    assert!((hit.a.distance(rock.at) - rock.radius() - 0.1).abs() < 1e-4);
    assert!(hit.a.distance(caster.at) < caster.hand().distance(caster.at));
    for _ in 0..6 {
        game.server.step(Command::idle(Orb, rock.at), None);
    }
    game.update(0., 1.6);
    assert!(
        game.frame
            .solid
            .iter()
            .any(|v| v.ink[2] == 25. && v.ink[3] > 0.)
    );
    assert!(game.frame.fx.iter().any(|v| v.ink[2] == 26.));
}

#[test]
fn orb_release_keeps_flying_and_hits_once() {
    let mut sim = fixed::new(LIVE);
    let target = sim.snapshot().actors[1].at;
    sim.step(cast(Orb, target), None);
    for tick in 2..=60 {
        sim.step(Command::idle(Orb, Vec2::Y), None);
        assert_eq!(
            sim.snapshot().actors[1].hp,
            if tick < 6 { 100. } else { 91. }
        );
    }
}

#[test]
fn orb_volleys_and_rebounds_keep_their_timing() {
    let mut sim = fixed::new(23);
    let mut launches = vec![];
    let mut bounces = vec![];
    let mut hits = vec![];
    for tick in 1..=DURATION {
        sim.demo_step();
        let state = sim.snapshot();
        if (21..=132).contains(&tick) {
            assert_eq!(state.actors[0].pose, 1.);
        }
        for e in state.effects.iter().filter(|e| e.age == 0.) {
            match e.kind {
                OrbLaunch => launches.push(tick),
                OrbWard => bounces.push(tick),
                Hit(Orb) => {
                    assert_eq!(e.owner, 1);
                    assert!(e.a.distance(state.actors[2].at) < 1.02);
                    hits.push(tick);
                }
                _ => {}
            }
        }
    }
    assert_eq!(launches, [21, 48, 75, 102, 129]);
    assert_eq!(bounces, [27, 54, 81, 108, 135]);
    assert_eq!(hits, [33, 60, 87, 114, 141]);
    assert_eq!(sim.snapshot().actors[1].hp, 100.);
}

#[test]
fn fire_catches_near_misses_and_releases_on_a_deliberate_sweep() {
    let mut sim = fixed::new(LIVE);
    let start = sim.snapshot().actors[0].at;
    let rival = sim.snapshot().actors[1].at;
    let axis = (rival - start).normalize();
    for offset in [0.86, 1.19] {
        sim.step(cast(Fire, rival + axis.perp() * offset), None);
        assert!(sim.snapshot().actors[0].dir.distance(axis) < 0.001);
    }
    let new_dir = Vec2::Y;
    sim.step(cast(Fire, start + new_dir * 5.), None);
    assert_eq!(sim.snapshot().actors[0].dir, new_dir);
    assert_eq!(sim.snapshot().actors[1].hp, 100.);
    for _ in 0..16 {
        sim.step(cast(Fire, start + new_dir * 5.), None);
    }
    // Only the two portions already in flight should land.
    assert!((sim.snapshot().actors[1].hp - (100. - 32. * DT)).abs() < 0.001);
    let hp = sim.snapshot().actors[1].hp;
    for _ in 0..6 {
        sim.step(cast(Fire, rival), None);
        assert_eq!(sim.snapshot().actors[1].hp, hp);
    }
    for _ in 0..8 {
        sim.step(cast(Fire, rival), None)
    }
    assert!(sim.snapshot().actors[1].hp < hp);
}

#[test]
fn fire_does_not_bridge_two_directions_or_reactivate_on_recast() {
    let mut game = Range::default();
    game.select(LIVE);
    game.playing = false;
    let a = game.server.snapshot().actors[0].at;
    let b = game.server.snapshot().actors[1].at;
    for _ in 0..6 {
        game.server.step(cast(Fire, b), None);
    }
    game.server.step(Command::idle(Fire, b), None);
    for _ in 0..4 {
        game.server.step(cast(Fire, a + Vec2::Y * 5.), None);
    }
    game.update(0., 1.6);
    let mut new = false;
    let mut old = false;
    for p in game
        .frame
        .plumes
        .iter()
        .filter(|p| (2. ..4.).contains(&p.show))
    {
        let delta = vec2(p.at.x, p.at.z) - a;
        new |= delta.y > 1.8;
        old |= delta.x > 3.65;
        assert!(delta.x < 0.91 || delta.y < 0.48);
    }
    assert!(new && old);
    for _ in 0..14 {
        game.server.step(cast(Fire, a + Vec2::Y * 5.), None);
    }
    assert_eq!(game.server.snapshot().actors[1].hp, 100.);
}

#[test]
fn sweeping_fire_moves_across_wards_and_keeps_the_defender_cool() {
    for scene in 34..=36 {
        let mut game = fixed::new(scene);
        let mut contacts = vec![];
        for _ in 0..160 {
            game.demo_step();
            let state = game.snapshot();
            let defender = state.actors[1];
            assert_eq!(defender.hp, 100., "scene {scene}, tick {}", state.tick);
            assert_eq!(defender.heat, 0.);
            if state.reaction == "Ward contact"
                && let Some(v) = state
                    .effects
                    .iter()
                    .find(|v| matches!(v.kind, Ray(Fire)) && v.power >= 1.)
            {
                let w = state
                    .effects
                    .iter()
                    .find(|w| matches!(w.kind, Ward(_)))
                    .unwrap();
                if matches!(w.kind, Ward(Wall)) {
                    assert!((v.b - w.a).dot(w.b).abs() < 0.001);
                } else {
                    assert!((v.b.distance(w.a) - w.radius()).abs() < 0.001);
                }
                contacts.push(v.b);
            }
        }
        assert!(contacts.len() > 80, "{scene} {}", contacts.len());
        assert!(contacts.iter().any(|q| q.distance(contacts[0]) > 0.9));
    }
}

#[test]
fn fired_flames_collide_with_new_cover_before_reaching_the_target() {
    for spell in [Dome, Wall, Shield] {
        let mut sim = fixed::new(LIVE);
        let a = sim.snapshot().actors[0].at;
        let b = sim.snapshot().actors[1].at;
        for _ in 0..3 {
            sim.step(cast(Fire, b), None);
        }
        for _ in 0..26 {
            sim.step(cast(Fire, b), Some(cast(spell, b.lerp(a, 0.29))));
        }
        assert_eq!(sim.snapshot().actors[1].hp, 100.);
        assert_eq!(sim.snapshot().reaction, "Ward contact");
    }
}

#[test]
fn released_fire_keeps_moving_in_world_space_without_damage() {
    let mut game = Range::default();
    game.select(LIVE);
    game.playing = false;
    let goal = game.server.snapshot().actors[1].at;
    for _ in 0..24 {
        game.server.step(cast(Fire, goal), None)
    }
    let hp = game.server.snapshot().actors[1].hp;
    assert!(hp < 100.);
    let mut turned = Range::default();
    turned.select(LIVE);
    turned.playing = false;
    for _ in 0..24 {
        turned.server.step(cast(Fire, goal), None)
    }
    for tick in 1..=48 {
        game.server.step(Command::idle(Fire, goal), None);
        turned.server.step(Command::idle(Fire, Vec2::Y * 6.), None);
        assert_eq!(game.server.snapshot().actors[1].hp, hp);
        if matches!(tick, 5 | 48) {
            let trails = |g: &mut Range| {
                g.update(0., 1.6);
                g.frame
                    .plumes
                    .iter()
                    .filter(|p| (2. ..4.).contains(&p.show))
                    .map(|p| p.at)
                    .collect::<Vec<_>>()
            };
            let arms = trails(&mut game);
            assert_eq!(arms, trails(&mut turned));
            assert_eq!(arms.is_empty(), tick == 48);
        }
    }
}

#[test]
fn fire_stream_hits_only_after_reaching_its_target_and_stops_at_wards() {
    for guard in [None, Some(Shield), Some(Dome), Some(Wall)] {
        let mut sim = fixed::new(LIVE);
        let a = sim.snapshot().actors[0].at;
        let b = sim.snapshot().actors[1].at;
        for _ in 0..40 {
            sim.step(cast(Fire, b), guard.map(|s| cast(s, b.lerp(a, 0.28))));
            let state = sim.snapshot();
            let ray = state
                .effects
                .iter()
                .find(|v| matches!(v.kind, Ray(Fire)))
                .unwrap();
            if guard.is_some() || ray.power < 1. {
                assert_eq!(state.actors[1].hp, 100.);
                assert_eq!(state.actors[1].heat, 0.);
            }
        }
        assert_eq!(sim.snapshot().actors[1].hp < 100., guard.is_none());
    }
}

#[test]
fn fire_does_not_snap_past_a_wall_near_the_target() {
    let mut sim = fixed::new(7);
    let b = sim.snapshot().actors[2].at;
    let wall = b * 0.8;
    for _ in 0..24 {
        sim.step(cast(Fire, b), Some(cast(Wall, wall)));
    }
    let s = sim.snapshot();
    let ray = s
        .effects
        .iter()
        .find(|v| matches!(v.kind, Ray(Fire)))
        .unwrap();
    assert!(ray.b.distance(wall) < 0.001, "{:?}", ray.b);
    assert_eq!(s.actors[2].hp, 100.);
}

#[test]
fn switching_from_fireball_does_not_hold_released_stream_pose() {
    let mut sim = fixed::new(LIVE);
    let b = vec2(-3., 7.);
    sim.step(cast(Inferno, b), None);
    sim.step(Command::idle(Inferno, b), None);
    sim.step(cast(Fire, b), None);
    for _ in 0..12 {
        sim.step(Command::idle(Fire, b), None)
    }
    assert!(
        sim.snapshot()
            .effects
            .iter()
            .any(|v| matches!(v.kind, Shot(Inferno)))
    );
    assert!(sim.snapshot().actors[0].pose < 0.8);
}

#[test]
fn placed_wards_block_blast_damage() {
    for spell in [Wall, Dome] {
        let mut sim = fixed::new(LIVE);
        let a = sim.snapshot().actors[0].at;
        let b = sim.snapshot().actors[1].at;
        for tick in 0..76 {
            let c = if tick < 51 {
                cast(Inferno, b)
            } else {
                Command::idle(Inferno, b)
            };
            sim.step(c, Some(cast(spell, b.lerp(a, 0.24))))
        }
        assert_eq!(sim.snapshot().actors[1].hp, 100.);
        assert!(
            sim.snapshot()
                .effects
                .iter()
                .any(|v| matches!(v.kind, Hit(Inferno)) && v.power == 0.)
        );
    }
}

#[test]
fn camera_rotation_preserves_mouse_projection() {
    let mut game = Range::default();
    game.select(LIVE);
    for (aspect, yaw) in [(0.78, 1.52), (1.76, 0.), (2.2, 4.23)] {
        game.frame.cam.yaw = yaw;
        game.update(0., aspect);
        let cam = game.frame.cam;
        let uv = vec2(0.26, 0.41);
        for h in [0., 1.15] {
            let p = cam.mouse(uv, h);
            let world = glam::vec4(p.x, h, p.y, 1.);
            let row = |i: usize| glam::Vec4::from_array(game.frame.uniforms[i]).dot(world);
            assert!(uv.distance(vec2(row(0), -row(1))) < 0.00001);
        }
    }
}
