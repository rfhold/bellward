mod fixed;
use bellward_effects::{
    Frame, LIVE,
    sim::{Action::*, Kind::*, Spell::*, *},
};
use glam::{Vec2, vec2};

fn cast(aim: Vec2, action: Action) -> Pad {
    Pad {
        aim,
        ground: aim,
        action: Some(action),
        ..Default::default()
    }
}
fn run(server: &mut Server, input: Pad, n: usize) {
    for _ in 0..n {
        server.play_step([input, Pad::default()]);
    }
}
/// Both players wear the ring that a blink needs.
fn ringed() -> Server {
    let mut s = fixed::sandbox(35);
    s.equip(0, "P08");
    s.equip(1, "P08");
    s
}
/// The player now needs the matching item before a weapon action works.
fn armed(action: Action) -> Server {
    let mut s = ringed();
    match action {
        Sword => s.equip(0, "A01"),
        Knife => s.equip(0, "B01"),
        Axe => s.equip(0, "I01"),
        Pick => s.equip(0, "I02"),
        _ => {}
    }
    s
}
/// Hold a Push until it is full, and let go.
fn gather(server: &mut Server, aim: Vec2) -> Pad {
    run(server, cast(aim, Cast(Push)), fixed::PUSH_TICKS as usize);
    Pad {
        action: None,
        ..cast(aim, Cast(Push))
    }
}
fn target(server: &Server, j: usize) -> Vec2 {
    server.snapshot().actors[j].at
}
fn body(server: &Server, j: usize) -> &Fighter {
    &server.snapshot().play.as_ref().unwrap().fighters[j]
}
fn hp(server: &Server, j: usize) -> f32 {
    server.snapshot().actors[j].hp
}
#[test]
fn cooldown_cannot_plant_an_inactive_guard_or_charge() {
    for spell in [Shield, Inferno] {
        let mut s = fixed::sandbox(35);
        run(&mut s, cast(Vec2::X, Cast(Orb)), 4);
        let p = Pad {
            movement: Vec2::Y,
            ..cast(Vec2::X, Cast(spell))
        };
        run(&mut s, p, 15);
        assert!(target(&s, 0).y > 0.6);
        assert!(
            !s.snapshot()
                .effects
                .iter()
                .any(|v| matches!(v.kind, Ward(Shield)))
        );
        run(&mut s, p, 15);
        let at = target(&s, 0);
        assert_eq!(body(&s, 0).gesture.action, Some(Cast(spell)));
        run(&mut s, p, 6);
        assert_eq!(target(&s, 0), at);
    }
}
#[test]
fn swimming_stows_weapons_and_disables_attacks() {
    for tool in [Sword, Knife, Axe, Pick] {
        let mut s = armed(tool);
        let aim = target(&s, 5);
        run(
            &mut s,
            Pad {
                ring: Some(0),
                ground: aim - Vec2::X * 0.93,
                ..Default::default()
            },
            1,
        );
        assert!(body(&s, 0).depth > 1.04);
        run(&mut s, cast(aim, tool), 32);
        assert_eq!(hp(&s, 5), 100.);
        assert!(body(&s, 0).gesture.action.is_none());
    }
}
#[test]
fn tool_tap_uses_both_hands_through_contact() {
    for (id, tool) in [(6, Axe), (7, Pick)] {
        let mut s = armed(tool);
        let aim = target(&s, id);
        run(
            &mut s,
            Pad {
                ring: Some(0),
                ground: aim - aim.normalize() * 1.52,
                ..Default::default()
            },
            1,
        );
        run(&mut s, cast(aim, tool), 1);
        let off = cast(aim, Cast(Beam));
        run(&mut s, off, 15);
        assert_eq!(hp(&s, id), 100.);
        run(&mut s, off, 1);
        assert_eq!(hp(&s, id), 82.);
        assert_eq!(body(&s, 0).gesture.action, Some(tool));
        run(&mut s, off, 15);
        assert_eq!(body(&s, 0).gesture.action, Some(Cast(Beam)));
    }
}
#[test]
fn blink_cancels_recovery_at_the_destination() {
    let mut s = ringed();
    for i in 0..160 {
        let input = if i < 4 {
            cast(target(&s, 0), Cast(Push))
        } else {
            Pad::default()
        };
        s.play_step([Pad::default(), input]);
        if body(&s, 0).recovery > 0 {
            break;
        }
    }
    assert!(body(&s, 0).start_pose.is_some());
    let start = target(&s, 0);
    run(
        &mut s,
        Pad {
            ring: Some(0),
            ground: start + Vec2::Y * 4.,
            ..Default::default()
        },
        1,
    );
    assert!(target(&s, 0).distance(start) > 1.);
    assert!(body(&s, 0).start_pose.is_none());
    assert_eq!(body(&s, 0).recovery, 0);
}
#[test]
fn roll_has_no_tail_that_blocks_or_slides_a_planted_cast() {
    for spell in [Shield, Inferno] {
        let mut s = fixed::sandbox(35);
        let p = Pad {
            movement: Vec2::Y,
            roll: true,
            ..Default::default()
        };
        run(&mut s, p, 1);
        run(&mut s, Pad::default(), 24);
        let start = target(&s, 0);
        run(&mut s, cast(start + Vec2::X, Cast(spell)), 1);
        assert_eq!(body(&s, 0).gesture.action, Some(Cast(spell)));
        assert_eq!(target(&s, 0), start);
    }
}
#[test]
fn guard_locks_its_direction_until_switched() {
    let mut s = fixed::sandbox(35);
    let mut p = cast(Vec2::Y, Cast(Shield));
    run(&mut s, p, 4);
    p.aim = target(&s, 1);
    run(&mut s, p, 20);
    assert!(
        s.snapshot()
            .effects
            .iter()
            .any(|e| matches!(e.kind, Ward(Shield)) && e.b == Vec2::Y)
    );
    assert_eq!(hp(&s, 1), 100.);
    assert_eq!(target(&s, 0), Vec2::ZERO);
    run(&mut s, cast(p.aim, Cast(Beam)), 16);
    assert!(
        !s.snapshot()
            .effects
            .iter()
            .any(|e| matches!(e.kind, Ward(Shield)))
    );
    assert!(hp(&s, 1) < 100.);
}
#[test]
fn changing_drills_cancels_only_the_rivals_charge() {
    let mut s = fixed::sandbox(35);
    let player = cast(target(&s, 1), Cast(Beam));
    for _ in 0..35 {
        s.play_step([player, cast(Vec2::ZERO, Cast(Inferno))]);
    }
    assert!(s.snapshot().actors[1].charge > 0.5);
    s.cancel_drill();
    run(&mut s, player, 1);
    assert!(
        !s.snapshot()
            .effects
            .iter()
            .any(|e| matches!(e.kind, Shot(Inferno)))
    );
    assert!(
        s.snapshot()
            .effects
            .iter()
            .any(|e| matches!(e.kind, Ray(Beam)))
    );
}
#[test]
fn roll_ducks_swords_but_knives_reach_low() {
    for attack in [Sword, Knife] {
        let mut s = fixed::sandbox(35);
        let aim = target(&s, 1);
        let towards = Pad {
            movement: aim.normalize(),
            aim,
            ..Default::default()
        };
        run(&mut s, towards, 46);
        for tick in 0..6 {
            let a = target(&s, 0);
            s.play_step([
                Pad {
                    roll: tick == 0,
                    ..towards
                },
                cast(a, attack),
            ]);
        }
        assert!(body(&s, 0).evading());
        assert_eq!(hp(&s, 0), if attack == Knife { 86. } else { 100. });
    }
}
#[test]
fn a_rolling_target_can_evade_projectiles_and_beams_but_wind_topples_it() {
    for spell in [Beam, Orb, Push] {
        let mut s = fixed::sandbox(35);
        let aim = target(&s, 1);
        if spell == Push {
            for _ in 0..fixed::PUSH_TICKS {
                s.play_step([Pad::default(), cast(Vec2::ZERO, Cast(Push))]);
            }
        }
        for tick in 0..if spell == Orb { 30 } else { 16 } {
            let a = target(&s, 0);
            s.play_step([
                Pad {
                    roll: tick == if spell == Orb { 14 } else { 0 },
                    aim,
                    movement: aim.normalize(),
                    ..Default::default()
                },
                Pad {
                    action: (spell != Push).then_some(Cast(spell)),
                    ..cast(a, Cast(spell))
                },
            ]);
        }
        assert_eq!(hp(&s, 0), 100.);
        assert_eq!(body(&s, 0).doll.is_some(), spell == Push, "{spell:?}");
    }
}
#[test]
fn only_a_roll_before_the_bolt_gets_you_out_of_a_strike() {
    // The tick on which the roll starts, if any. The bolt falls 24 ticks after the press.
    for (start, safe) in [
        (Some(0), true),
        (Some(12), true),
        (None, false),
        (Some(28), false),
    ] {
        let mut s = fixed::sandbox(35);
        let away = -target(&s, 1).normalize();
        for tick in 0..34 {
            let a = target(&s, 0);
            s.play_step([
                Pad {
                    roll: start == Some(tick),
                    movement: if start.is_some_and(|t| tick >= t) {
                        away
                    } else {
                        Vec2::ZERO
                    },
                    ..Default::default()
                },
                cast(a, Cast(Strike)),
            ]);
        }
        assert_eq!(hp(&s, 0) == 100., safe, "{start:?}: {}", hp(&s, 0));
    }
}
#[test]
fn one_spell_has_startup_sustain_and_immediate_release() {
    let mut s = fixed::sandbox(35);
    let mut p = cast(target(&s, 1), Cast(Beam));
    run(&mut s, p, 6);
    assert!(s.snapshot().effects.is_empty());
    run(&mut s, p, 1);
    assert!(
        s.snapshot()
            .effects
            .iter()
            .any(|e| matches!(e.kind, Ray(Beam)) && e.hand == 0)
    );
    assert!(
        !s.snapshot()
            .effects
            .iter()
            .any(|e| matches!(e.kind, Ray(Ice)) && e.hand == 1)
    );
    run(&mut s, p, 60);
    assert!(hp(&s, 1) < 80.);
    p.action = Some(Cast(Ice));
    // The plasma already in the air still arrives.
    run(&mut s, p, 15);
    let h = hp(&s, 1);
    run(&mut s, p, 45);
    assert_eq!(hp(&s, 1), h);
    assert!(s.snapshot().actors[1].chill > 1.7);
    assert_eq!(
        s.snapshot()
            .effects
            .iter()
            .filter(|e| matches!(e.kind, Ray(Ice)))
            .count(),
        1
    );
    run(&mut s, Pad::default(), 1);
    assert!(
        !s.snapshot()
            .effects
            .iter()
            .any(|e| matches!(e.kind, Ray(Ice)))
    );
}
#[test]
fn healing_continues_while_held_and_stops_on_release() {
    let mut s = fixed::sandbox(35);
    let p = cast(target(&s, 2), Cast(Link));
    run(&mut s, p, 24);
    let h = hp(&s, 2);
    assert!(h > 48.);
    run(&mut s, p, 24);
    assert!(hp(&s, 2) > h + 16.);
    let h = hp(&s, 2);
    run(&mut s, Pad::default(), 18);
    assert_eq!(h, hp(&s, 2));
}
fn heal_ray(s: &Server) -> Option<Effect> {
    let fx = &s.snapshot().effects;
    fx.iter().copied().find(|v| v.kind == Ray(Link))
}
#[test]
fn held_heal_follows_one_character_while_the_aim_and_healer_wander() {
    let mut s = fixed::sandbox(35);
    let aim = target(&s, 2);
    run(&mut s, cast(aim, Cast(Link)), 24);
    assert_eq!(body(&s, 0).tether.unwrap().target, 2);
    // Aim at someone else and walk; the first character keeps healing.
    let other = target(&s, 1);
    let before = (hp(&s, 2), target(&s, 0));
    for _ in 0..40 {
        run(
            &mut s,
            Pad {
                movement: Vec2::Y,
                ..cast(other, Cast(Link))
            },
            1,
        );
        assert_eq!(heal_ray(&s).unwrap().direct, Some(2));
    }
    assert!(target(&s, 0).distance(before.1) > 0.5);
    assert!(hp(&s, 2) > before.0);
    // A new press picks a new character.
    run(&mut s, Pad::default(), 20);
    assert!(body(&s, 0).tether.is_none());
    run(&mut s, cast(other, Cast(Link)), 24);
    assert_eq!(body(&s, 0).tether.unwrap().target, 1);
}
#[test]
fn tap_survives_a_short_press_and_roll_cancels_charged_shot() {
    let mut s = fixed::sandbox(35);
    let p = cast(target(&s, 1), Cast(Orb));
    run(&mut s, p, 1);
    run(&mut s, Pad { action: None, ..p }, 26);
    assert_eq!(hp(&s, 1), 91.);
    run(&mut s, Pad::default(), 16);
    let p = cast(target(&s, 1), Cast(Inferno));
    run(&mut s, p, 20);
    assert!(s.snapshot().actors[0].charge > 0.);
    run(&mut s, Pad { roll: true, ..p }, 1);
    run(&mut s, Pad::default(), 12);
    assert!(
        !s.snapshot()
            .effects
            .iter()
            .any(|e| matches!(e.kind, Shot(Inferno) | Hit(Inferno)))
    );
    assert!(target(&s, 0).length() > 1.);
    assert!(body(&s, 0).evading());
}
#[test]
fn water_freezes_and_fire_thaws_and_conduction_reaches_swimmers() {
    let mut s = fixed::sandbox(35);
    let p = cast(target(&s, 5), Cast(Ice));
    run(&mut s, p, 26);
    assert!(body(&s, 5).frozen > 0.);
    let p = cast(target(&s, 5), Cast(Fire));
    run(&mut s, p, 21);
    assert_eq!(body(&s, 5).frozen, 0.);
    assert_eq!(body(&s, 5).wet, 0.);
    assert_eq!(
        s.snapshot()
            .play
            .as_ref()
            .unwrap()
            .cues
            .iter()
            .filter(|c| c.owner == 5 && matches!(c.kind, CueKind::Thaw))
            .count(),
        1
    );
    let p = cast(vec2(-1., -6.), Cast(Strike));
    let h = hp(&s, 5);
    run(&mut s, p, 26);
    assert!(hp(&s, 5) <= h - 18.);
}
#[test]
fn ice_locks_the_actual_pose_and_thaws_once_into_motion() {
    let mut s = ringed();
    run(
        &mut s,
        Pad {
            ring: Some(0),
            ground: vec2(0., -3.7),
            ..Default::default()
        },
        1,
    );
    let walk = Pad {
        movement: Vec2::Y,
        ..Default::default()
    };
    run(&mut s, walk, 43);
    assert!(body(&s, 0).wet > 0. && body(&s, 0).depth == 0.);
    for _ in 0..32 {
        let aim = target(&s, 0);
        s.play_step([walk, cast(aim, Cast(Ice))]);
        if body(&s, 0).frozen > 0. {
            break;
        }
    }
    let pose = |s: &Server| body(s, 0).joints(&s.snapshot().actors[0], s.snapshot().tick);
    let start = pose(&s);
    let at = target(&s, 0);
    assert!(body(&s, 0).frozen > 1. && body(&s, 0).frost_cover() < 0.25);
    run(
        &mut s,
        Pad {
            ring: Some(0),
            ground: Vec2::X * 4.,
            roll: true,
            action: Some(Cast(Fire)),
            ..walk
        },
        35,
    );
    assert_eq!(pose(&s), start);
    assert_eq!(body(&s, 0).frost_cover(), 1.);
    assert_eq!(target(&s, 0), at);
    assert_eq!(body(&s, 0).roll, 0);
    assert!(s.snapshot().effects.iter().all(|v| v.kind != Ray(Fire)));
    for _ in 0..50 {
        run(&mut s, walk, 1);
        if body(&s, 0).frozen == 0. {
            break;
        }
    }
    assert_eq!(body(&s, 0).frost_cover(), 0.);
    assert!(body(&s, 0).recovery > 0);
    assert!(
        pose(&s)
            .iter()
            .zip(start)
            .all(|(a, b)| a.distance(b) < 0.03)
    );
    run(&mut s, walk, 20);
    assert!(target(&s, 0).y > at.y + 0.3);
    assert!(body(&s, 0).start_pose.is_none());
    assert_eq!(
        s.snapshot()
            .play
            .as_ref()
            .unwrap()
            .cues
            .iter()
            .filter(|c| c.owner == 0 && matches!(c.kind, CueKind::Thaw))
            .count(),
        1
    );
}
#[test]
fn a_wet_character_cannot_keep_burning() {
    let mut s = fixed::sandbox(35);
    let fire = cast(target(&s, 5), Cast(Fire));
    run(&mut s, fire, 28);
    assert!(s.snapshot().actors[5].heat > 0.);
    assert_eq!(body(&s, 5).dampness(), 0.);
    for _ in 0..40 {
        run(&mut s, Pad::default(), 1);
        if body(&s, 5).wet > 0. {
            break;
        }
    }
    assert_eq!(body(&s, 5).dampness(), 1.);
    assert_eq!(s.snapshot().actors[5].heat, 0.);
}
#[test]
fn a_frozen_character_stays_down_until_thaw_after_wind_knockdown() {
    let mut s = ringed();
    run(
        &mut s,
        Pad {
            ring: Some(0),
            ground: vec2(0., -3.7),
            ..Default::default()
        },
        1,
    );
    run(
        &mut s,
        Pad {
            movement: Vec2::Y,
            ..Default::default()
        },
        49,
    );
    let aim = target(&s, 0);
    for _ in 0..25 {
        s.play_step([Pad::default(), cast(aim, Cast(Ice))]);
        if body(&s, 0).frozen > 0. {
            break;
        }
    }
    assert!(body(&s, 0).frozen > 1.);
    for t in 0..52 {
        let mut push = cast(aim, Cast(Push));
        push.action = push.action.filter(|_| t < 34);
        s.play_step([Pad::default(), push]);
    }
    assert!(body(&s, 0).doll.is_some());
    for _ in 0..80 {
        if body(&s, 0).frozen == 0. {
            break;
        }
        assert!(body(&s, 0).doll.is_some());
        assert!(body(&s, 0).start_pose.is_none());
        run(&mut s, Pad::default(), 1);
    }
    assert_eq!(body(&s, 0).frozen, 0.);
    run(&mut s, Pad::default(), 155);
    assert!(body(&s, 0).doll.is_none());
    assert!(body(&s, 0).start_pose.is_none());
    assert!(body(&s, 0).joints(&s.snapshot().actors[0], s.snapshot().tick)[4].y > 1.);
}
#[test]
fn wet_clothes_leave_a_world_space_trail_until_dry() {
    let mut s = ringed();
    run(
        &mut s,
        Pad {
            ring: Some(0),
            ground: vec2(0., -3.7),
            ..Default::default()
        },
        1,
    );
    let walk = Pad {
        movement: Vec2::Y,
        ..Default::default()
    };
    run(&mut s, walk, 58);
    let drops = |s: &Server| {
        s.snapshot()
            .play
            .as_ref()
            .unwrap()
            .cues
            .iter()
            .filter(|c| c.owner == 0 && matches!(c.kind, CueKind::Drip))
            .copied()
            .collect::<Vec<_>>()
    };
    let drip = drops(&s).pop().unwrap();
    assert!(drip.height > 0.1 && drip.end.is_finite());
    run(&mut s, walk, 20);
    assert!(
        drops(&s)
            .iter()
            .any(|d| d.at == drip.at && d.age == drip.age + 20)
    );
    assert!(drip.at.distance(target(&s, 0)) > 0.65);
    run(&mut s, Pad::default(), 365);
    assert_eq!(body(&s, 0).dampness(), 0.);
    assert!(drops(&s).is_empty());
}
#[test]
fn crossing_a_wall_dries_a_wet_walker_and_wind_dries_swimmers() {
    let mut s = ringed();
    run(
        &mut s,
        Pad {
            ring: Some(0),
            ground: vec2(0., -3.7),
            ..Default::default()
        },
        1,
    );
    assert!(body(&s, 0).wet > 0.);
    run(&mut s, cast(Vec2::ZERO, Cast(Wall)), 5);
    assert!(body(&s, 0).wet > 0.);
    run(
        &mut s,
        Pad {
            movement: Vec2::Y,
            ..Default::default()
        },
        85,
    );
    assert!(target(&s, 0).y > 0.);
    assert_eq!(body(&s, 0).wet, 0.);
    let mut s = ringed();
    run(&mut s, Pad::default(), 1);
    assert!(body(&s, 5).wet > 0.);
    let swimmer = target(&s, 5);
    let wind = gather(&mut s, swimmer);
    run(&mut s, wind, 24);
    assert_eq!(body(&s, 5).wet, 0.);
}
#[test]
fn wind_push_moves_a_dead_character_without_launching_them() {
    let mut s = fixed::sandbox(35);
    let beam = cast(target(&s, 2), Cast(Beam));
    run(&mut s, beam, 165);
    for _ in 0..1200 {
        run(&mut s, Pad::default(), 1);
        if body(&s, 2).doll.as_ref().unwrap().resting() {
            break;
        }
    }
    let rest = body(&s, 2).doll.as_ref().unwrap();
    assert!(rest.resting() && rest.joints[0].y < 0.32, "{rest:?}");
    let at = target(&s, 2);
    assert_eq!(hp(&s, 2), 0.);
    let wind = gather(&mut s, at);
    for _ in 0..38 {
        run(&mut s, wind, 1);
        let d = body(&s, 2).doll.as_ref().unwrap();
        assert!(d.joints[0].y < 0.38);
    }
    assert!(at.distance(target(&s, 2)) > 0.08);
}
#[test]
fn wind_knockdown_recovers_but_death_stays_down() {
    let mut s = fixed::sandbox(35);
    let aim = target(&s, 1);
    let p = gather(&mut s, aim);
    run(&mut s, p, 24);
    assert!(body(&s, 1).doll.is_some());
    run(&mut s, Pad::default(), 160);
    assert!(body(&s, 1).doll.is_none());
    let mut s = fixed::sandbox(35);
    let p = cast(target(&s, 2), Cast(Beam));
    run(&mut s, p, 165);
    assert_eq!(hp(&s, 2), 0.);
    run(&mut s, Pad::default(), 210);
    let down = body(&s, 2).doll.as_ref().unwrap();
    assert!(down.joints[2].y < 0.42);
    let mend = cast(target(&s, 2), Cast(Mend));
    run(&mut s, mend, 104);
    assert_eq!(hp(&s, 2), 0.);
    run(&mut s, Pad::default(), 1);
    let p = cast(target(&s, 2), Cast(Revive));
    run(&mut s, p, 50);
    assert_eq!(hp(&s, 2), 0.);
    run(&mut s, p, 1);
    assert_eq!(hp(&s, 2), 50.);
    assert!(body(&s, 2).doll.is_none());
    assert!(body(&s, 2).recovery > 0);
    assert!(
        s.snapshot()
            .play
            .as_ref()
            .unwrap()
            .cues
            .iter()
            .any(|c| c.owner == 2 && matches!(c.kind, CueKind::Rise(1)))
    );
    run(&mut s, p, 55);
    assert_eq!(hp(&s, 2), 50.);
}
#[test]
fn mend_heals_a_living_character_and_revive_leaves_them_alone() {
    let mut s = fixed::sandbox(35);
    let old = hp(&s, 2);
    let revive = cast(target(&s, 2), Cast(Revive));
    run(&mut s, revive, 108);
    assert_eq!(hp(&s, 2), old);
    let mend = cast(target(&s, 2), Cast(Mend));
    run(&mut s, mend, 34);
    let partial = hp(&s, 2);
    assert!(partial > old && partial < 100.);
    run(&mut s, mend, 45);
    assert!(hp(&s, 2) > partial);
}
#[test]
fn can_clear_real_obstacles_and_pass_through() {
    for (i, a) in [(6, Axe), (7, Pick), (6, Cast(Beam)), (7, Cast(Beam))] {
        let mut s = armed(a);
        let aim = target(&s, i);
        let p = Pad {
            movement: aim.normalize(),
            ..cast(aim, a)
        };
        for _ in 0..560 {
            run(&mut s, p, 1);
            if hp(&s, i) == 0. {
                break;
            }
        }
        assert_eq!(hp(&s, i), 0., "{a:?}");
        let walk = Pad {
            movement: aim.normalize(),
            aim,
            ..Default::default()
        };
        if i == 6 {
            run(&mut s, walk, 50);
            assert!(
                target(&s, 0).distance(aim) >= 0.71,
                "walked into a falling tree: {a:?}"
            );
            run(
                &mut s,
                Pad {
                    ring: Some(0),
                    ground: aim,
                    ..walk
                },
                1,
            );
            assert!(
                target(&s, 0).distance(aim) >= 0.71,
                "blinked into a falling tree: {a:?}"
            );
        }
        run(&mut s, walk, 44);
        assert!(target(&s, 0).dot(aim.normalize()) > aim.length(), "{a:?}");
    }
}
#[test]
fn channel_misses_stay_on_the_cursor_and_reacquire_without_snapping() {
    for spell in [Beam, Ice, Link, Fire] {
        let mut s = fixed::sandbox(35);
        let at = target(&s, 1);
        let off = at + at.normalize().perp() * 0.67;
        let hit = at + at.normalize().perp() * 0.24;
        for (aim, expected) in [(off, false), (hit, true), (off, false)] {
            // A held Heal follows its target; see the tether tests.
            if spell == Link && expected {
                break;
            }
            run(&mut s, cast(aim, Cast(spell)), 32);
            let ray = s
                .snapshot()
                .effects
                .iter()
                .find(|v| v.kind == Ray(spell))
                .unwrap();
            assert_eq!(ray.direct == Some(1), expected, "{spell:?}: {ray:?}");
            assert!(
                (ray.b - ray.a).normalize().distance(aim.normalize()) < 0.0001,
                "{spell:?}"
            );
            if expected {
                assert!(ray.b.distance(at) >= 0.37);
            }
        }
    }
}
#[test]
fn opposing_channels_stop_at_a_shared_contact_and_release_cleanly() {
    for (left, right) in [
        (Beam, Beam),
        (Beam, Link),
        (Link, Beam),
        (Fire, Ice),
        (Ice, Fire),
    ] {
        let mut s = fixed::sandbox(35);
        let end = target(&s, 1);
        let pads = [cast(end, Cast(left)), cast(Vec2::ZERO, Cast(right))];
        for tick in 0..46 {
            s.play_step(pads);
            if tick < 20 {
                continue;
            }
            let fx = &s.snapshot().effects;
            let meets = if [left, right].contains(&Fire) {
                Steam
            } else if left == right {
                Clash(Beam)
            } else {
                Clash(Link)
            };
            assert!(
                fx.iter()
                    .any(|v| v.kind == meets && v.a.distance(end * 0.5) < 0.03),
                "{left:?} vs {right:?} tick {tick}: {fx:?}"
            );
            for spell in [left, right] {
                let v = fx.iter().find(|v| v.kind == Ray(spell)).unwrap();
                assert!(
                    v.direct.is_none() && v.b.distance(end * 0.5) < 0.03,
                    "{v:?}"
                );
            }
            assert_eq!([hp(&s, 0), hp(&s, 1)], [100.; 2]);
            assert_eq!(
                s.snapshot().actors[0].chill + s.snapshot().actors[1].chill,
                0.
            );
        }
        run(&mut s, pads[0], 30);
        assert!(
            s.snapshot()
                .effects
                .iter()
                .any(|v| v.kind == Ray(left) && v.direct == Some(1)),
            "{left:?}"
        );
    }
}
#[test]
fn crossing_beams_can_separate_and_reflections_do_not_clash_with_the_source() {
    let mut s = fixed::sandbox(35);
    let center = vec2(2., -1.5);
    for _ in 0..32 {
        s.play_step([cast(center, Cast(Beam)); 2]);
    }
    assert!(
        s.snapshot()
            .effects
            .iter()
            .any(|v| v.kind == Clash(Beam) && v.a.distance(center) < 0.002)
    );
    run(&mut s, cast(center, Cast(Beam)), 1);
    assert!(
        !s.snapshot()
            .effects
            .iter()
            .any(|v| matches!(v.kind, Clash(_)))
    );
    assert!(
        s.snapshot()
            .effects
            .iter()
            .any(|v| v.kind == Ray(Beam) && v.a.distance(v.b) > 3.)
    );
    let mut s = fixed::sandbox(35);
    let aimed = cast(target(&s, 1), Cast(Beam));
    for _ in 0..40 {
        s.play_step([aimed, cast(Vec2::ZERO, Cast(Shield))]);
    }
    assert!(
        !s.snapshot()
            .effects
            .iter()
            .any(|v| matches!(v.kind, Clash(_)))
    );
    assert!(hp(&s, 0) < 100. && hp(&s, 1) == 100.);
}
#[test]
fn the_wind_front_can_graze_a_target_but_stops_at_a_ward() {
    for (offset, shield, hit) in [(0.55, false, true), (1.31, false, false), (0., true, false)] {
        let mut s = fixed::sandbox(35);
        let end = target(&s, 1);
        let aim = end + end.normalize().perp() * offset;
        let rival = if shield {
            cast(Vec2::ZERO, Cast(Shield))
        } else {
            Pad::default()
        };
        let push = cast(aim, Cast(Push));
        for _ in 0..fixed::PUSH_TICKS {
            s.play_step([push, rival]);
        }
        for t in 0..22 {
            s.play_step([
                Pad {
                    action: None,
                    ..push
                },
                rival,
            ]);
            if t < 8 {
                assert!(body(&s, 1).doll.is_none());
            }
        }
        assert_eq!(body(&s, 1).doll.is_some(), hit, "{offset} {shield}");
        let v = s
            .snapshot()
            .effects
            .iter()
            .find(|v| v.kind == Ray(Push))
            .unwrap();
        assert!((v.b - v.a).normalize().distance(aim.normalize()) < 0.001);
        assert_eq!(v.a.distance(v.b) < 3., shield);
    }
}
#[test]
fn a_lance_travels_straight_and_only_freezes_a_wet_target() {
    for id in [1, 5] {
        let mut s = fixed::sandbox(35);
        let aim = target(&s, id);
        let dart = cast(aim, Cast(Lance));
        run(&mut s, dart, 1);
        run(
            &mut s,
            Pad {
                action: None,
                ..dart
            },
            18,
        );
        let projectile = s
            .snapshot()
            .effects
            .iter()
            .find(|v| v.kind == Shot(Lance))
            .unwrap();
        assert!(projectile.b.distance(aim.normalize()) < 0.001);
        assert_eq!(hp(&s, id), 100.);
        run(&mut s, Pad::default(), 13);
        assert_eq!(hp(&s, id), 84.);
        assert_eq!(body(&s, id).frozen > 0., id == 5);
        assert!(s.snapshot().actors[id].chill > 0.);
        assert!(
            s.snapshot()
                .effects
                .iter()
                .any(|v| v.kind == Hit(Lance) && v.direct == Some(id))
        );
        run(&mut s, Pad::default(), 40);
        assert_eq!(hp(&s, id), 84.);
    }
}

#[test]
fn guard_returns_a_lance_while_a_wall_breaks_it() {
    for ward in [Shield, Wall] {
        let mut s = fixed::sandbox(35);
        let aim = target(&s, 1);
        let defend = cast(
            if ward == Wall { aim * 0.5 } else { Vec2::ZERO },
            Cast(ward),
        );
        let mut attack = cast(aim, Cast(Lance));
        for _ in 0..26 {
            s.play_step([attack, defend]);
            attack.action = None;
        }
        let shots = &s.snapshot().effects;
        if ward == Shield {
            assert!(
                shots
                    .iter()
                    .any(|v| v.kind == Shot(Lance) && v.owner == 1 && v.b.dot(aim) < 0.)
            );
        } else {
            assert!(
                shots
                    .iter()
                    .any(|v| v.kind == Hit(Lance) && v.direct.is_none() && v.power == 0.)
            );
        }
        assert_eq!(hp(&s, 1), 100.);
    }
}

#[test]
fn lance_extinguishes_a_burning_tree_on_contact() {
    let mut s = fixed::sandbox(35);
    let aim = target(&s, 6);
    run(&mut s, cast(aim, Cast(Fire)), 43);
    run(&mut s, Pad::default(), 14);
    assert!(s.snapshot().actors[6].heat > 0.6);
    run(&mut s, cast(aim, Cast(Lance)), 26);
    let tree = s.snapshot().actors[6];
    assert!(tree.chill > 0. && tree.heat == 0. && tree.hp > 0.);
    run(&mut s, Pad::default(), 120);
    assert_eq!(tree.hp, hp(&s, 6));
}

#[test]
fn vortex_uses_the_selected_ground_point_and_turns_targets_without_launching_them() {
    for offset in [Vec2::ZERO, vec2(-0.75, -1.)] {
        let mut s = fixed::sandbox(35);
        let start = target(&s, 1);
        let center = start + offset;
        let p = Pad {
            ground: center,
            ..cast(Vec2::Y, Cast(Vortex))
        };
        run(&mut s, p, 1);
        run(&mut s, Pad { action: None, ..p }, 31);
        let flow = s
            .snapshot()
            .effects
            .iter()
            .find(|e| e.kind == Wave(Vortex))
            .unwrap();
        assert!(flow.a.distance(center) < 0.001);
        let moved = target(&s, 1) - start;
        assert!(moved.length() > 0.1, "{moved:?}");
        if offset != Vec2::ZERO {
            assert!(moved.dot(offset) > 0. && moved.perp_dot(offset) > 0.1);
        }
        assert_eq!(target(&s, 0), Vec2::ZERO);
        assert!(body(&s, 1).doll.is_none());
        assert_eq!(hp(&s, 1), 100.);
        run(&mut s, Pad::default(), 80);
        assert!(!s.snapshot().effects.iter().any(|e| e.kind == Wave(Vortex)));
    }
}

#[test]
fn vortex_cannot_pull_through_a_ward_or_reach_beyond_eight_metres() {
    let mut s = fixed::sandbox(35);
    let end = target(&s, 1);
    for _ in 0..39 {
        s.play_step([cast(end, Cast(Vortex)), cast(Vec2::ZERO, Cast(Shield))]);
    }
    let at = s
        .snapshot()
        .effects
        .iter()
        .find(|e| e.kind == Wave(Vortex))
        .unwrap()
        .a;
    assert!(at.length() < end.length() - 1.);
    assert_eq!(target(&s, 1), end);
    run(&mut s, Pad::default(), 1);
    run(&mut s, cast(Vec2::Y * 16., Cast(Vortex)), 5);
    assert_eq!(
        s.snapshot()
            .effects
            .iter()
            .filter(|e| e.kind == Wave(Vortex))
            .count(),
        1
    );
    assert!(
        s.snapshot()
            .effects
            .iter()
            .any(|e| e.kind == Wave(Vortex) && e.a == Vec2::Y * 8.)
    );
}

#[test]
fn gust_only_hits_the_expanding_edge() {
    let mut s = ringed();
    let initial = target(&s, 1);
    run(&mut s, cast(initial, Cast(Gust)), 44);
    assert!(body(&s, 1).doll.is_none());
    run(&mut s, Pad::default(), 32);
    assert!(body(&s, 1).doll.is_some());

    let mut s = ringed();
    let jump = |x| Pad {
        ring: Some(0),
        ground: vec2(x, -0.45),
        ..Default::default()
    };
    s.play_step([cast(initial, Cast(Gust)), jump(6.2)]);
    run(&mut s, Pad::default(), 111);
    assert!(body(&s, 1).doll.is_none());
    s.stage().1.fighters[1].gear.rests = [0; 2];
    s.play_step([Pad::default(), jump(2.4)]);
    assert!(target(&s, 1).length() < 3.);
    run(&mut s, Pad::default(), 10);
    assert!(body(&s, 1).doll.is_none());
}

#[test]
fn gust_catches_a_walker_crossing_the_front_between_steps() {
    let mut s = fixed::sandbox(35);
    let initial = target(&s, 1);
    run(&mut s, cast(initial, Cast(Gust)), 1);
    run(&mut s, Pad::default(), 36);
    let walk = Pad {
        movement: -initial.normalize(),
        ..Default::default()
    };
    for _ in 0..18 {
        s.play_step([Pad::default(), walk]);
    }
    let front = s
        .snapshot()
        .effects
        .iter()
        .find(|v| v.kind == Wave(Gust))
        .unwrap()
        .radius();
    let edge = target(&s, 1).length() - s.snapshot().actors[1].radius();
    assert!(edge > front && edge - front < 4.3 * DT);
    assert!(body(&s, 1).doll.is_none());
    s.play_step([Pad::default(), walk]);
    assert!(body(&s, 1).doll.is_some());
}

#[test]
fn gust_ignores_a_blink_across_its_front_and_walking_into_a_spent_wave() {
    for blink in [true, false] {
        let mut s = ringed();
        let initial = target(&s, 1);
        s.play_step([
            cast(initial, Cast(Gust)),
            Pad {
                ring: (!blink).then_some(0),
                ground: vec2(5., -0.45),
                ..Default::default()
            },
        ]);
        run(&mut s, Pad::default(), if blink { 54 } else { 90 });
        let step = Pad {
            ring: blink.then_some(0),
            ground: vec2(1.6, -0.45),
            movement: -Vec2::X,
            ..Default::default()
        };
        for _ in 0..15 {
            s.play_step([Pad::default(), step]);
        }
        assert!(target(&s, 1).length() < 4.25);
        assert!(body(&s, 1).doll.is_none());
    }
}

#[test]
fn projectiles_hit_the_exposed_stone_after_a_cut() {
    for spell in [Lance, Orb, Spark, Inferno] {
        let mut s = fixed::sandbox(35);
        let aim = target(&s, 7);
        for _ in 0..400 {
            run(&mut s, cast(aim, Cast(Beam)), 1);
            if hp(&s, 7) < 43. {
                break;
            }
        }
        assert!((30.0..43.).contains(&hp(&s, 7)));
        run(&mut s, Pad::default(), 2);
        let p = cast(aim, Cast(spell));
        run(&mut s, p, 1);
        run(
            &mut s,
            Pad { action: None, ..p },
            if spell == Inferno { 18 } else { 32 },
        );
        let hit = s
            .snapshot()
            .effects
            .iter()
            .find(|e| e.kind == Hit(spell) && e.direct == Some(7))
            .unwrap_or_else(|| panic!("{spell:?} missed cut stone: {:?}", s.snapshot().effects));
        let front = (aim - hit.a).dot(aim.normalize());
        assert!(front < 0.75 && hit.height > 0., "{spell:?} {front}");
    }
}

#[test]
fn close_projectiles_surface_on_the_same_cut_as_distant_ones() {
    for spell in [Lance, Orb, Spark, Inferno] {
        let impact = |close| {
            let mut s = fixed::sandbox(35);
            let at = target(&s, 7);
            let beam = cast(at, Cast(Beam));
            for _ in 0..200 {
                run(&mut s, beam, 1);
                if hp(&s, 7) < 76. {
                    break;
                }
            }
            assert!((66.0..76.).contains(&hp(&s, 7)));
            let approach = Pad {
                movement: if close { at.normalize() } else { Vec2::ZERO },
                ..Default::default()
            };
            run(&mut s, approach, 45);
            if close {
                assert!(target(&s, 0).distance(at) < 1.3);
            }
            let p = cast(at, Cast(spell));
            run(&mut s, p, 1);
            run(
                &mut s,
                Pad { action: None, ..p },
                if spell == Inferno { 19 } else { 33 },
            );
            let hit = s
                .snapshot()
                .effects
                .iter()
                .find(|v| v.kind == Hit(spell) && v.direct == Some(7))
                .unwrap();
            hit.a
        };
        assert!(impact(true).distance(impact(false)) < 0.001, "{spell:?}");
    }
}

#[test]
fn a_beam_follows_the_sliced_face_into_the_rock() {
    for spell in [Beam] {
        let mut s = fixed::sandbox(35);
        let aim = target(&s, 7);
        let mut depths = Vec::new();
        for _ in 0..560 {
            run(&mut s, cast(aim, Cast(spell)), 1);
            if let Some(v) = s
                .snapshot()
                .effects
                .iter()
                .find(|v| v.kind == Ray(spell) && v.direct == Some(7))
            {
                let depth = v.b.dot(aim.normalize()) - aim.length();
                if depths.last().is_none_or(|d| depth > *d + 0.1) {
                    depths.push(depth);
                }
            }
            if hp(&s, 7) == 0. {
                break;
            }
        }
        assert_eq!(depths.len(), 4, "{spell:?} {depths:?}");
        assert!(depths[0] < -0.85 && depths[3] > 0.2, "{spell:?} {depths:?}");
        assert_eq!(hp(&s, 7), 0.);
    }
}
#[test]
fn only_a_channel_that_reaches_the_character_wraps_their_pose() {
    let mut frame = Frame::default();
    let mut light = |s: &Server, id: usize| {
        frame.cam.update(LIVE, s.snapshot());
        frame.paint(s.snapshot());
        frame.character_light[id][3]
    };
    for spell in [Beam, Ice, Link] {
        let mut s = fixed::sandbox(35);
        let at = target(&s, 1);
        let hit = cast(at, Cast(spell));
        run(&mut s, cast(at + Vec2::Y, Cast(spell)), 33);
        assert_eq!(light(&s, 1), 0., "{spell:?} lit a miss");
        run(&mut s, hit, 16);
        let intensity = light(&s, 1);
        assert!(intensity > 0.5, "{spell:?} made no contact");
        assert_eq!(light(&s, 0), 0.);
        run(&mut s, Pad::default(), 6);
        assert!(light(&s, 1) > 0. && light(&s, 1) <= intensity);
        // What is still in the air arrives before the light goes out.
        run(&mut s, Pad::default(), 24);
        assert_eq!(light(&s, 1), 0.);

        let mut s = fixed::sandbox(35);
        for _ in 0..24 {
            s.play_step([hit, cast(Vec2::ZERO, Cast(Shield))]);
        }
        assert_eq!(light(&s, 1), 0., "{spell:?} lit a shielded character");
        assert_eq!(light(&s, 0) > 0., spell == Beam);
    }
}
#[test]
fn sustained_damage_counts_up_on_one_hitsplat_then_expires() {
    let mut s = fixed::sandbox(35);
    let aim = target(&s, 1);
    let hits = |s: &Server| {
        s.snapshot()
            .play
            .as_ref()
            .unwrap()
            .cues
            .iter()
            .copied()
            .filter(|v| matches!(v.kind, CueKind::Hit) && v.owner == 1)
            .collect::<Vec<_>>()
    };
    let mut shown = 0.;
    let mut age = 0;
    for _ in 0..55 {
        run(&mut s, cast(aim, Cast(Beam)), 1);
        if hp(&s, 1) == 100. {
            continue;
        }
        let badges = hits(&s);
        assert_eq!(badges.len(), 1);
        let cue = badges[0];
        assert!((cue.amount - (100. - hp(&s, 1))).abs() < 0.001);
        assert!(cue.shown >= shown && cue.shown <= cue.amount);
        assert_eq!(cue.impact_age, age);
        assert_eq!(cue.elapsed, age);
        age += 1;
        shown = cue.shown;
    }
    run(&mut s, Pad::default(), 10);
    assert!(shown > 0.);
    assert_eq!(hits(&s)[0].shown, hits(&s)[0].amount);
    run(&mut s, Pad::default(), 50);
    assert!(hits(&s).is_empty());
}
#[test]
fn hitsplat_interpolates_a_heavy_hit_and_reacts_to_the_next_one() {
    let mut s = fixed::sandbox(35);
    let orb = cast(target(&s, 1), Cast(Orb));
    let hit = |s: &Server| {
        s.snapshot()
            .play
            .as_ref()
            .unwrap()
            .cues
            .iter()
            .find(|c| matches!(c.kind, CueKind::Hit) && c.owner == 1)
            .copied()
    };
    for _ in 0..34 {
        run(&mut s, orb, 1);
        if hit(&s).is_some() {
            break;
        }
    }
    let initial = hit(&s).unwrap();
    assert!(initial.shown < initial.amount);
    run(&mut s, orb, 1);
    let next = hit(&s).unwrap();
    assert!(next.shown > initial.shown && next.shown < next.amount);
    for _ in 0..46 {
        run(&mut s, orb, 1);
        if hit(&s).unwrap().amount > initial.amount {
            break;
        }
    }
    let second = hit(&s).unwrap();
    assert!(second.amount > initial.amount && second.shown >= initial.amount);
    assert_eq!(second.impact_age, 0);
    run(&mut s, Pad::default(), 16);
    let settled = hit(&s).unwrap();
    assert_eq!(settled.shown, settled.amount);
}
#[test]
fn stable_native_geometry_with_all_casts_and_ragdolls() {
    let mut frame = Frame::default();
    for (i, spell) in BOOK.into_iter().chain([Lance, Vortex]).enumerate() {
        let mut s = fixed::sandbox(i as u32);
        let mut p = cast(target(&s, 1), Cast(spell));
        for t in 0..100 {
            if t == 52 {
                p.action = None
            }
            run(&mut s, p, 1);
            if ![6, 18, 51, 57, 72, 95].contains(&t) {
                continue;
            }
            frame.cam.update(LIVE, s.snapshot());
            frame.paint(s.snapshot());
            assert!(!frame.solid.is_empty());
            assert!(
                frame.solid.iter().chain(&frame.fx).all(|v| v
                    .position
                    .iter()
                    .chain(&v.ink)
                    .chain(&v.color)
                    .all(|x| x.is_finite())),
                "{spell:?} tick {t}"
            );
        }
    }
}
