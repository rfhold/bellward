//! Animals in the window. `--as stag` lets the player be one, on the small field with `--bots 1v1`.
//!
//! Capture scenes: `beast/stag/run` plays one kind on the small field with a human beside it. What
//! it does is `stand`, `eat`, `walk`, `run`, `leap`, `strike`, `hurt`, `fall`, `rise`, `dead`, `frozen`,
//! `burn` or `drops`. `left`, `right`, `space`, `1`, `2` and `3` hold that key for a while, and
//! `scatter` lets the human push it when it is dead. `beast/skeleton/left/C01+D01` puts things into
//! its hands. `herd/-46/64` puts the player among the animals of the world and lets them live.
//! `herd/-46/64/run` runs east there, and `/hit` throws fire at the nearest one.
use super::*;
use crate::grounds::Session;
use bellward_effects::sim::{Action, Beast, Body, Button, Pad, Spell, WORLD, items};

/// The animal after `--as`. Ends the program if there is none of that name.
pub fn wish() -> Option<Beast> {
    let args: Vec<_> = std::env::args().collect();
    let i = args.iter().position(|a| a == "--as")?;
    let kind = args.get(i + 1).and_then(|name| Beast::named(name));
    let why = if kind.is_none() {
        let all: Vec<_> = Beast::ALL.iter().map(|b| b.name()).collect();
        format!("--as needs one of: {}", all.join(", "))
    } else if args.iter().any(|a| a == "--world") {
        // The character of the player would lose what it has on.
        "--as is for a trial and does not go with a saved world".into()
    } else {
        return kind;
    };
    eprintln!("{why}");
    std::process::exit(2);
}

pub fn scene(session: &mut Session, g: &mut Range, name: &str, t: u32) -> bool {
    if let Some(spec) = name.strip_prefix("beast/") {
        alone(session, g, spec, t);
        return true;
    }
    if let Some(spec) = name.strip_prefix("herd/") {
        among(g, spec, t);
        return true;
    }
    false
}
fn alone(session: &mut Session, g: &mut Range, spec: &str, t: u32) {
    let mut parts = spec.split('/');
    let kind = Beast::named(parts.next().unwrap()).expect("no such animal");
    let act = parts.next().unwrap_or("stand");
    let holds = parts.next();
    let wide = kind.model().radius + 0.75;
    if t == 0 {
        session.animal = Some(kind);
        session.reset(g);
        session.animal = None;
        let (actors, play) = g.server.stage();
        let at = Vec2::new(-1., 1.2);
        play.items.clear();
        for a in actors.iter_mut().filter(|a| a.kind.rooted()) {
            if a.at.distance(at) < 5. {
                (a.kind, a.hp) = (Body::Gone, 0.);
            }
        }
        (actors[0].at, actors[0].dir) = (at, Vec2::new(0.8, 0.6));
        (actors[1].at, actors[1].dir) = (at + Vec2::new(-0.35 - wide, -0.35), Vec2::new(0.6, 0.8));
        for (i, a) in actors[2..6].iter_mut().enumerate() {
            a.at = Vec2::new(-9. + i as f32 * 2., -8.);
        }
        let arms = holds.map(|ids| (0, ids));
        for (id, ids) in arms
            .into_iter()
            .chain((act == "scatter").then_some((1, "G04")))
        {
            let gear = &mut play.fighters[id].gear;
            *gear = Default::default();
            for item in ids.split('+').filter_map(items::index) {
                gear.equip(item);
            }
        }
    }
    let way = Vec2::new(0.8, 0.6);
    let mut pad = Pad {
        aim: g.server.snapshot().actors[0].at + way * 4.,
        ..Pad::default()
    };
    match act {
        "eat" => pad.pickup = t == 1,
        // Round and round, so that it stays on the field.
        "walk" | "trot" | "run" => {
            let slow = kind.row().paces[0] / kind.row().paces[1];
            let turn = t as f32 / 60. * if act == "run" { 0.9 } else { 0.35 };
            pad.movement = Vec2::from_angle(turn) * if act == "walk" { slow } else { 1. };
            pad.sprint = act == "run";
        }
        "leap" => {
            pad.movement = way;
            pad.roll = t == 20;
        }
        "strike" => pad.press = (t == 2).then_some(Button::Left),
        "left" | "right" | "space" | "1" | "2" | "3" => {
            let key = match act {
                "left" => Button::Left,
                "right" => Button::Right,
                "space" => Button::Space,
                "1" => Button::One,
                "2" => Button::Two,
                _ => Button::Three,
            };
            pad.press = (2..100).contains(&t).then_some(key);
        }
        "hurt" | "fall" | "rise" | "dead" | "drops" | "scatter" | "frozen" | "burn" if t == 2 => {
            let (actors, play) = g.server.stage();
            let (p, f) = (&mut actors[0], &mut play.fighters[0]);
            match act {
                "hurt" => p.hp *= 0.5,
                "frozen" => f.frozen = 1.2,
                "burn" => (p.heat, p.heat_power) = (3., 1),
                "fall" | "rise" => {
                    let push = Vec3::new(120., 60., -160.) * kind.model().mass / 75.;
                    g.server.shove(0, push);
                }
                _ => p.hp = 0.,
            }
        }
        _ => {}
    }
    let me = g.server.snapshot().actors[0].at;
    let push = act == "scatter" && (70..90).contains(&t);
    let aim = if act == "scatter" {
        me
    } else {
        Vec2::new(4., 9.)
    };
    g.server.play_step([
        pad,
        Pad {
            aim,
            ground: aim,
            power: 1,
            action: push.then_some(Action::Cast(Spell::Push)),
            ..Pad::default()
        },
    ]);
}
fn among(g: &mut Range, spec: &str, t: u32) {
    let mut parts = spec.split('/');
    let mut next = || parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.);
    let at = Vec2::new(next(), next());
    let act = parts.next().unwrap_or("");
    if t == 0 {
        let p = &mut g.server.stage().0[0];
        (p.at, p.lift) = (at, WORLD.stand(at, 0.));
    }
    let s = g.server.snapshot();
    let me = s.actors[0].at;
    let near = (s.actors.iter())
        .filter(|a| matches!(a.kind, Body::Beast(_)) && a.hp > 0.)
        .min_by(|a, b| a.at.distance(me).total_cmp(&b.at.distance(me)));
    let mut pad = Pad {
        aim: near.map_or(me + Vec2::X, |a| a.at),
        ..Pad::default()
    };
    pad.ground = pad.aim;
    match act {
        "run" => (pad.movement, pad.sprint) = (Vec2::X, true),
        "hit" => pad.action = (t % 90 < 50).then_some(Action::Cast(Spell::Fire)),
        _ => {}
    }
    g.server.play_step([pad]);
}
