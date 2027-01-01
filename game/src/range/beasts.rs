//! Animals in the window. `--as stag` lets the player be one, on the small field with `--bots 1v1`.
//!
//! Capture scenes: `beast/stag/run` plays one kind on the small field with a human beside it. What
//! it does is `stand`, `eat`, `walk`, `run`, `leap`, `strike`, `hurt`, `fall`, `rise`, `dead`, `frozen`,
//! `burn`, `drops` or `flash`, where a blow has just met it and the human. `crowd` lets people stand round and hits one after the other. `left`, `right`, `space`, `1`, `2` and `3` hold that key for a while, and
//! `scatter` lets the human push it when it is dead. `beast/skeleton/left/C01+D01` puts things into
//! its hands, `beast/wolf/kin` shows all looks of a kind and `beast/wolf/pack` lets twenty come.
//! `beast/vampire/bat` flies round, and `beast/werewolf/human` has not changed yet.
//! `beast/bear/clip/Dash` plays a clip by its name, also one that no move uses yet.
//! `band/goblin/3/32/-127` lets three hunt somebody there who defends himself, `/below` in the cave.
//! `herd/-46/64` puts the player among the animals of the world and lets them live.
//! `slope/ogre/up/-46/64` drives one over the ground there, `down`, `along`, `round`, `turn`,
//! `stand`, `dead` or `fly`, with `/below` at the end in the cave. `fight/wolf/circle/-455/-325` is a real fight there against somebody at the level of
//! that kind who walks round it, or with `roll` rolls away, with `near` comes close and stands. A number after it changes the start, and
//! things like `A01+H01` go into the hands of a skeleton. It prints when each move begins.
//! `ride/horse/run/-46/64` puts somebody on its back there: `stand`, `walk`, `trot`, `run`, `turn`,
//! `round`, `circle`, `leap` or `mount`, which gets on and off. A number after it takes another person.
//! `herd/-46/64/run` runs east there, and `/hit` throws fire at the nearest one.
//! `herd/-46/64/to:-40:60:-30:66` walks along these points and keeps small animals away.
//! `body=2` and `wears=K03+J02` between them say who walks there, and in what.
//! `herd/297/-443/learn:3` stands there as a pupil with three lessons done, and rings the bell with all.
//! `herd/-46/64/duel:2` fights the nearest boss at close quarters, from the second of its three
//! stages on, and prints which move it makes.
use super::*;
use crate::grounds::Session;
use bellward_effects::bots::arena::Entrant;
use bellward_effects::sim::{
    Action, Beast, Body, Button, DT, Pad, Part, Server, Spell, WORLD,
    beasts::{Clip, Place},
    items,
    mounts::{Mount, Order},
};
use glam::Vec3Swizzles;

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
    if let Some(spec) = name.strip_prefix("slope/") {
        slope(session, g, spec, t);
        return true;
    }
    if let Some(spec) = name.strip_prefix("ride/") {
        ride(g, spec, t);
        return true;
    }
    if let Some(spec) = name.strip_prefix("fight/") {
        fight(g, spec, t);
        return true;
    }
    if let Some(spec) = name.strip_prefix("band/") {
        band(g, spec, t);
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
    if act == "clip" {
        return clip(session, g, kind, parts.next().unwrap_or("Striking"), t);
    }
    let holds = parts.next();
    let wide = kind.model().radius + 0.75;
    if act == "pack" {
        return pack(g, kind, t);
    }
    if t == 0 {
        session.animal = Some(kind);
        session.reset(g);
        session.animal = None;
        let (actors, play) = g.server.stage();
        let at = Vec2::new(-1., 1.2);
        let b = play.fighters[0].beast.as_mut().unwrap();
        b.stranger &= act == "human";
        if act == "bat" {
            b.place = Place::Air;
            actors[0].lift = 4.;
        }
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
            if act == "crowd" {
                let near = [(-1.7, -2.0), (1.9, -1.5), (2.3, 1.1), (0.2, 2.3)][i];
                (a.at, a.dir) = (
                    at + Vec2::from(near),
                    Vec2::new(-near.0, -near.1).normalize(),
                );
            }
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
        if act == "kin" {
            // One of each look, side by side.
            for i in 1..3 {
                (actors[i], play.fighters[i]) = (actors[0], play.fighters[0].clone());
                actors[i].at += Vec2::new(-0.6, 0.8) * (wide * 1.5 * (i as f32 * 2. - 3.));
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
        "walk" | "trot" | "run" | "bat" => {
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
        "crowd" if t % 30 == 2 => {
            let id = [0, 4, 1, 2, 5, 3][t as usize / 30 % 6];
            g.server.stage().0[id].flinch = 0.15;
        }
        "flash" if t % 30 == 2 => {
            for a in g.server.stage().0.iter_mut().take(2) {
                a.flinch = 0.15;
            }
        }
        "hurt" | "behind" | "aside" | "fall" | "rise" | "dead" | "drops" | "scatter" | "frozen"
        | "burn"
            if t == 2 =>
        {
            let (actors, play) = g.server.stage();
            let (p, f) = (&mut actors[0], &mut play.fighters[0]);
            match act {
                "hurt" | "behind" | "aside" => {
                    p.hp *= 0.75;
                    if let Some(b) = &mut f.beast {
                        b.hurts(0.25);
                    }
                    p.velocity = match act {
                        "hurt" => -p.dir,
                        "behind" => p.dir,
                        _ => p.dir.perp(),
                    } * 2.5;
                }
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
/// Any clip of the file, also one that no move uses yet. The body goes as far as the move will.
fn clip(session: &mut Session, g: &mut Range, kind: Beast, name: &str, t: u32) {
    let clip: Clip = serde_json::from_str(&format!("\"{name}\"")).expect("no such clip");
    let model = kind.model();
    assert!(model.has(clip), "{kind:?} has no {name}");
    if t == 0 {
        session.animal = Some(kind);
        session.reset(g);
        session.animal = None;
    }
    let far = match (kind, clip) {
        (Beast::Goblin, Clip::Pounce) => 3.5,
        (Beast::Goblin, Clip::Hop) => -2.2,
        (Beast::Spider, Clip::Pounce) => 5.,
        (Beast::Bear, Clip::Dash) => 10.,
        (Beast::Crocodile, Clip::Pounce) => 11.,
        (Beast::Zombie, Clip::Lunge) => 2.4,
        (Beast::Zombie, Clip::Dash) => 12.,
        (Beast::Scorpion | Beast::Vampire | Beast::Unicorn, Clip::Dash) => 14.,
        (Beast::Ghost, Clip::Dash) => 10.5,
        (Beast::Werewolf, Clip::Pounce) => 6.,
        (Beast::Crab, Clip::Pounce) => 7.5,
        _ => 0.,
    };
    const WAIT: u32 = 20;
    let [leaves, lands] = model.air(clip);
    let time = t.saturating_sub(WAIT) as f32 / 60.;
    let part = ((time - leaves) / (lands - leaves).max(0.01)).clamp(0., 1.);
    let way = Vec2::new(0.8, 0.6);
    let (actors, play) = g.server.stage();
    play.items.clear();
    // Nothing stands in the way, or before the camera.
    for a in actors.iter_mut().filter(|a| a.kind.rooted()) {
        if a.at.distance(Vec2::new(-1., 1.2)) < 14. {
            (a.kind, a.hp) = (Body::Gone, 0.);
        }
    }
    for (i, a) in actors[1..6].iter_mut().enumerate() {
        a.at = Vec2::new(-9. + i as f32 * 2., -8.);
    }
    let start = Vec2::new(-1., 1.2) - way * (far / 2.);
    (actors[0].at, actors[0].dir) = (start + way * far * part, way);
    actors[0].velocity = Vec2::ZERO;
    if clip != Clip::Change {
        play.fighters[0].beast.as_mut().unwrap().stranger = false;
    }
    if t == WAIT {
        play.fighters[0].beast.as_mut().unwrap().begin(clip);
    }
    let aim = actors[0].at + way * 4.;
    g.server.play_step([Pad {
        aim,
        ..Pad::default()
    }]);
}
/// Twenty of a kind around somebody who never falls, to measure what they cost.
fn pack(g: &mut Range, kind: Beast, t: u32) {
    const MANY: usize = 20;
    if t == 0 {
        let part = |i: usize| Part {
            name: format!("P{i}"),
            at: Vec2::new(0., 1.) + Vec2::from_angle(i as f32 * 2.4) * (i as f32).sqrt() * 1.3,
            dir: Vec2::Y,
            human: 0,
            kit: vec![],
            runes: 0,
            skills: Default::default(),
        };
        let parts: Vec<_> = (0..=MANY).map(part).collect();
        g.server = Server::open_to(&parts, MANY + 1);
        g.server.loose(kind, &(1..=MANY).collect::<Vec<_>>());
        for b in g.server.stage().1.fighters.iter_mut() {
            b.beast.iter_mut().for_each(|b| b.stranger = false);
        }
    }
    g.server.stage().0[0].hp = 100.;
    g.server.play_step([Pad::default()]);
}
fn slope(session: &mut Session, g: &mut Range, spec: &str, t: u32) {
    let mut parts = spec.split('/');
    let kind = Beast::named(parts.next().unwrap()).expect("no such animal");
    let act = parts.next().unwrap_or("stand").to_owned();
    let mut next = || parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.);
    let at = Vec2::new(next(), next());
    let high = if parts.next() == Some("below") {
        -3.
    } else {
        40.
    };
    let rise = |d: Vec2| WORLD.stand(at + d, high) - WORLD.stand(at - d, high);
    let up = Vec2::new(rise(Vec2::X), rise(Vec2::Y)).normalize_or(Vec2::X);
    let way = match act.as_str() {
        "down" => -up,
        "up" => up,
        _ => up.perp(),
    };
    if t == 0 {
        session.animal = Some(kind);
        session.reset(g);
        session.animal = None;
        let (actors, play) = g.server.stage();
        play.fighters[0].beast.as_mut().unwrap().stranger = false;
        let p = &mut actors[0];
        let from = if matches!(act.as_str(), "up" | "down" | "along" | "fly") {
            at - way * 2.
        } else {
            at
        };
        (p.at, p.lift, p.dir) = (from, WORLD.stand(from, high), way);
        if act == "fly" {
            p.lift += 4.;
            play.fighters[0].beast.as_mut().unwrap().place = Place::Air;
        }
    }
    let aim = match act.as_str() {
        // A quarter and back, then all the way round.
        "turn" => way.rotate(Vec2::from_angle(
            [0., 1.6, -1.2, 3.1][(t / 40) as usize % 4],
        )),
        "round" => way.rotate(Vec2::from_angle(t as f32 / 60. * 1.2)),
        _ => way,
    };
    if act == "dead" && t == 2 {
        g.server.stage().0[0].hp = 0.;
    }
    let me = g.server.snapshot().actors[0].at;
    let walks = matches!(act.as_str(), "up" | "down" | "along" | "round" | "fly");
    let pad = Pad {
        aim: me + aim * 4.,
        movement: match act.as_str() {
            // Too slow for a step. It only turns the body.
            "turn" => aim * 0.02,
            _ if walks => aim,
            _ => Vec2::ZERO,
        },
        ..Pad::default()
    };
    g.server.play_step([pad]);
}
/// Somebody on the back of a mount, or getting on and off.
fn ride(g: &mut Range, spec: &str, t: u32) {
    let mut parts = spec.split('/');
    let kind = Beast::named(parts.next().unwrap()).expect("no such animal");
    let act = parts.next().unwrap_or("stand").to_owned();
    let mut next = || parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.);
    let at = Vec2::new(next(), next());
    let human = next() as usize;
    let way = Vec2::new(0.8, 0.6);
    const MOUNTS: u32 = 30;
    if t == 0 {
        let part = |name: &str, at| Part {
            name: name.into(),
            at,
            dir: way,
            human,
            kit: vec![],
            runes: 0,
            skills: Default::default(),
        };
        let beside = at + way.perp() * (kind.model().radius + 0.6);
        g.server = Server::open_to(&[part("One", beside), part("Two", at)], 2);
        g.server.loose(kind, &[1]);
        let (actors, play) = g.server.stage();
        for a in actors.iter_mut().filter(|a| a.kind.rooted()) {
            if a.at.distance(at) < 14. {
                (a.kind, a.hp) = (Body::Gone, 0.);
            }
        }
        for (a, at) in actors.iter_mut().zip([beside, at]) {
            (a.at, a.lift, a.dir) = (at, WORLD.stand(at, 40.), way);
        }
        let mut mount = Mount::default();
        mount.owner = play.fighters[0].name.clone();
        play.fighters[1].mount = Some(Box::new(mount));
        if act != "mount" {
            play.fighters[0].saddle = Some(1);
        }
    }
    let order = match (act.as_str(), t) {
        ("mount", MOUNTS) => Some(Order::Ride(1)),
        ("mount", 100) => Some(Order::Dismount),
        _ => None,
    };
    let seconds = t as f32 / 60.;
    let to = match act.as_str() {
        "turn" => way.rotate(Vec2::from_angle(
            [0., 1.6, -1.2, 3.1][(t / 60) as usize % 4],
        )),
        "round" | "circle" => way.rotate(Vec2::from_angle(seconds * 1.1)),
        _ => way,
    };
    let me = g.server.snapshot().actors[0].at;
    let pace = match act.as_str() {
        "walk" | "round" => 0.3,
        "trot" | "run" | "circle" | "turn" | "leap" => 1.,
        _ => 0.,
    };
    g.server.play_step([Pad {
        aim: me + to * 4.,
        movement: to * pace,
        sprint: matches!(act.as_str(), "run" | "circle"),
        roll: act == "leap" && t == 40,
        pick: order.map(items::Pick::Mount),
        ..Pad::default()
    }]);
}
fn fight(g: &mut Range, spec: &str, t: u32) {
    let mut parts = spec.split('/');
    let kind = Beast::named(parts.next().unwrap()).expect("no such animal");
    let does = parts.next().unwrap_or("");
    let mut next = || parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.);
    let (at, seed) = (Vec2::new(next(), next()), next());
    let (level, power) = match kind {
        Beast::Skeleton => (5, 1),
        Beast::Wolf => (10, 2),
        _ => (25, 2),
    };
    if t == 0 {
        let me = Entrant::named(&format!("fighter@{level}"), 1).unwrap();
        let way = Vec2::from_angle(seed * 0.7);
        let part = |at, dir, kit, skills| Part {
            name: "One".into(),
            at,
            dir,
            human: 0,
            kit,
            runes: 5000,
            skills,
        };
        let people = [
            part(at + way * 8., -way, me.kit, me.skills),
            part(at, way, vec![], Default::default()),
        ];
        g.server = Server::open_to(&people, 2);
        g.server.loose(kind, &[1]);
        let (actors, play) = g.server.stage();
        for a in actors.iter_mut().filter(|a| a.kind.rooted()) {
            if a.at.distance(at) < 14. {
                (a.kind, a.hp) = (Body::Gone, 0.);
            }
        }
        if let Some(ids) = parts.next() {
            let gear = &mut play.fighters[1].gear;
            *gear = Default::default();
            for item in ids.split('+').filter_map(items::index) {
                gear.equip(item);
            }
        }
    }
    let s = g.server.snapshot();
    let play = s.play.as_ref().unwrap();
    let (p, q, f) = (&s.actors[0], &s.actors[1], &play.fighters[1]);
    let to = q.at - p.at;
    let (far, ahead) = (to.length(), to.normalize_or(Vec2::X));
    let mut pad = Pad {
        aim: q.at,
        ground: q.at,
        power,
        ..Pad::default()
    };
    let Some(b) = f.beast.as_ref() else { return };
    // In bursts, so that the light does not hide what the mob does.
    if q.hp > 0. && b.act.is_none() && t % 150 < 50 {
        pad.action = Some(Action::Cast(Spell::Beam));
    }
    let sword = f.gesture.action == Some(Action::Sword) && f.gesture.release == 0;
    if b.act.is_some_and(|a| a.time < DT * 1.5) || sword && f.gesture.age <= 1 {
        let name = b.current().map_or("sword", |m| m.name);
        println!("MOVE {spec} {t} {name} far {far:.1} health {:.0}", p.hp);
    }
    if does == "roll" {
        // Just before a blow lands or an arrow or a stone comes in.
        let lands = b.striking().zip(b.act).and_then(|(now, act)| {
            let hits = b.model().hits(act.clip);
            hits.iter().map(|h| h - now).find(|t| *t > 0.)
        });
        let sword = (sword && far < 4.).then(|| (13. - f.gesture.age as f32) * DT);
        let flies = |at: Vec2, v: Vec2| {
            let (off, way) = (p.at - at, v.normalize_or(Vec2::X));
            let along = off.dot(way);
            (along > 0. && off.perp_dot(way).abs() < 1.).then(|| along / v.length().max(1.))
        };
        let mut arrows = play.arrows.iter().filter(|a| a.owner == 1 && !a.spent);
        let arrow = arrows.find_map(|a| flies(a.at.xz(), a.velocity.xz()));
        let stone = (play.missiles.iter()).find_map(|m| flies(m.at, m.way * 14.));
        let all = [lands.filter(|_| far < 9.), sword, arrow, stone];
        let next = all.into_iter().flatten().filter(|t| *t > 0.);
        if next.fold(f32::MAX, f32::min) < 0.16 && play.fighters[0].roll == 0 {
            (pad.roll, pad.action, pad.movement) = (true, None, ahead.perp());
        } else if far < 6. {
            pad.movement = -ahead;
        }
    } else if does == "near" {
        let gap = far - p.radius() - q.radius();
        pad.movement = if gap > 0.5 { ahead * 0.6 } else { Vec2::ZERO };
        pad.action = None;
    } else {
        pad.movement = (ahead.perp() + ahead * (far - 4.).clamp(-1., 1.)).normalize();
    }
    g.server.play_step([pad]);
}
/// Some of a kind around one person who never falls. A short beam wakes each of them, since many kinds
/// leave people alone, and again the farthest now and then. Then the person walks round and strikes back.
fn band(g: &mut Range, spec: &str, t: u32) {
    let mut parts = spec.split('/');
    let kind = Beast::named(parts.next().unwrap()).expect("no such animal");
    let mut next = || parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.);
    let (many, at) = (next() as usize, Vec2::new(next(), next()));
    let below = parts.next() == Some("below");
    if t == 0 {
        let me = Entrant::named("fighter@5", 1).unwrap();
        let part = |i: usize| {
            let way = Vec2::from_angle(i as f32 * 2.1 + 0.4);
            Part {
                name: format!("P{i}"),
                at: at + way * if i == 0 { 0. } else { 5. },
                dir: -way,
                human: 0,
                kit: if i == 0 { me.kit.clone() } else { vec![] },
                runes: if i == 0 { 5000 } else { 0 },
                skills: if i == 0 {
                    me.skills.clone()
                } else {
                    Default::default()
                },
            }
        };
        let people: Vec<_> = (0..=many).map(part).collect();
        g.server = Server::open_to(&people, many + 1);
        let (actors, _) = g.server.stage();
        for a in actors.iter_mut().filter(|a| a.kind.rooted()) {
            if a.at.distance(at) < 9. && !below {
                (a.kind, a.hp) = (Body::Gone, 0.);
            }
        }
        for a in &mut actors[..=many] {
            a.lift = WORLD.stand(a.at, if below { -3. } else { 40. });
        }
        g.server.loose(kind, &(1..=many).collect::<Vec<_>>());
    }
    // Nobody falls before the last third of a film.
    let whole = if t < 720 { many } else { 0 };
    let s = g.server.snapshot();
    let play = s.play.as_ref().unwrap();
    let most = |i: usize| play.fighters[i].most_health(&play.balance);
    let weak: Vec<_> = (0..=whole)
        .filter(|&i| s.actors[i].hp < most(i) * 0.5)
        .map(|i| (i, most(i) * 0.8))
        .collect();
    if !weak.is_empty() {
        let (actors, _) = g.server.stage();
        for (i, hp) in weak {
            actors[i].hp = hp;
        }
    }
    let s = g.server.snapshot();
    let play = s.play.as_ref().unwrap();
    for (i, f) in play.fighters[1..=many].iter().enumerate() {
        let Some(b) = &f.beast else { continue };
        if b.act.is_some_and(|a| a.time < DT * 1.5) {
            let far = s.actors[i + 1].at.distance(s.actors[0].at);
            let name = b.current().map_or("", |m| m.name);
            println!("MOVE band {t} {} {name} far {far:.1}", i + 1);
        }
    }
    let me = &s.actors[0];
    let near = (s.actors[1..=many].iter())
        .filter(|a| a.hp > 0.)
        .min_by(|a, b| a.at.distance(me.at).total_cmp(&b.at.distance(me.at)));
    let far = (s.actors[1..=many].iter())
        .filter(|a| a.hp > 0.)
        .max_by(|a, b| a.at.distance(me.at).total_cmp(&b.at.distance(me.at)));
    let woken = match t {
        30..150 => s
            .actors
            .get(1 + (t as usize - 30) / 40)
            .filter(|_| (t - 30) % 40 < 25),
        _ => far.filter(|_| t % 240 < 25 && t > 200),
    };
    let aim = woken.or(near).map_or(me.at + me.dir, |a| a.at);
    let close = near.is_some_and(|a| a.at.distance(me.at) < 2.2);
    let home = (at - me.at) * 0.3;
    let way = Vec2::from_angle(t as f32 * 0.012) * 0.45 + home.clamp_length_max(0.6);
    g.server.play_step([Pad {
        aim,
        ground: aim,
        movement: way,
        action: if woken.is_some() {
            Some(Action::Cast(Spell::Beam))
        } else {
            (close && t % 110 < 12).then_some(Action::Sword)
        },
        power: 1,
        ..Pad::default()
    }]);
}
fn among(g: &mut Range, spec: &str, t: u32) {
    let mut parts = spec.split('/');
    let mut next = || parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.);
    let at = Vec2::new(next(), next());
    let act = parts.next().unwrap_or("");
    if act.starts_with("learn:") {
        return learn(g, at, act, t);
    }
    if ["to:", "duel:", "other:"]
        .iter()
        .any(|w| act.starts_with(w))
    {
        return along(g, at, act, t);
    }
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
/// A pupil who has done so many lessons.
fn learn(g: &mut Range, at: Vec2, act: &str, t: u32) {
    use bellward_effects::sim::bell::{BELL, Pupil, Step};
    let done = act
        .split(':')
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    let (actors, play) = g.server.stage();
    if t == 0 {
        (actors[0].at, actors[0].lift) = (at, WORLD.stand(at, 0.));
        let mut pupil = Pupil::resumed(true, Step::ALL.into_iter().take(done));
        pupil.lit = if done == Step::ALL.len() { 3 } else { 0 };
        play.fighters[0].pupil = Some(pupil);
    }
    let me = actors[0].at;
    let aim = if at.distance(BELL) < 3. {
        BELL
    } else {
        me + Vec2::new(0.3, 1.)
    };
    let pick = (t == 40 && done == Step::ALL.len()).then_some(items::Pick::Bell);
    let pad = Pad {
        aim,
        ground: aim,
        pick,
        ..Pad::default()
    };
    g.server.play_step([pad]);
}
/// Somebody else goes over the edge of the island in the sky: `other:x:z:way x:way z`.
fn other(g: &mut Range, at: Vec2, act: &str, t: u32) {
    let v: Vec<f32> = act.split(':').filter_map(|v| v.parse().ok()).collect();
    let (from, way) = (Vec2::new(v[0], v[1]), Vec2::new(v[2], v[3]).normalize());
    let (actors, play) = g.server.stage();
    let who = (1..play.fighters.len()).find(|i| actors[*i].kind == Body::Person);
    let Some(id) = who else { return };
    if t == 0 {
        (actors[0].at, actors[0].lift) = (at, WORLD.stand(at, 0.));
        (actors[id].at, actors[id].lift) = (from, 0.);
    }
    if play.fighters[id].leap.is_none() && bellward_effects::terrain::TERRAIN.sky(actors[id].at) {
        actors[id].locomotion = way * 5.;
        actors[id].dir = way;
        actors[id].at += way * 5. / 60.;
        actors[id].stride += 0.17;
        actors[id].speed = 1.6;
    }
    let ground = bellward_effects::terrain::TERRAIN.sky(at);
    let aim = if ground { from } else { at + Vec2::Y };
    let pad = Pad {
        aim,
        ground: aim,
        ..Pad::default()
    };
    g.server.play_step([pad]);
}
/// Walks along points, or round a boss.
fn along(g: &mut Range, at: Vec2, act: &str, t: u32) {
    if let Some(from) = act.strip_prefix("other:") {
        return other(g, at, from, t);
    }
    let word = |name: &str| act.split(':').find_map(|v| v.strip_prefix(name));
    if t == 0 {
        if let Some(n) = word("body=") {
            g.server.choose_human(n.parse().unwrap());
        }
        for id in word("wears=").into_iter().flat_map(|w| w.split('+')) {
            g.server.equip(0, id);
        }
    }
    let words = act.split(':').skip(1).filter_map(|v| v.parse::<f32>().ok());
    let words: Vec<f32> = words.collect();
    let (actors, play) = g.server.stage();
    if t == 0 {
        let below = bellward_effects::terrain::cave::FLOOR;
        let from = if bellward_effects::terrain::TERRAIN.sky(at) {
            0.
        } else {
            below
        };
        (actors[0].at, actors[0].lift) = (at, WORLD.stand(at, from));
        // `again` shows a later jump of the same person, which is shorter.
        play.fighters[0].jumps = 2 * u32::from(act.contains("again"));
    }
    // Nobody dies in this scene.
    actors[0].hp = actors[0].hp.max(70.);
    let me = actors[0].at;
    let mut pad = Pad::default();
    if act.starts_with("to:") {
        // The walk shows the place: small animals stay far away, bosses do not.
        for (a, f) in actors.iter_mut().zip(&mut play.fighters).skip(1) {
            let small = matches!(a.kind, Body::Beast(b) if b.row().moves.len() <= 4);
            if small && a.at.distance(me) < 45. {
                a.at.x += 400.;
            }
            // Some die where they are put. The holes through which they come back stay closed.
            if let Some(b) = f.beast.as_mut().filter(|b| b.kind.row().moves.len() <= 4)
                && let Some(c) = &mut b.coming
            {
                c.age = c.age.max(240);
            }
        }
        let points: Vec<Vec2> = words.chunks(2).map(|p| Vec2::new(p[0], p[1])).collect();
        // The next point is the one after the last that was passed.
        let line: Vec<Vec2> = std::iter::once(at).chain(points).collect();
        let far = |w: &[Vec2]| {
            let way = w[1] - w[0];
            let share = ((me - w[0]).dot(way) / way.length_squared()).clamp(0., 1.);
            me.distance(w[0] + way * share)
        };
        let legs: Vec<f32> = line.windows(2).map(far).collect();
        let least = legs.iter().copied().fold(f32::MAX, f32::min);
        let leg = legs.iter().rposition(|d| *d < least + 0.6).unwrap();
        let goal = line[leg + 1];
        if goal.distance(me) > 0.7 || leg + 2 < line.len() {
            pad.movement = (goal - me).normalize_or_zero();
        }
        // `run` and `roll` say how it goes over the edge of the island in the sky.
        let land = &bellward_effects::terrain::TERRAIN;
        // After the fall it stands and looks round.
        if land.sky(at) && !land.sky(me) {
            pad.movement = Vec2::ZERO;
        }
        pad.sprint = act.contains("run");
        let edge = land.sky(me) && land.void(me + pad.movement * 1.1);
        pad.roll = act.contains("roll") && edge;
        pad.aim = me + (goal - me).normalize_or(Vec2::X) * 5.;
    } else {
        let boss = (0..actors.len())
            .filter(|i| {
                let kind = actors[*i].kind;
                matches!(kind, Body::Beast(b) if b.row().moves.len() > 4) && actors[*i].hp > 0.
            })
            .min_by(|a, b| {
                let far = |i: usize| actors[i].at.distance(me);
                far(*a).total_cmp(&far(*b))
            });
        let Some(id) = boss else { return };
        let stage = words.first().copied().unwrap_or(1.);
        if t == 0 {
            actors[id].hp *= [1., 0.62, 0.30][(stage as usize).clamp(1, 3) - 1];
        }
        let from = me - actors[id].at;
        pad.aim = actors[id].at;
        let round = from.perp().normalize_or(Vec2::X);
        let near = (from.length() - 5.) * 0.4;
        pad.movement = (round - from.normalize_or_zero() * near).normalize_or_zero();
        if t % 240 > 150 {
            pad.movement = Vec2::ZERO;
            pad.action = (t % 240 < 215).then_some(Action::Cast(Spell::Fire));
        }
        g.server.endless(0, true);
        let play = g.server.stage().1;
        if let Some(beast) = &play.fighters[id].beast
            && let Some(act) = &beast.act
            && let Some(n) = act.number
        {
            let name = beast.kind.row().moves[n].name;
            println!("MOVE {t} {:.2} {name}", act.time);
        }
    }
    pad.ground = pad.aim;
    g.server.play_step([pad]);
}
