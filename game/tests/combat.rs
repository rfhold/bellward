use bellward_effects::{
    Frame, LIVE, Range,
    sim::{
        BOOK, CHARGE_TICKS, Command, DT,
        Kind::*,
        Server,
        Spell::{self, *},
    },
};
use glam::{Vec2, vec2};

fn cast(spell: Spell, aim: Vec2) -> Command {
    Command {
        pressed: true,
        ..Command::idle(spell, aim)
    }
}

#[test]
fn charge_is_planted_and_scales_damage_radius_and_recoil() {
    let fire = |ticks| {
        let mut sim = Server::new(LIVE);
        let origin = sim.snapshot().actors[0].at;
        let aim = sim.snapshot().actors[1].at;
        for _ in 0..ticks {
            sim.step(
                Command {
                    movement: Vec2::Y,
                    sprint: true,
                    ..cast(Inferno, aim)
                },
                None,
            );
            assert_eq!(sim.snapshot().actors[0].at, origin);
            assert!(
                !sim.snapshot()
                    .effects
                    .iter()
                    .any(|e| matches!(e.kind, Shot(Inferno)))
            );
        }
        assert_eq!(
            sim.snapshot().actors[0].charge,
            ticks.min(CHARGE_TICKS) as f32 / CHARGE_TICKS as f32
        );
        let mut landed = None;
        for i in 0..60 {
            sim.step(Command::idle(Inferno, aim), None);
            if let Some(hit) = sim
                .snapshot()
                .effects
                .iter()
                .find(|e| matches!(e.kind, Hit(Inferno)) && e.age == 0.)
            {
                assert_eq!(hit.direct, Some(1));
                assert!(landed.replace((hit.radius(), i)).is_none());
            }
        }
        let actors = &sim.snapshot().actors;
        (
            100. - actors[1].hp,
            landed.unwrap(),
            actors[0].at.distance(origin),
        )
    };
    let quick = fire(1);
    let full = fire(CHARGE_TICKS);
    assert_eq!(full, fire(2 * CHARGE_TICKS));
    assert_eq!(full.0, 56.);
    assert!(quick.0 < 20. && quick.1.0 < full.1.0 && quick.1.1 > full.1.1 && quick.2 < full.2);
}

#[test]
fn crosswind_bends_the_fireball_before_its_airburst() {
    let landing = |wind| {
        let mut sim = Server::new(21);
        let target = vec2(2.4, -2.8);
        for tick in 0..100 {
            let cmd = Command {
                pressed: tick < CHARGE_TICKS,
                ..Command::idle(Inferno, target)
            };
            let gust = (wind && tick == CHARGE_TICKS - 4).then(|| cast(Push, vec2(-2.4, -2.8)));
            sim.step(cmd, gust);
            if let Some(blast) = sim
                .snapshot()
                .effects
                .iter()
                .find(|v| matches!(v.kind, Hit(Inferno)))
            {
                assert_eq!(blast.direct, None);
                return blast.a;
            }
        }
        panic!("fireball did not burst");
    };
    let still = landing(false);
    assert!(still.distance(vec2(2.4, -2.8)) < 0.001);
    let bent = landing(true);
    assert!(bent.x < still.x - 0.1 && bent.y < still.y - 0.1);
}

#[test]
fn a_charged_shot_keeps_its_power_when_reflected_and_stops_at_solid_cover() {
    for ward in [Shield, Wall, Dome] {
        let mut sim = Server::new(34);
        let origin = sim.snapshot().actors[0].at;
        let target = sim.snapshot().actors[1].at;
        for tick in 0..135 {
            let aim = if ward == Wall {
                target.lerp(origin, 0.35)
            } else {
                origin
            };
            let cmd = Command {
                pressed: tick < CHARGE_TICKS,
                ..Command::idle(Inferno, target)
            };
            sim.step(cmd, Some(cast(ward, aim)));
        }
        let actors = &sim.snapshot().actors;
        assert_eq!(actors[1].hp, 100.);
        assert_eq!(actors[0].hp, if ward == Shield { 44. } else { 100. });
    }
}

#[test]
fn sprint_dodges_the_same_shot_that_hurts_a_nearby_bystander() {
    for scene in [37, 38] {
        let mut sim = Server::new(scene);
        for _ in 0..121 {
            sim.demo_step();
        }
        let a = &sim.snapshot().actors;
        assert_eq!(a[1].hp, if scene == 37 { 44. } else { 100. });
        assert!(a[2].hp > 60. && a[2].hp < 100.);
    }
}

#[test]
fn contact_arrivals_do_not_cancel_each_other() {
    let mut sim = Server::new(LIVE);
    let a = &sim.snapshot().actors;
    let aims = [a[1].at, a[0].at + Vec2::Y * 5., a[5].at];
    for t in 1..=9 {
        sim.step(
            cast(
                Fire,
                aims[match t {
                    1 => 0,
                    2..=7 => 1,
                    _ => 2,
                }],
            ),
            None,
        );
    }
    let s = sim.snapshot();
    assert!(s.effects.iter().any(
        |e| matches!(e.kind, Ray(Fire)) && (e.b.distance(s.actors[5].at) - 2.55).abs() < 0.001
    ));
    assert!((s.actors[1].hp - (100. - 16. * DT)).abs() < 0.0001);
}

#[test]
fn walking_sprinting_and_strafing_use_the_same_rules_for_both_players() {
    for spell in [
        None,
        Some(Fire),
        Some(Chain),
        Some(Beam),
        Some(Orb),
        Some(Shield),
        Some(Inferno),
    ] {
        let mut sim = Server::new(LIVE);
        let mut cmd = Command::idle(spell.unwrap_or(Beam), Vec2::Y * 8.);
        cmd.pressed = spell.is_some();
        cmd.movement = vec2(1., 1.);
        let cmd2 = Command {
            movement: Vec2::Y,
            ..cmd
        };
        for _ in 0..20 {
            sim.step(cmd, Some(cmd2));
        }
        let walk = sim.snapshot().actors[0].locomotion.length();
        for _ in 0..16 {
            sim.step(
                Command {
                    sprint: true,
                    ..cmd
                },
                Some(Command {
                    sprint: true,
                    ..cmd2
                }),
            );
        }
        let a = &sim.snapshot().actors;
        let speed = a[0].locomotion.length();
        assert!((speed - a[1].locomotion.length()).abs() < 0.0001);
        match spell {
            None => assert!(speed > walk * 1.5 && walk > 4.),
            Some(Shield | Inferno) => assert_eq!(speed, 0.),
            _ => assert!(speed > 1. && speed < 4. && (speed - walk).abs() < 0.001),
        }
    }
}

#[test]
fn frost_affects_movement_and_healing_clears_it() {
    let mut sim = Server::new(LIVE);
    let aim = sim.snapshot().actors[1].at;
    for _ in 0..65 {
        sim.step(cast(Ice, aim), None);
    }
    let moving = Command {
        movement: Vec2::Y,
        ..Command::idle(Beam, aim)
    };
    for _ in 0..14 {
        sim.step(Command::idle(Ice, aim), Some(moving));
    }
    let p = sim.snapshot().actors[1];
    assert!(p.chill > 0. && p.chill < 1.);
    let expected = 1. - 0.46 * (p.chill + DT);
    assert!((p.speed - expected).abs() < 0.001);
    sim.step(Command::idle(Ice, aim), Some(cast(Mend, p.at)));
    assert_eq!(sim.snapshot().actors[1].chill, 0.);
    for _ in 0..10 {
        sim.step(Command::idle(Ice, aim), Some(moving));
    }
    assert_eq!(sim.snapshot().actors[1].speed, 1.);
}

#[test]
fn a_last_moment_guard_catches_vapor_and_wind_only_if_still_held() {
    for s in [Ice, Push, Link] {
        for late in [false, true] {
            let mut sim = Server::new(LIVE);
            let caster = sim.snapshot().actors[0].at;
            let target = sim.snapshot().actors[1].at;
            for t in 0..23 {
                let defending = (t >= 4) == late;
                sim.step(
                    if t == 0 {
                        cast(s, target)
                    } else {
                        Command::idle(s, target)
                    },
                    defending.then(|| cast(Shield, caster)),
                );
            }
            let state = sim.snapshot();
            let ray = state
                .effects
                .iter()
                .find(|e| matches!(e.kind, Ray(k) if k == s))
                .unwrap();
            assert_eq!(
                state.effects.iter().any(|e| matches!(e.kind, Ricochet)),
                late
            );
            if late {
                assert!(
                    (ray.b.distance(target) - bellward_effects::sim::GUARD_REACH).abs() < 0.001
                );
            }
            let p = state.actors[1];
            assert_eq!(p.chill > 0. || p.heal > 0. || p.at != target, !late);
        }
    }
}

#[test]
fn healing_clears_active_vapor_without_reapplying_frost_every_tick() {
    let mut sim = Server::new(LIVE);
    let target = sim.snapshot().actors[1].at;
    for _ in 0..20 {
        sim.step(cast(Ice, target), None);
    }
    assert!(sim.snapshot().actors[1].chill > 0.);
    sim.step(Command::idle(Ice, target), Some(cast(Mend, target)));
    for _ in 0..10 {
        sim.step(Command::idle(Ice, target), None);
        assert_eq!(sim.snapshot().actors[1].chill, 0.);
    }
}

#[test]
fn tapping_orb_cannot_bypass_its_firing_interval() {
    let mut sim = Server::new(LIVE);
    for t in 0..54 {
        let cmd = Command {
            pressed: t % 2 == 0,
            ..Command::idle(Orb, Vec2::X * 9.)
        };
        sim.step(cmd, None);
        let launched = sim
            .snapshot()
            .effects
            .iter()
            .any(|e| matches!(e.kind, OrbLaunch) && e.age == 0.);
        assert_eq!(launched, t == 0 || t == 28);
    }
}

#[test]
fn stepping_a_paused_demo_preserves_the_scripted_charge() {
    let mut demo = Range::default();
    demo.select(37);
    demo.seek(0);
    for _ in 0..121 {
        demo.cancel();
        demo.advance();
    }
    assert_eq!(demo.server.snapshot().actors[1].hp, 44.);
}

#[test]
fn raising_cover_behind_the_front_cannot_rewind_it() {
    for spell in [Ice, Push, Link] {
        let mut sim = Server::new(LIVE);
        let caster = sim.snapshot().actors[0].at;
        let target = sim.snapshot().actors[1].at;
        let mut length = 0.;
        for tick in 1..=22 {
            let late = if spell == Link { 12 } else { 10 };
            sim.step(
                cast(spell, target),
                (tick >= late).then(|| cast(Shield, caster)),
            );
            let state = sim.snapshot();
            let ray = state
                .effects
                .iter()
                .find(|e| matches!(e.kind, Ray(k) if k==spell))
                .unwrap();
            assert!(ray.a.distance(ray.b) >= length);
            length = ray.a.distance(ray.b);
            assert!(!state.effects.iter().any(|e| matches!(e.kind, Ricochet)));
        }
        let p = sim.snapshot().actors[1];
        assert!(p.chill > 0. || p.heal > 0. || p.at != target);
    }
}

#[test]
fn thaw_steam_does_not_block_a_follow_up_beam() {
    let mut sim = Server::new(LIVE);
    let target = sim.snapshot().actors[1].at;
    for _ in 0..18 {
        sim.step(cast(Ice, target), None);
    }
    for _ in 0..30 {
        sim.step(cast(Spark, target), None);
        if sim.snapshot().actors[1].hp < 100. {
            break;
        }
    }
    let before = sim.snapshot().actors[1].hp;
    assert!(
        sim.snapshot()
            .effects
            .iter()
            .any(|e| matches!(e.kind, Steam))
    );
    for _ in 0..6 {
        sim.step(cast(Beam, sim.snapshot().actors[1].at), None);
    }
    assert!(sim.snapshot().actors[1].hp < before);
}

#[test]
fn cancelling_a_charge_never_fires_a_projectile() {
    let mut game = Range::default();
    game.select(LIVE);
    game.spell = Inferno as usize;
    game.fire(true);
    for _ in 0..42 {
        game.advance();
    }
    assert!(game.server.snapshot().actors[0].charge > 0.);
    game.cancel();
    game.advance();
    assert_eq!(game.server.snapshot().actors[0].charge, 0.);
    assert!(
        !game
            .server
            .snapshot()
            .effects
            .iter()
            .any(|e| matches!(e.kind, Shot(Inferno)))
    );
}

#[test]
fn two_renderers_share_authoritative_snapshots_at_independent_cadences() {
    let mut sim = Server::new(LIVE);
    let mut reference = Server::new(LIVE);
    let mut views = [Frame::default(), Frame::default()];
    views[1].cam.yaw = 1.5;
    for t in 1..=144 {
        let a = sim.snapshot().actors[0].at;
        let b = sim.snapshot().actors[1].at;
        let left = Command {
            pressed: t <= 51 || t > 100,
            spell: if t <= 90 { Inferno } else { Fire },
            movement: Vec2::Y,
            ..Command::idle(Beam, b)
        };
        let right = Command {
            pressed: (24..55).contains(&t),
            movement: -Vec2::Y,
            sprint: t > 80,
            ..Command::idle(Beam, a)
        };
        sim.step(left, Some(right));
        reference.step(left, Some(right));
        let snapshot = sim.snapshot();
        for (view, period) in views.iter_mut().zip([2, 3]) {
            if t % period == 0 {
                view.cam.update(LIVE, snapshot);
                view.paint(snapshot);
            }
        }
        for (actual, expected) in snapshot.actors.iter().zip(&reference.snapshot().actors) {
            assert_eq!(
                (actual.at, actual.velocity, actual.hp),
                (expected.at, expected.velocity, expected.hp)
            );
        }
    }
    assert_ne!(views[0].uniforms[0], views[1].uniforms[0]);
    assert!(sim.snapshot().actors[..2].iter().all(|a| a.hp < 100.));
}

#[test]
fn live_cast_uses_the_same_aim_and_motion_at_30_and_120_hz() {
    let run = |frames: u32| {
        let mut game = Range::default();
        game.select(LIVE);
        game.rival = BOOK.len() + 1;
        game.spell = Fire as usize;
        game.cursor = vec2(0.5, 0.1);
        game.movement = Vec2::Y;
        game.fire(true);
        for _ in 0..frames {
            game.update(1. / frames as f32, 1.67);
        }
        let s = game.server.snapshot();
        assert_eq!(s.tick, 60);
        (
            s.actors[0].at,
            s.actors[0].dir,
            s.actors[1].at,
            s.actors[1].hp,
        )
    };
    assert_eq!(run(30), run(120));
}
