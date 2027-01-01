use super::*;

#[test]
fn ground_search_keeps_floor_and_tie_order_after_changes() {
    let mut play = Play::default();
    let at = vec2(4., -4.);
    let loose = |at, lift| Loose {
        thing: Thing::new(items::index("Z04").unwrap()),
        at,
        lift,
    };
    play.items.push(loose(at, 4.));
    play.items.push(loose(at + Vec2::X, 0.));
    play.items.push(loose(at - Vec2::X, 0.));
    play.land.lay(true, at + Vec2::Y, 0.);
    play.land.lay(false, at - Vec2::Y, 0.);
    assert_eq!(play.reachable(at, 4.), Some(Find::Item(0)));
    assert_eq!(play.within_reach(at), Some(Find::Item(1)));
    play.items.remove(1);
    assert_eq!(play.within_reach(at), Some(Find::Item(1)));
    play.items[1].at.x += 30.;
    assert_eq!(play.within_reach(at), Some(Find::Chunk(0)));
    play.land.pick(0);
    assert_eq!(play.within_reach(at), Some(Find::Chunk(0)));
    assert!(!play.land.drops[0].wood);
    play.land.drops[0].at.x += 30.;
    assert_eq!(play.within_reach(at), None);
    play.items.push(loose(at, 0.));
    assert_eq!(play.within_reach(at), Some(Find::Item(2)));
    play.items.clear();
    play.items.push(loose(vec2(-1e-8, 0.), 0.));
    let edge = Vec2::X * items::PICKUP_REACH;
    assert_eq!(play.within_reach(edge), Some(Find::Item(0)));
}

fn heal(aim: Vec2) -> Pad {
    Pad {
        aim,
        ground: aim,
        action: Some(Action::Cast(Link)),
        ..Default::default()
    }
}
fn run(s: &mut Server, pad: Pad, n: usize) {
    for _ in 0..n {
        s.play_step([pad, Pad::default()]);
    }
}
fn tether(s: &Server) -> Option<Tether> {
    s.state.play.as_ref().unwrap().fighters[0].tether
}
fn heal_ray(s: &Server) -> Option<Effect> {
    let fx = &s.state.effects;
    fx.iter().copied().find(|v| v.kind == Ray(Link))
}

#[test]
fn held_heal_passes_other_characters_but_not_solid_things() {
    let mut s = Server::sandbox(35);
    let aim = s.state.actors[2].at;
    run(&mut s, heal(aim), 24);
    let state = &mut s.state;
    let between = state.actors[0].at.lerp(aim, 0.5);
    state.actors[1].at = between;
    run(&mut s, heal(aim), 4);
    assert_eq!(heal_ray(&s).unwrap().direct, Some(2));
    // The same obstruction as a post stops the healing, then the lock.
    s.state.actors[1].kind = Body::Post;
    run(&mut s, heal(aim), 10);
    assert_ne!(heal_ray(&s).unwrap().direct, Some(2));
    assert!(tether(&s).is_some());
    run(&mut s, heal(aim), 16);
    assert!(tether(&s).is_none());
}
#[test]
fn held_heal_lets_go_when_interrupted_or_the_target_falls_or_leaves() {
    for case in 0..3 {
        let mut s = Server::sandbox(35);
        let aim = s.state.actors[2].at;
        let held = heal(aim);
        run(&mut s, held, 24);
        let away = heal(-aim);
        match case {
            0 => run(&mut s, Pad { roll: true, ..away }, 2),
            1 => {
                s.state.actors[2].hp = 0.;
                run(&mut s, away, 1)
            }
            _ => {
                s.state.actors[2].at = aim.normalize() * 20.;
                run(&mut s, away, 22)
            }
        }
        assert_ne!(tether(&s).map(|t| t.target), Some(2), "case {case}");
    }
}

const FORMS: [Spell; 21] = [
    Beam, Orb, Nova, Fire, Spark, Inferno, Chain, Strike, Burst, Shield, Wall, Dome, Link, Revive,
    Mend, Push, Vortex, Gust, Ice, Lance, Flash,
];
/// Cast at character 1, standing at `at`, with everyone and everything else far away.
/// Returns the change in health and the top speed or chill it causes.
fn trial(spell: Spell, power: u8, at: Vec2, down: bool) -> [f32; 2] {
    let mut s = Server::sandbox(35);
    for (i, a) in s.state.actors.iter_mut().enumerate().skip(1) {
        a.at = vec2(-20., 20.) - vec2(0., i as f32 * 0.6);
        if a.kind != Body::Person {
            a.hp = 0.;
        }
    }
    let heals = matches!(spell, Link | Mend);
    let target = &mut s.state.actors[1];
    target.at = at;
    target.hp = if down {
        0.
    } else if heals {
        1.
    } else {
        1000.
    };
    let start = target.hp;
    let aim = if matches!(spell, Strike | Vortex | Inferno) {
        vec2(4., 0.)
    } else {
        vec2(10., 0.)
    };
    let held = Action::Cast(spell).channel();
    let mut strongest = 0_f32;
    let mut last = at;
    // Slower casts and gathered winds act later.
    let late = match spell {
        Push => Numbers::default().holding.push,
        _ => Numbers::default()
            .cast_ticks(spell, power)
            .saturating_sub(7),
    };
    for t in 0..75 + late {
        let on = match spell {
            Push => t < late,
            _ if held => t < 60,
            _ => t == 0,
        };
        let pad = Pad {
            aim,
            ground: aim,
            power,
            action: on.then_some(Action::Cast(spell)),
            ..Default::default()
        };
        s.play_step([pad, Pad::default()]);
        let a = &s.state.actors[1];
        let doll = s.state.play.as_ref().unwrap().fighters[1].doll.is_some();
        strongest = strongest.max(match spell {
            Ice | Flash => a.chill,
            // Launch speed: how far a ragdoll then tumbles is not repeatable enough.
            _ => a.at.distance(last) / DT + if doll { 0.01 } else { 0. },
        });
        last = a.at;
    }
    [(s.state.actors[1].hp - start).abs(), strongest]
}
/// How far from the line, centre or caster the form still takes effect.
fn reach(spell: Spell, power: u8) -> f32 {
    let radial = matches!(spell, Nova | Burst | Mend | Revive | Gust | Flash);
    // Casts leave from one hand, so a line needs both sides measured.
    let side = |sign: f32| {
        let mut best = 0.;
        let wide = radial || matches!(spell, Strike | Vortex | Inferno);
        let step = if wide { 0.05 } else { 0.02 };
        // Far enough to see the edge of a Nova with three runes.
        for i in 1..if radial { 240 } else { 150 } {
            let d = i as f32 * step;
            let at = if radial {
                vec2(0.7 + d, 0.)
            } else if matches!(spell, Strike | Vortex | Inferno) {
                vec2(4., d * sign)
            } else {
                vec2(3., d * sign)
            };
            let [health, push] = trial(spell, power, at, spell == Revive);
            // A fallen character always moves, so only its health counts.
            if health > 0.0001 || spell != Revive && push > 0.0001 {
                best = if radial { 0.7 + d } else { d };
            }
        }
        best
    };
    if radial {
        side(1.)
    } else {
        side(1.) + side(-1.)
    }
}
#[test]
fn strong_shots_leave_the_hand_past_bodies_beside_the_caster() {
    for spell in [Spark, Inferno, Orb, Lance] {
        for power in 1..=3 {
            for beside in [vec2(0., 1.35), vec2(-1., 0.9), vec2(0.4, -1.4)] {
                let mut s = Server::sandbox(35);
                for (i, a) in s.state.actors.iter_mut().enumerate().skip(1) {
                    a.at = vec2(-20., 20.) - vec2(0., i as f32 * 0.6);
                }
                s.state.actors[1].at = beside;
                let mut far = 0_f32;
                for t in 0..120 {
                    let pad = Pad {
                        aim: vec2(10., 0.),
                        ground: vec2(10., 0.),
                        power,
                        action: (t == 0).then_some(Action::Cast(spell)),
                        ..Default::default()
                    };
                    s.play_step([pad, Pad::default()]);
                    for v in s.state.effects.iter().filter(|v| v.kind == Shot(spell)) {
                        far = far.max(v.flight);
                    }
                }
                assert!(far > 5., "{spell:?} {power} {beside}: {far}");
            }
        }
    }
}
#[test]
fn strong_rays_open_up_past_bodies_beside_the_caster() {
    for spell in [Beam, Ice, Push] {
        for power in 1..=3 {
            for beside in [vec2(0., 1.35), vec2(-1., 0.9), vec2(0.2, -1.4)] {
                let mut s = Server::sandbox(35);
                for (i, a) in s.state.actors.iter_mut().enumerate().skip(1) {
                    a.at = vec2(-20., 20.) - vec2(0., i as f32 * 0.6);
                }
                s.state.actors[1].at = beside;
                let pad = Pad {
                    aim: vec2(10., 0.),
                    ground: vec2(10., 0.),
                    power,
                    action: Some(Action::Cast(spell)),
                    ..Default::default()
                };
                run(&mut s, pad, 30);
                let a = s.state.actors[1];
                let moved = a.at.distance(beside);
                assert!(
                    a.hp == 100. && a.chill == 0. && moved < 0.01,
                    "{spell:?} {power} {beside}: {a:?}"
                );
            }
        }
    }
}
#[test]
fn raising_a_ward_leaves_trees_standing() {
    for spell in [Shield, Wall, Dome] {
        for power in 1..=3 {
            let mut s = Server::sandbox(35);
            let tree = s
                .state
                .actors
                .iter()
                .position(|a| a.kind == Body::Post)
                .unwrap();
            // Put the ward's edge through the trunk.
            let edge = match spell {
                Shield => GUARD_REACH * size(power),
                Dome => 2.55 * size(power),
                _ => 4.,
            };
            s.state.actors[tree].at = s.state.actors[0].at + Vec2::X * edge;
            let ground = s.state.actors[tree].at;
            let pad = Pad {
                aim: ground,
                ground,
                power,
                action: Some(Action::Cast(spell)),
                ..Default::default()
            };
            let mut raised = false;
            for _ in 0..90 {
                s.play_step([pad, Pad::default()]);
                raised |= s.state.effects.iter().any(|v| v.kind == Ward(spell));
            }
            assert!(raised);
            assert_eq!(s.state.actors[tree].hp, 100., "{spell:?} {power}");
        }
    }
}
#[test]
fn breath_burns_beyond_an_ordinary_flame() {
    let burn = |spell| {
        let mut s = Server::sandbox(35);
        let aim = s.state.actors[1].at;
        let dir = (aim - s.state.actors[0].at).normalize();
        s.state.actors[2].at = aim + dir.perp() * 1.5 - dir * 0.4;
        let start = [1, 2].map(|i| s.state.actors[i].hp);
        run(
            &mut s,
            Pad {
                aim,
                ground: aim,
                action: Some(Action::Cast(spell)),
                ..Default::default()
            },
            66,
        );
        [0, 1].map(|i| start[i] - s.state.actors[i + 1].hp)
    };
    let fire = burn(Fire);
    let breath = burn(Breath);
    assert!(fire[0] > 0. && breath[0] > fire[0], "{fire:?} {breath:?}");
    assert!(fire[1] == 0. && breath[1] > 0., "{fire:?} {breath:?}");
}
#[test]
fn a_burning_body_remembers_the_power_of_its_fire() {
    for spell in [Fire, Breath, Spark, Inferno] {
        for power in 1..=3 {
            let mut s = Server::sandbox(35);
            let aim = s.state.actors[1].at;
            let mut seen = false;
            for t in 0..140 {
                let pad = Pad {
                    aim,
                    ground: aim,
                    power,
                    action: (t < 20).then_some(Action::Cast(spell)),
                    ..Default::default()
                };
                s.play_step([pad, Pad::default()]);
                let a = &s.state.actors[1];
                seen |= a.heat > 0.;
                assert_eq!(a.heat_power, if a.heat > 0. { power } else { 0 });
            }
            assert!(seen && s.state.actors[1].heat == 0., "{spell:?} {power}");
        }
    }
}
#[test]
fn stacked_runes_strengthen_and_widen_every_form() {
    for spell in FORMS {
        if matches!(spell, Shield | Wall | Dome) {
            let ward = [1, 2, 3].map(|power| {
                let mut s = Server::sandbox(35);
                let pad = Pad {
                    aim: vec2(3., 0.),
                    ground: vec2(3., 0.),
                    power,
                    action: Some(Action::Cast(spell)),
                    ..Default::default()
                };
                run(&mut s, pad, 6);
                let mut fx = s.state.effects.iter();
                *fx.find(|v| v.kind == Ward(spell)).unwrap()
            });
            for i in 0..3 {
                assert!((ward[i].radius() / ward[0].radius() - SIZE[i]).abs() < 0.001);
                if spell != Shield {
                    assert!((ward[i].life / ward[0].life - [1., 1.6, 2.4][i]).abs() < 0.001);
                }
            }
            continue;
        }
        let near = if spell == Strike {
            vec2(4., 0.)
        } else if matches!(spell, Vortex | Inferno) {
            vec2(4., 0.6)
        } else {
            vec2(3., 0.)
        };
        let effect = [1, 2, 3].map(|p| trial(spell, p, near, spell == Revive));
        let reach = [1, 2, 3].map(|p| reach(spell, p));
        println!("{spell:?} {effect:?} {reach:?}");
        let value = |i: usize| match spell {
            Push | Vortex | Gust | Ice | Flash => effect[i][1],
            _ => effect[i][0],
        };
        assert!(value(1) > value(0) * 1.1, "{spell:?} {effect:?}");
        assert!(value(2) > value(1) * 1.05, "{spell:?} {effect:?}");
        for i in 1..3 {
            let ratio = reach[i] / reach[0];
            assert!((ratio / SIZE[i] - 1.).abs() < 0.13, "{spell:?} {reach:?}");
        }
    }
}
#[test]
fn a_strong_guard_returns_shots_with_its_own_power() {
    let mut s = Server::sandbox(35);
    let aim = s.state.actors[1].at;
    for t in 0..30 {
        let shot = Pad {
            aim,
            action: (t == 2).then_some(Action::Cast(Orb)),
            ..Default::default()
        };
        let guard = Pad {
            action: Some(Action::Cast(Shield)),
            power: 3,
            ..Default::default()
        };
        s.play_step([shot, guard]);
    }
    let hp = s.state.actors[0].hp;
    assert!((hp - (100. - 9. * 2.4)).abs() < 0.01, "{hp}");
}
/// Player at the origin facing character 1, `gap` away, with nothing else near.
fn duel(gap: f32, gear: &[&str]) -> Server {
    let mut s = Server::sandbox(35);
    for (i, a) in s.state.actors.iter_mut().enumerate().skip(1) {
        a.at = vec2(-20., 20.) - vec2(0., i as f32 * 0.6);
    }
    s.state.actors[1].at = Vec2::X * gap;
    s.state.play.as_mut().unwrap().fighters[1].gear = Gear::default();
    for id in gear {
        s.equip(0, id);
    }
    s
}
fn act(action: Action) -> Pad {
    Pad {
        aim: Vec2::X * 5.,
        ground: Vec2::X * 5.,
        action: Some(action),
        ..Default::default()
    }
}
fn hurt(s: &Server) -> f32 {
    100. - s.state.actors[1].hp
}
fn fighter(s: &Server) -> &Fighter {
    &s.state.play.as_ref().unwrap().fighters[0]
}

#[test]
fn bow_draw_sets_speed_and_damage_and_arrows_hit_characters() {
    let mut last = (0., 0.);
    for hold in [14, 24, 60] {
        let mut s = duel(5., &["C01", "D01"]);
        run(&mut s, act(Action::Bow), hold);
        assert!(s.state.play.as_ref().unwrap().arrows.is_empty());
        let draw = fighter(&s).draw;
        run(
            &mut s,
            Pad {
                action: None,
                ..act(Action::Bow)
            },
            1,
        );
        let speed = s.state.play.as_ref().unwrap().arrows[0].velocity.length();
        assert_eq!(fighter(&s).draw, 0.);
        run(&mut s, Pad::default(), 60);
        assert!(speed > last.0 && hurt(&s) > last.1, "{hold} {draw} {speed}");
        last = (speed, hurt(&s));
    }
    assert!((last.1 - 28.).abs() < 0.01);
    // Better bows and heads hit harder; armor softens it a little.
    let shot = |gear: &[&str], armor: &[&str]| {
        let mut s = duel(5., gear);
        for id in armor {
            s.equip(1, id);
        }
        run(&mut s, act(Action::Bow), 60);
        run(
            &mut s,
            Pad {
                action: None,
                ..act(Action::Bow)
            },
            60,
        );
        hurt(&s)
    };
    assert!(shot(&["C03", "D05"], &[]) > last.1 * 1.5);
    let armored = shot(&["C01", "D01"], &["J05", "K05", "L05"]);
    assert!(armored < last.1 && armored > last.1 * 0.66);
}
#[test]
fn arrows_meet_wards_and_ground_on_their_own_floor() {
    use crate::terrain::cave;
    let shot = |at, floor| {
        let mut s = duel(-9., &["C01", "D01"]);
        let p = &mut s.state.actors[0];
        (p.at, p.lift) = (at, floor);
        let play = s.state.play.as_mut().unwrap();
        play.land.solid = Some(&WORLD);
        arrow::loose(play, 0, p, at + Vec2::X * 6., 1.3, 1.);
        s
    };
    // A ward stops only what flies on its own floor, also above and in the gorge.
    let gorge = cave::GATE + vec2(-2., 8.);
    for (at, floors) in [
        (cave::HALL, [0., cave::FLOOR]),
        (gorge, [cave::FLOOR - cave::DROP, 0.]),
    ] {
        for (floor, ward) in floors.into_iter().flat_map(|f| floors.map(|w| (f, w))) {
            let mut s = shot(at, floor);
            s.state
                .effects
                .push(Effect::new(Ward(Shield), 1, at + Vec2::X * 3., -Vec2::X, 1.).on(ward));
            for _ in 0..6 {
                s.fly();
            }
            let play = s.state.play.as_ref().unwrap();
            assert_eq!(play.arrows[0].spent, floor == ward, "{floor} {ward}");
            assert_eq!(play.blows.len(), usize::from(floor == ward));
        }
    }
    let (bridge, low) = (cave::GATE, cave::FLOOR - cave::DROP);
    for (at, floor, wet) in [
        (cave::HALL, cave::FLOOR, false),
        (cave::POOL, cave::FLOOR, true),
        (bridge, cave::FLOOR, false),
        (bridge + Vec2::X, low, false),
        (bridge + Vec2::Y * 7., low, false),
        (bridge - Vec2::Y * 9., low, true),
    ] {
        let mut s = shot(at, floor);
        let arrow = &mut s.state.play.as_mut().unwrap().arrows[0];
        arrow.velocity = -Vec3::Y * 12.;
        for _ in 0..30 {
            s.fly();
        }
        let play = s.state.play.as_ref().unwrap();
        assert_eq!(play.arrows.is_empty(), wet);
        let splashes: Vec<_> = play
            .cues
            .iter()
            .filter(|c| matches!(c.kind, CueKind::Splash))
            .map(|c| c.lift)
            .collect();
        if wet {
            assert_eq!(splashes, [floor]);
        } else {
            assert!(splashes.is_empty());
            assert_eq!(play.arrows[0].rest, Some(arrow::Rest::Ground));
            assert_eq!(play.arrows[0].at.y, floor + 0.02);
        }
    }
    let mut s = shot(cave::HALL, cave::FLOOR);
    s.state.play.as_mut().unwrap().arrows[0].velocity = Vec3::Y * 24.;
    for _ in 0..12 {
        s.fly();
    }
    let arrow = s.state.play.as_ref().unwrap().arrows[0];
    assert!(arrow.rest.is_some() && arrow.at.y < 0.);
}

#[test]
fn a_high_cave_arrow_only_meets_the_ward_below() {
    use crate::terrain::cave;
    for ward in [0., cave::FLOOR] {
        let mut s = duel(-9., &["C01", "D01"]);
        let p = &mut s.state.actors[0];
        (p.at, p.lift) = (cave::HALL, cave::FLOOR);
        let play = s.state.play.as_mut().unwrap();
        play.land.solid = Some(&WORLD);
        arrow::loose(play, 0, p, cave::HALL + Vec2::X * 16., 1., 0.);
        s.state
            .effects
            .push(Effect::new(Ward(Wall), 1, cave::HALL + Vec2::X * 5.3, Vec2::X, 1.).on(ward));
        for _ in 0..23 {
            s.fly();
        }
        let a = s.state.play.as_ref().unwrap().arrows[0];
        assert!((-0.5..cave::CEILING).contains(&a.at.y) && !a.spent, "{a:?}");
        s.fly();
        let play = s.state.play.as_ref().unwrap();
        assert_eq!(play.arrows[0].spent, ward == cave::FLOOR, "{ward}");
        assert_eq!(play.blows.len(), usize::from(ward == cave::FLOOR));
    }
}

#[test]
fn wards_only_light_the_visible_floor() {
    use crate::{draw::Frame, terrain::cave};
    let mut s = duel(-9., &[]);
    s.state.play.as_mut().unwrap().land.solid = Some(&WORLD);
    s.state.actors[0].at = cave::HALL;
    for floor in [cave::FLOOR, 0.] {
        s.state.actors[0].lift = floor;
        let mut paint = |cast: Effect, heights: &[f32]| {
            s.state.effects = heights.iter().map(|&y| cast.on(y)).collect();
            let mut frame = Frame::default();
            frame.cam.follow(&s.state);
            frame.cam.update(crate::LIVE, &s.state);
            frame.world.wide = true;
            frame.enter(&s.state);
            frame.magic(&s.state);
            frame.level(0.);
            let (fx, lights) = frame.mark();
            (fx, lights, frame.solid.len())
        };
        for cast in [
            Effect::new(Ward(Wall), 1, cave::HALL, Vec2::X, 1.),
            Effect::new(BeamTail, 1, cave::HALL, cave::HALL + Vec2::X * 3., 0.68),
        ] {
            let empty = paint(cast, &[]);
            let seen = paint(cast, &[floor]);
            assert!(seen.1 > empty.1);
            if matches!(cast.kind, Ward(_)) {
                assert!(seen.0 > empty.0);
            }
            assert_eq!(paint(cast, &[cave::FLOOR - floor]), empty, "{cast:?}");
            assert_eq!(paint(cast, &[cave::FLOOR, 0.]), seen);
            assert_eq!(paint(cast, &[0., cave::FLOOR]), seen);
        }
    }
}

#[test]
fn arrows_fall_and_stick_in_ground_trees_and_rocks() {
    for (kind, x) in [(None, 0.), (Some(Body::Post), 5.), (Some(Body::Rock), 5.)] {
        let mut s = duel(-9., &["C01", "D02"]);
        let id = 6;
        if let Some(kind) = kind {
            s.state.actors[id].kind = kind;
            s.state.actors[id].at = Vec2::X * x;
        }
        run(&mut s, act(Action::Bow), 60);
        run(
            &mut s,
            Pad {
                action: None,
                ..act(Action::Bow)
            },
            1,
        );
        let rise = |s: &Server| s.state.play.as_ref().unwrap().arrows[0].velocity.y;
        let first = rise(&s);
        run(&mut s, Pad::default(), 6);
        assert!(rise(&s) < first - 0.9);
        run(&mut s, Pad::default(), 90);
        let arrow = s.state.play.as_ref().unwrap().arrows[0];
        match kind {
            None => {
                assert_eq!(arrow.rest, Some(arrow::Rest::Ground));
                assert!(arrow.at.y < 0.05 && arrow.at.x > 5., "{arrow:?}");
            }
            Some(_) => {
                assert_eq!(arrow.rest, Some(arrow::Rest::Body(id)));
                // The trunk is thinner than the circle characters walk around.
                let r = if kind == Some(Body::Post) { 0.27 } else { 0.91 };
                assert!((x - arrow.at.x - r).abs() < 0.12, "{arrow:?}");
            }
        }
        run(&mut s, Pad::default(), 30);
        assert_eq!(s.state.play.as_ref().unwrap().arrows[0].at, arrow.at);
    }
}
#[test]
fn no_arrow_vanishes_in_flight_and_the_oldest_that_lie_go_first() {
    let mut s = duel(5., &["C01", "D01"]);
    run(&mut s, act(Action::Bow), 24);
    run(&mut s, Pad::default(), 1);
    let one = s.state.play.as_ref().unwrap().arrows[0];
    let many = |rest, n: usize| {
        (0..n).map(move |i| Arrow {
            at: Vec3::new(-10., 15. + i as f32 * 0.01, 10.),
            velocity: Vec3::Y,
            damage: i as f32,
            rest,
            ..one
        })
    };
    let arrows = &mut s.state.play.as_mut().unwrap().arrows;
    *arrows = (many(None, 900).chain(many(Some(arrow::Rest::Ground), 900))).collect();
    run(&mut s, Pad::default(), 1);
    let arrows = &s.state.play.as_ref().unwrap().arrows;
    let (lie, fly): (Vec<&Arrow>, Vec<&Arrow>) = arrows.iter().partition(|a| a.rest.is_some());
    assert_eq!(fly.len(), 900);
    let lie: Vec<_> = lie.iter().map(|a| a.damage as usize).collect();
    assert_eq!(lie, Vec::from_iter(500..900));
}
#[test]
fn roll_swap_knockdown_and_missing_arrows_cancel_a_draw() {
    let idle = Pad::default();
    for case in 0..4 {
        let mut s = duel(5., if case == 3 { &["C01"] } else { &["C01", "D01"] });
        let hold = act(Action::Bow);
        run(&mut s, hold, 30);
        assert_eq!(fighter(&s).draw > 0., case != 3);
        match case {
            0 => run(&mut s, Pad { roll: true, ..hold }, 1),
            1 => {
                let item = Loose {
                    thing: Thing::new(0),
                    at: Vec2::ZERO,
                    lift: 0.,
                };
                s.state.play.as_mut().unwrap().items.push(item);
                run(
                    &mut s,
                    Pad {
                        pickup: true,
                        ..hold
                    },
                    1,
                );
            }
            2 => {
                s.state.play.as_mut().unwrap().fighters[0].impulse = Vec3::X * 200.;
                run(&mut s, hold, 1);
            }
            _ => {}
        }
        run(&mut s, idle, 30);
        assert_eq!(fighter(&s).draw, 0.);
        assert!(s.state.play.as_ref().unwrap().arrows.is_empty(), "{case}");
        assert_eq!(hurt(&s), 0.);
    }
}
#[test]
fn knives_alternate_thrust_and_slash_in_either_hand() {
    for (gear, off, lead) in [
        (&["B01"][..], false, 1),
        (&["A01", "B01"][..], true, 0),
        (&["B01", "B01"][..], false, 1),
        (&["B01", "B01"][..], true, 0),
    ] {
        let mut s = duel(1.3, gear);
        let stab = Pad {
            off,
            ..act(Action::Knife)
        };
        run(&mut s, stab, 4);
        assert_eq!(hurt(&s), 14.);
        assert_eq!(
            (fighter(&s).gesture.lead(), fighter(&s).gesture.step),
            (lead, 0)
        );
        s.state.actors[1].at = Vec2::X * 1.2;
        run(&mut s, stab, 11);
        assert_eq!(hurt(&s), 28.);
        assert_eq!(
            (fighter(&s).gesture.lead(), fighter(&s).gesture.step),
            (lead, 1)
        );
        run(&mut s, stab, 9);
        assert_eq!(fighter(&s).gesture.step, 0);
    }
}
#[test]
fn melee_follows_the_equipped_item_and_its_tier() {
    for (gear, action, damage) in [
        (&[][..], Action::Punch, 5.),
        (&["A01"][..], Action::Sword, 24.),
        (&["A05"][..], Action::Sword, 24. * 1.6),
        (&["A06"][..], Action::Sword, 24. * 1.6 * 1.1),
        (&["A07"][..], Action::Axe, 19. * 1.6 * 1.1),
        (&["A08"][..], Action::Axe, 19. * 1.6 * 1.1),
        (&["E01"][..], Action::Staff, 18.),
        (&["F01"][..], Action::Wand, 8.),
        (&["I01"][..], Action::Axe, 19.),
    ] {
        let mut s = duel(1.2, gear);
        assert_eq!(fighter(&s).gear.action(0), Some(action));
        run(&mut s, act(action), 1);
        run(&mut s, Pad::default(), 24);
        assert!((hurt(&s) - damage).abs() < 0.001, "{action:?} {}", hurt(&s));
        // The simulation refuses a weapon nobody holds.
        let mut s = duel(1.2, &[]);
        run(&mut s, act(action), 24);
        assert_eq!(hurt(&s) > 0., action == Action::Punch);
    }
}
#[test]
fn a_shield_blocks_the_front_only() {
    for facing in [Vec2::NEG_X, Vec2::X] {
        for attack in [Action::Sword, Action::Bow, Action::Cast(Orb)] {
            let bow = attack == Action::Bow;
            let gear: &[&str] = if bow { &["C01", "D01"] } else { &["A01"] };
            let mut s = duel(if bow { 5. } else { 1.4 }, gear);
            s.equip(1, "H02");
            let mut guard = act(Action::Block);
            guard.aim = s.state.actors[1].at + facing * 5.;
            for t in 0..90 {
                let on = t > 6 && if bow { t < 50 } else { t < 10 };
                let mut pad = act(attack);
                pad.action = on.then_some(attack);
                s.play_step([pad, guard]);
            }
            let full = match attack {
                Action::Cast(_) => 9.,
                Action::Sword => 24.,
                _ => hurt(&s).max(20.),
            };
            let expected = match (facing == Vec2::NEG_X, attack) {
                (true, Action::Cast(_)) => full * (1. - 0.5),
                (true, _) => 0.,
                _ => full,
            };
            assert!((hurt(&s) - expected).abs() < 0.01, "{attack:?} {facing}");
        }
    }
}
#[test]
fn every_item_can_be_reached_and_taken_on_any_seed() {
    for seed in [0, 7, 35, 36, 99, 1234] {
        let s = Server::sandbox(seed);
        let play = s.state.play.as_ref().unwrap();
        // The seal of the watch lies nowhere either.
        let placed = items::ITEMS.len() - 1 - items::RELICS.len() - 1 - 29;
        assert_eq!(play.items.len(), placed);
        assert!(play.items.iter().all(|l| {
            l.info().id != items::THREEFOLD
                && l.info().kind != items::Kind::Relic
                && !l.info().rare()
        }));
        assert!(fighter(&s).gear == Gear::default());
        for l in &play.items {
            assert!(
                items::clear(l.at, 0., &play.land, &s.state.actors),
                "{seed} {l:?}"
            );
            // Standing room at the item itself, clear of trunks and stone.
            assert!(
                s.state
                    .actors
                    .iter()
                    .skip(1)
                    .all(|a| { a.at.distance(l.at) >= a.radius() + s.state.actors[0].radius() })
            );
        }
    }
    let mut s = Server::sandbox(35);
    for (n, l) in items::layout().into_iter().enumerate() {
        let gear = &mut s.state.play.as_mut().unwrap().fighters[0].gear;
        gear.pack.clear();
        gear.belt = [None; 7];
        s.state.actors[0].at = l.at;
        run(
            &mut s,
            Pad {
                pickup: true,
                ..Default::default()
            },
            1,
        );
        let play = s.state.play.as_ref().unwrap();
        let gear = &play.fighters[0].gear;
        let worn = gear.worn.contains(&Some(l.item));
        let bound = gear.book.iter().any(|p| p.item == l.item);
        let got = gear.count(l.item) == l.count;
        let hung = gear.belt.contains(&Some(l.item));
        assert!(worn || bound || got || hung, "{n} {l:?}");
        for (i, a) in play.items.iter().enumerate() {
            assert!(
                play.items[..i]
                    .iter()
                    .all(|b| b.at.distance(a.at) >= items::ITEM_GAP)
            );
        }
    }
}
#[test]
fn swaps_drops_and_potions() {
    let mut s = duel(9., &["A01", "H01"]);
    let ground = |s: &Server, id: &str| {
        let item = items::index(id).unwrap();
        let play = s.state.play.as_ref().unwrap();
        play.items.iter().filter(|l| l.item == item).count()
    };
    s.state.play.as_mut().unwrap().items.clear();
    let bow = Loose {
        thing: Thing::new(items::index("C02").unwrap()),
        at: Vec2::X * 0.5,
        lift: 0.,
    };
    s.state.play.as_mut().unwrap().items.push(bow.clone());
    run(
        &mut s,
        Pad {
            pickup: true,
            ..Default::default()
        },
        1,
    );
    assert!(fighter(&s).gear.two_handed() && fighter(&s).reaching > 0);
    assert_eq!(fighter(&s).notice.unwrap().item, bow.item);
    assert_eq!(
        [ground(&s, "A01"), ground(&s, "H01"), ground(&s, "C02")],
        [1, 1, 0]
    );
    run(
        &mut s,
        Pad {
            drop: true,
            ..Default::default()
        },
        1,
    );
    assert_eq!(fighter(&s).gear, Gear::default());
    assert_eq!(ground(&s, "C02"), 1);

    for id in ["T01", "T02"] {
        s.equip(0, id);
    }
    s.state.actors[0].hp = 30.;
    s.state.play.as_mut().unwrap().fighters[0].stamina = 5.;
    let sip = Pad {
        quaff: true,
        ..Default::default()
    };
    run(&mut s, sip, 1);
    assert_eq!(s.state.actors[0].hp, 30. + 45.);
    assert_eq!(fighter(&s).haste, 0);
    run(&mut s, sip, 1);
    assert!(fighter(&s).haste > 0 && fighter(&s).stamina == 100.);
    assert!(fighter(&s).gear.pack.is_empty());
    run(&mut s, sip, 1);
    assert_eq!(s.state.actors[0].hp, 30. + 45.);
}

#[test]
fn an_antidote_stops_poison_and_is_spared_when_well() {
    use crate::sim::ails::Bout;
    let mut s = duel(9., &["T01", "T04", "T04"]);
    let item = items::index("T04").unwrap();
    s.state.actors[0].hp = 70.;
    s.stage().1.fighters[0]
        .ails
        .give(Ail::Poison, Bout::new(240, 1, Action::Knife, 8.));
    run(
        &mut s,
        Pad {
            quaff: true,
            ..Default::default()
        },
        1,
    );
    assert!(!fighter(&s).ails.has(Ail::Poison));
    run(
        &mut s,
        Pad {
            pick: Some(items::Pick::Drink(item)),
            ..Default::default()
        },
        1,
    );
    run(&mut s, Pad::default(), 120);
    assert_eq!(fighter(&s).gear.count(item), 1);
    assert_eq!(s.state.actors[0].hp, 70.);
}
#[test]
fn the_drink_key_takes_the_potion_that_helps() {
    let s = duel(9., &[]);
    let n = s.snapshot().balance();
    let next = |pack: &[&str], hp: f32, stamina: f32, endurance: u32| {
        let mut f = Fighter {
            stamina,
            endurance,
            ..Default::default()
        };
        for id in pack {
            f.gear.equip(items::index(id).unwrap());
        }
        let item = f.next_potion(hp, &n)?;
        Some(items::ITEMS[usize::from(item)].id)
    };
    let all = ["T01", "T02", "T03"];
    assert_eq!(next(&all, 60., 10., 0), Some("T01"));
    assert_eq!(next(&all, 100., 49., 0), Some("T02"));
    assert_eq!(next(&all, 100., 50., 0), Some("T03"));
    // One at work is enough, unless somebody chooses it.
    assert_eq!(next(&all, 100., 100., 9), Some("T02"));
    assert_eq!(next(&["T03"], 100., 100., 9), None);
    assert_eq!(next(&["T03"], 60., 10., 0), Some("T03"));
    assert_eq!(next(&["T02"], 60., 100., 0), Some("T02"));
    assert_eq!(next(&["T01"], 100., 10., 0), None);

    let mut s = duel(9., &["T03", "T03"]);
    let chosen = Pad {
        pick: Some(items::Pick::Drink(items::index("T03").unwrap())),
        ..Default::default()
    };
    run(&mut s, chosen, 1);
    run(&mut s, Pad::default(), 600);
    assert_eq!(fighter(&s).endurance, n.potions.endurance - 600);
    // The time starts again and does not add up.
    run(&mut s, chosen, 1);
    assert_eq!(fighter(&s).endurance, n.potions.endurance);
    assert!(fighter(&s).gear.pack.is_empty());
}
#[test]
fn chosen_items_are_dropped_or_drunk() {
    use items::{CHEST, FEET, MAIN, Pick};
    let index = |id: &str| items::index(id).unwrap();
    let mut s = duel(9., &["C01", "D01", "K03", "R01", "R01", "T01", "T02"]);
    s.state.play.as_mut().unwrap().items.clear();
    let pick = |s: &mut Server, pick| {
        let pad = Pad {
            pick: Some(pick),
            ..Default::default()
        };
        run(s, pad, 1);
        let play = s.state.play.as_ref().unwrap();
        play.items.iter().map(|l| l.item).collect::<Vec<_>>()
    };
    assert_eq!(pick(&mut s, Pick::DropWorn(CHEST)), [index("K03")]);
    assert!(fighter(&s).gear.item(CHEST).is_none());
    assert_eq!(fighter(&s).notice.unwrap().item, index("K03"));
    // An empty or unknown slot does nothing.
    assert_eq!(pick(&mut s, Pick::DropWorn(FEET)).len(), 1);
    assert_eq!(pick(&mut s, Pick::DropWorn(99)).len(), 1);
    // A two-handed item leaves both hands, from either slot.
    assert_eq!(pick(&mut s, Pick::DropWorn(items::OFF))[1], index("C01"));
    assert!(fighter(&s).gear.worn[MAIN].is_none());
    assert_eq!(pick(&mut s, Pick::DropPack(0))[2], index("R01"));
    assert_eq!(fighter(&s).gear.count(index("R01")), 1);
    assert_eq!(pick(&mut s, Pick::DropPack(99)).len(), 3);
    // Health potions are kept at full health. Only potions can be drunk.
    for id in ["T01", "R01", "D01"] {
        pick(&mut s, Pick::Drink(index(id)));
    }
    assert_eq!(fighter(&s).gear.pack.len(), 3);
    s.state.actors[0].hp = 30.;
    pick(&mut s, Pick::Drink(index("T02")));
    assert!(fighter(&s).haste > 0 && s.state.actors[0].hp == 30.);
    pick(&mut s, Pick::Drink(index("T01")));
    assert_eq!(s.state.actors[0].hp, 30. + 45.);
    assert_eq!(fighter(&s).gear.pack, [Thing::new(index("R01"))]);
}
#[test]
fn only_the_worn_blink_ring_blinks_from_its_own_slot() {
    let press = |s: &mut Server, ring| {
        let from = s.state.actors[0].at;
        let pad = Pad {
            ring: Some(ring),
            ground: from + Vec2::Y * 3.,
            ..Default::default()
        };
        run(s, pad, 1);
        s.state.actors[0].at.distance(from) > 1.
    };
    for (rings, works) in [
        (&[] as &[&str], [false, false]),
        (&["P01", "P02"], [false, false]),
        (&["P08"], [true, false]),
        (&["P08", "P01"], [true, false]),
        (&["P01", "P08"], [false, true]),
    ] {
        for (ring, works) in works.into_iter().enumerate() {
            let mut s = duel(9., rings);
            assert_eq!(press(&mut s, ring), works, "{rings:?} {ring}");
            assert_eq!(
                fighter(&s).blink_cd,
                if works { rules::BLINK_TICKS } else { 0 }
            );
        }
        assert!(!press(&mut duel(9., rings), 2));
    }
    // Changing slots does not refresh a ring.
    let mut s = duel(9., &["P08"]);
    assert!(press(&mut s, 0));
    let arrange = |s: &mut Server, pick| {
        let pad = Pad {
            pick: Some(pick),
            ..Default::default()
        };
        run(s, pad, 1);
    };
    arrange(&mut s, items::Pick::Stow(items::RING));
    s.equip(0, "P01");
    arrange(&mut s, items::Pick::Wear(0));
    assert_eq!(fighter(&s).gear.item(items::RING2).unwrap().id, "P08");
    assert!(!press(&mut s, 1));
    run(&mut s, Pad::default(), rules::BLINK_TICKS as usize - 5);
    assert!(!press(&mut s, 1));
    assert!(press(&mut s, 1));
}

#[test]
fn a_rise_carries_the_power_of_its_revive() {
    for power in 1..=3 {
        let mut s = duel(1.5, &[]);
        s.state.actors[1].hp = 0.;
        let mut seen = vec![];
        for t in 0..90 {
            let mut pad = act(Action::Cast(Revive));
            pad.action = pad.action.filter(|_| t == 0);
            pad.power = power;
            s.play_step([pad, Pad::default()]);
            let play = s.state.play.as_ref().unwrap();
            seen.extend(play.cues.iter().filter_map(|c| match c.kind {
                CueKind::Rise(n) if c.age == 0 => Some((c.owner, n)),
                _ => None,
            }));
            if !seen.is_empty() {
                let a = &s.state.actors[1];
                assert_eq!((a.heal_power, a.heal_start), (power, s.state.tick));
                break;
            }
        }
        assert_eq!(seen, [(1, power)]);
    }
}
#[test]
fn heals_record_power_and_start_until_the_glow_fades() {
    let glow = |s: &Server, id: usize| {
        let a = &s.state.actors[id];
        (a.heal > 0., a.heal_power, a.heal_start)
    };
    for spell in [Link, Mend] {
        let mut s = duel(1.5, &[]);
        s.state.actors[1].hp = 1.;
        let mut start = 0;
        let mut held = 0;
        for t in 0..100 {
            let mut pad = act(Action::Cast(spell));
            pad.action = pad.action.filter(|_| spell == Link || t == 0);
            pad.power = 2;
            s.play_step([pad, Pad::default()]);
            let (on, power, since) = glow(&s, 1);
            if on {
                if start == 0 {
                    start = s.state.tick;
                }
                held += 1;
                assert_eq!((power, since), (2, start), "{spell:?} {t}");
            }
        }
        assert!(start > 0 && held > 45, "{spell:?} {held}");
        run(&mut s, Pad::default(), 120);
        assert_eq!(glow(&s, 1), (false, 0, start));
        // A heal after the glow has gone starts again, with its own power.
        let mut pad = act(Action::Cast(spell));
        pad.power = 3;
        for _ in 0..60 {
            s.play_step([pad, Pad::default()]);
            if glow(&s, 1).0 {
                break;
            }
        }
        assert_eq!(glow(&s, 1), (true, 3, s.state.tick), "{spell:?}");
    }

    let mut s = duel(9., &["T01", "T01"]);
    s.state.actors[0].hp = 5.;
    let sip = Pad {
        quaff: true,
        ..Default::default()
    };
    run(&mut s, sip, 1);
    let start = s.state.tick;
    assert_eq!(glow(&s, 0), (true, 1, start));
    run(&mut s, Pad::default(), 10);
    run(&mut s, sip, 1);
    assert_eq!(glow(&s, 0), (true, 1, start));
    assert_eq!(s.state.actors[0].hp, 5. + 2. * 45.);
    run(&mut s, Pad::default(), 40);
    assert_eq!(glow(&s, 0), (false, 0, start));
}
