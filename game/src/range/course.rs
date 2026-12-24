//! One movement script for captures: `move/course`, `move/rolls`, `move/rock`, `move/rules` and `move/slow`.
//! It gives the same inputs to any version of the game.
use bellward_effects::{
    Range,
    sim::{Action::Cast, Body, Pad, Spell::Spark},
};
use bevy::math::Vec2;

/// Name, ticks, direction, sprint key, roll key on the first tick.
type Leg = (&'static str, u32, [f32; 2], bool, bool);
const COURSE: [Leg; 17] = [
    ("rest", 20, [0., 0.], false, false),
    ("walk", 45, [1., 0.], false, false),
    ("turn around", 45, [-1., 0.], false, false),
    ("circle", 90, [0., 0.], false, false),
    ("stop", 25, [0., 0.], false, false),
    ("sprint", 45, [1., 0.], true, false),
    ("sprint back", 45, [-1., 0.], true, false),
    ("stop", 30, [0., 0.], false, false),
    ("tap standing", 6, [0., 0.], true, false),
    ("after tap", 34, [0., 0.], false, false),
    ("walk", 25, [1., 0.], false, false),
    ("tap walking", 6, [1., 0.], true, false),
    ("walk on", 35, [1., 0.], false, false),
    ("rest", 25, [0., 0.], false, false),
    ("walk", 20, [0., 1.], false, false),
    ("turn aside", 25, [1., 0.], false, false),
    ("rest", 25, [0., 0.], false, false),
];
const ROLLS: [Leg; 11] = [
    ("rest", 10, [0., 0.], false, false),
    ("sprint", 26, [1., 0.], true, false),
    ("roll sprinting", 26, [1., 0.], true, true),
    ("sprint on", 30, [1., 0.], true, false),
    ("rest", 25, [0., 0.], false, false),
    ("roll standing", 26, [0., 0.], false, true),
    ("rest", 25, [0., 0.], false, false),
    ("walk", 24, [-1., 0.], false, false),
    ("roll walking", 26, [-1., 0.], false, true),
    ("walk on", 30, [-1., 0.], false, false),
    ("rest", 25, [0., 0.], false, false),
];
const SLOW: [Leg; 9] = [
    ("rest", 6, [0., 0.], false, false),
    ("tap standing", 6, [0., 0.], true, false),
    ("after tap", 26, [0., 0.], false, false),
    ("walk", 14, [1., 0.], false, false),
    ("roll walking", 26, [1., 0.], false, true),
    ("walk on", 24, [1., 0.], false, false),
    ("turn around", 24, [-1., 0.], false, false),
    ("roll standing", 26, [0., 0.], false, true),
    ("rest", 16, [0., 0.], false, false),
];
fn legs(name: &str) -> &'static [Leg] {
    match name {
        "slow" => &SLOW,
        "rolls" => &ROLLS,
        _ => &COURSE,
    }
}
/// Walk, turn, sprint, dash, roll, a roll out of a slow cast, and a sprint until the bar is empty.
fn rules(t: u32) -> Option<Pad> {
    let mut p = Pad::default();
    p.movement = match t {
        20..60 | 105..150 | 190..260 | 330..350 => Vec2::X,
        60..105 | 150..165 => Vec2::NEG_X,
        420..960 => Vec2::from_angle((t - 420) as f32 * 0.045),
        _ => Vec2::ZERO,
    };
    p.sprint = matches!(t, 105..150 | 210..216 | 420..790 | 800..960);
    p.roll = matches!(t, 240 | 330);
    if matches!(t, 290..330 | 338..342) {
        (p.action, p.power) = (Some(Cast(Spark)), 2);
    }
    (t < 980).then_some(p)
}
/// The leg at a tick, and the input it gives.
pub fn input(name: &str, t: u32) -> Option<(&'static str, Pad)> {
    if name == "rules" {
        return rules(t).map(|pad| ("rules", pad));
    }
    if name == "rock" {
        let movement = if t < 90 { Vec2::X } else { Vec2::ZERO };
        return Some((
            "rock",
            Pad {
                movement,
                ..Pad::default()
            },
        ));
    }
    let mut at = 0;
    for &(leg, len, way, sprint, roll) in legs(name) {
        if t < at + len {
            let mut movement = Vec2::from(way);
            if leg == "circle" {
                movement = Vec2::from_angle((t - at) as f32 * 0.07 + 3.1);
            }
            let roll = roll && t == at;
            return Some((
                leg,
                Pad {
                    movement,
                    sprint,
                    roll,
                    ..Pad::default()
                },
            ));
        }
        at += len;
    }
    None
}
/// The player alone on open ground, and a rock for `rock`.
pub fn place(g: &mut Range, name: &str) {
    let (actors, play) = g.server.stage();
    actors.truncate(8);
    play.items.clear();
    for (i, a) in actors.iter_mut().enumerate() {
        a.at = Vec2::new(-18., i as f32 * 2. - 14.);
    }
    actors[0].at = Vec2::new(-2., 14.);
    if name == "rules" {
        play.fighters[0].endless = false;
    }
    if name == "rock" {
        let rock = actors.iter_mut().find(|a| a.kind == Body::Rock).unwrap();
        rock.at = Vec2::new(0.6, 14.35);
    }
}
pub fn scene(g: &mut Range, name: &str, t: u32) -> bool {
    let Some(name) = name.strip_prefix("move/") else {
        return false;
    };
    if t == 0 {
        place(g, name);
    }
    let (_, mut pad) = input(name, t).unwrap_or_default();
    pad.aim = g.server.snapshot().actors[0].at + Vec2::new(4.5, 1.6);
    pad.ground = pad.aim;
    let away = Pad {
        aim: Vec2::new(-30., 0.),
        ..Pad::default()
    };
    g.server.play_step([pad, away]);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grounds::Session;
    use bellward_effects::sim::{Kind::Ray, Spell::*};

    /// How far the drawn picture moves in a frame against the time that frame lasts.
    /// Camera, body and the start of a held beam, and an item on the ground against the camera.
    #[test]
    fn drawn_steps_match_frame_times() {
        for (name, times) in [
            ("50", vec![1. / 50.]),
            ("60", vec![1. / 60.]),
            ("75", vec![1. / 75.]),
            ("144", vec![1. / 144.]),
            ("165", vec![1. / 165.]),
            ("uneven", vec![0.009, 0.021, 0.0125, 0.03, 0.0166, 0.007]),
        ] {
            for (what, action) in [("walk", None), ("beam", Some(Beam)), ("fire", Some(Fire))] {
                let mut g = Range::default();
                let mut s = Session::default();
                s.reset(&mut g);
                g.server.endless(0, true);
                place(&mut g, "course");
                // The rows of items lie to the south of the start.
                let play = g.server.stage().1;
                play.items = bellward_effects::sim::items::layout();
                g.server.stage().0[0].at = Vec2::new(-5., 8.);
                g.playing = true;
                g.cursor = Vec2::new(0.7, 0.1);
                s.hold(Pad {
                    movement: Vec2::X,
                    action: action.map(Cast),
                    ..Pad::default()
                });
                let mut worst = [0f32; 4];
                let mut last = [0f32; 4];
                let mut time = 0.;
                for i in 0.. {
                    let dt = times[i % times.len()];
                    s.draw(&mut g, dt, 1.6);
                    time += dt;
                    let v = g.view();
                    let camera = g.frame.cam.center.x;
                    let at = v.actors[0].at.x;
                    let ray = v
                        .effects
                        .iter()
                        .find(|e| action.is_some_and(|a| e.kind == Ray(a)));
                    assert!(time < 0.7 || ray.is_some() == action.is_some());
                    let start = ray.map_or(at, |e| e.a.x);
                    let item = v.play.as_ref().unwrap().items[0].at.x - camera;
                    let now = [camera, at, start, -item];
                    if time > 0.7 {
                        let pace = v.actors[0].locomotion.x;
                        for ((w, a), b) in worst.iter_mut().zip(now).zip(last) {
                            *w = w.max(((a - b) / (pace * dt) - 1.).abs());
                        }
                    }
                    last = now;
                    if time > 2.2 {
                        break;
                    }
                }
                assert!(worst.iter().all(|w| *w < 0.03), "{name} {what}: {worst:?}");
            }
        }
    }
}
