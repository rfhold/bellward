//! Held streams against the numbers measured in the game before streams had their own path.
mod fixed;
use bellward_effects::sim::{Action::*, Spell::*, *};
use glam::Vec2;

fn field(at: Vec2) -> Server {
    let mut s = fixed::grounds(35);
    let (actors, play) = s.stage();
    actors.truncate(6);
    play.items.clear();
    for (i, a) in actors.iter_mut().enumerate() {
        a.at = Vec2::new(16., 10. + i as f32);
        a.hp = 100.;
    }
    actors[0].at = Vec2::new(-0.6, 0.6);
    actors[1].at = Vec2::new(-0.6, 0.6) + at;
    s
}
fn hold(spell: Spell, power: u8, aim: Vec2) -> Pad {
    let aim = Vec2::new(-0.6, 0.6) + aim;
    Pad {
        aim,
        ground: aim,
        action: Some(Cast(spell)),
        power,
        ..Default::default()
    }
}
/// Health lost and chill gained in the second after the first, on a body that stays in place.
fn held(spell: Spell, power: u8, at: Vec2, aim: Vec2) -> (f32, f32) {
    let mut s = field(at);
    let mut before = 0.;
    for t in 0..120 {
        if t == 60 {
            before = s.snapshot().actors[1].hp;
        }
        s.play_step([hold(spell, power, aim), Pad::default()]);
    }
    let a = &s.snapshot().actors[1];
    (before - a.hp, a.chill)
}
fn reach(spell: Spell, power: u8) -> f32 {
    let mut far = 0.;
    for i in 20..300 {
        let d = i as f32 * 0.05;
        let (hp, chill) = held(spell, power, Vec2::X * d, Vec2::X * 8.);
        if hp > 0.5 || chill > 0.1 {
            far = d;
        }
    }
    far
}
#[test]
fn held_still_keeps_the_old_damage_and_reach() {
    // Health lost per second at powers 1 to 3, chill, and the furthest body centre reached.
    let old = [
        (Beam, [22., 35.2, 52.8], [0.; 3], 13.05),
        (Ice, [0.; 3], [1.8, 2.88, 4.32], 10.),
        (Fire, [16., 25.6, 38.4], [0.; 3], 9.9),
    ];
    for (spell, damage, chill, far) in old {
        for power in 1..=3 {
            let n = usize::from(power) - 1;
            for d in [2., 5., 8.] {
                let (hp, cold) = held(spell, power, Vec2::X * d, Vec2::X * 8.);
                assert!(
                    (hp - damage[n]).abs() < 0.5,
                    "{spell:?} {power} at {d}: {hp}"
                );
                assert!(
                    (cold - chill[n]).abs() < 0.01,
                    "{spell:?} {power} at {d}: {cold}"
                );
            }
            let now = reach(spell, power);
            println!("{spell:?} {power} reach {now:.2}, was {far}");
            assert!((now - far).abs() < 0.11, "{spell:?} {power} reach {now}");
        }
    }
}
/// Hold, sweep half a turn in 21 ticks, hold on, then let go.
fn script(t: u32) -> Vec2 {
    let turn = std::f32::consts::PI * (t.clamp(50, 71) - 50) as f32 / 21.;
    Vec2::from_angle(turn) * 8.
}
#[test]
fn a_sweep_hurts_only_while_it_touches() {
    for (spell, rate) in [(Beam, 22.), (Fire, 16.)] {
        let mut s = field(Vec2::Y * 4.);
        let mut ticks = 0;
        for t in 0..120 {
            let before = s.snapshot().actors[1].hp;
            s.play_step([hold(spell, 1, script(t)), Pad::default()]);
            ticks += u32::from(s.snapshot().actors[1].hp < before);
        }
        let lost = 100. - s.snapshot().actors[1].hp;
        println!("{spell:?} sweep: {ticks} ticks, {lost:.2} health");
        assert!(
            (1..=9).contains(&ticks),
            "{spell:?} touched for {ticks} ticks"
        );
        assert!(lost <= rate * ticks as f32 / 60. + 0.01, "{spell:?} {lost}");
    }
}
#[test]
fn two_runs_of_the_same_input_give_the_same_state() {
    for spell in [Beam, Ice, Fire] {
        let run = || {
            let mut s = field(Vec2::new(1., 4.));
            let mut log = String::new();
            for t in 0..170 {
                let mut p = hold(spell, 3, script(t));
                p.action = p.action.filter(|_| t < 100);
                let rival = hold(Beam, 1, Vec2::new(-3., 2.));
                s.play_step([p, rival]);
                log += &format!("{:?}{:?}", s.snapshot().actors, s.snapshot().effects);
            }
            log
        };
        assert!(run() == run(), "{spell:?}");
    }
}
