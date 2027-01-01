//! Capture scenes that line up the six humans in chosen gear.
//!
//! `line/K03+L03/A01+J02@Sword.7%run` dresses the humans in turn, holds them at tick 7 of a
//! sword stroke and sets them running. `line-back` turns them away, `line-side` to the right.
//! `%down` and `%dead` let them fall. `tour` takes gear off the ground, then runs, fights and casts.
//! `rows/-3.5/4` looks at the items around that spot. `lay/I11+Y03` lays these around the player.
//! `act/3/K03+O02+A03/Sword*2%walk` plays real input: human 3 in that gear strikes from tick 8 on,
//! here with two runes and while walking. See `act` for the other names.
//! `swing/Beam*2` holds a stream and swings it on a fixed script, then lets go. `%tap` taps it,
//! `%roll` rolls out of it, `%light` and `%heavy` change the weight of the beam, `%hit` knocks the caster over,
//! `%dash` dashes out of it, `%out` lets it run out of runes,
//! `%still`, `%down` and `%stone` hold it for close looks, `%foe` holds it on a character before letting go.
//! `shot/Bolt*3%ward` throws Bolt or Inferno at a character, here behind a raised guard.
//! `%stop` rolls out of the cast at three quarters. `%still` keeps who is struck in place and
//! `%pair` puts a second one beside them. `fires` throws three Infernos and holds two streams at once.
//! From the left: Ratcatcher, Hearth Tender, Reed Cutter, Potter, Drover, Ferryman.
use crate::grounds::{FORMS, label};
use bellward_effects::{
    LANTERNS, Range,
    bots::{Bots, Brain, Dice, Fault, Orders, Temper, View, Walk},
    build::{STOREY, TOWN, material::Wear, town::GUEST},
    link::folk,
    sim::{
        Action, Action::*, Body, Hand, Numbers, Pad, Part, Server, Spell, WORLD, beasts::Beast,
        flow, items, teleport::CIRCLES,
    },
};
use bevy::math::Vec2;
use std::sync::{
    Mutex,
    atomic::{AtomicU32, Ordering::Relaxed},
};

const PLACES: [f32; 6] = [0., 1., 2., 3., -2., -1.];

pub fn action(name: &str) -> Option<Action> {
    let spells = FORMS.iter().flatten().copied().map(Cast);
    spells
        .chain([Sword, Knife, Axe, Pick, Punch, Staff, Wand, Bow, Block])
        .find(|&a| label(a).eq_ignore_ascii_case(name))
}
/// Walk to each item and take it, then show the gear in use.
fn tour(g: &mut Range, t: u32) {
    static DRESSED: AtomicU32 = AtomicU32::new(0);
    const WANTED: [&str; 8] = ["H04", "M04", "N02", "K03", "O02", "L03", "J03", "A03"];
    let state = g.server.snapshot();
    let play = state.play.as_ref().unwrap();
    let (me, foe) = (state.actors[0].at, state.actors[1].at);
    let missing = WANTED.iter().find_map(|id| {
        let item = items::index(id)?;
        let worn = play.fighters[0].gear.worn.contains(&Some(item));
        play.items.iter().find(|l| l.item == item && !worn)
    });
    let mut p = Pad {
        sprint: true,
        ..Pad::default()
    };
    if let Some(l) = missing {
        let way = l.at - me;
        p.movement = way.normalize_or_zero() * (way.length() / 0.4).min(1.);
        p.aim = l.at + way * 4.;
        p.pickup = way.length() < 0.2 && t % 24 == 0;
        DRESSED.store(t, Relaxed);
    } else {
        let t = t - DRESSED.load(Relaxed);
        let way = foe - me;
        p.aim = foe;
        p.movement = way.normalize_or_zero() * f32::from(way.length() > 1.3);
        match t {
            0..100 => (p.sprint, p.movement) = (false, Vec2::X),
            100 => (p.roll, p.movement) = (true, Vec2::X),
            220..350 => p.action = Some(Sword),
            350..410 => p.action = Some(Block),
            780.. => ramble(g, &mut p, t - 780),
            410.. => {
                p.movement = Vec2::ZERO;
                p.action = match t {
                    420..510 => Some(Cast(Spell::Beam)),
                    530..620 => Some(Cast(Spell::Fire)),
                    650..700 | 710..760 => Some(Bow),
                    _ => None,
                };
                if t == 635 {
                    g.server.equip(0, "C01");
                    g.server.equip(0, "D03");
                }
            }
            _ => {}
        }
    }
    p.ground = p.aim;
    g.server.play_step([p, Pad::default()]);
}
/// The end of the tour: knife work, then past two lanterns with a spell now and then.
fn ramble(g: &mut Range, p: &mut Pad, t: u32) {
    if t == 0 {
        g.server.equip(0, "B03");
    }
    let me = g.server.snapshot().actors[0].at;
    if t < 90 {
        p.action = (10..75).contains(&t).then_some(Knife);
        return;
    }
    let t = t - 90;
    let mut stops = LANTERNS.map(|l| Vec2::new(l[0], l[1]));
    stops.sort_by(|a, b| a.length().total_cmp(&b.length()));
    let goal = stops[(t / 300).min(1) as usize] + Vec2::new(0.9, 0.7);
    let way = goal - me;
    p.sprint = t % 300 > 110;
    p.movement = way.normalize_or_zero() * f32::from(way.length() > 0.3);
    p.aim = me
        + if way.length() > 0.5 {
            way
        } else {
            Vec2::new(1., 0.4)
        } * 4.;
    p.action = match t {
        60..64 => Some(Cast(Spell::Spark)),
        150..154 => Some(Cast(Spell::Orb)),
        200..204 => Some(Cast(Spell::Dome)),
        245..290 => Some(Cast(Spell::Ice)),
        360..364 => Some(Cast(Spell::Lance)),
        420..424 => Some(Cast(Spell::Mend)),
        470..474 => Some(Cast(Spell::Strike)),
        520..565 => Some(Cast(Spell::Chain)),
        _ => None,
    };
}
/// One character alone, driven by the same input a player gives.
fn act(g: &mut Range, spec: &str, t: u32) {
    let mut parts = spec.split('/');
    let human: usize = parts.next().unwrap().parse().unwrap();
    let gear = parts.next().unwrap();
    let (name, mode) = parts.next().unwrap().split_once('%').unwrap_or((spec, ""));
    let name = if mode.is_empty() {
        spec.rsplit('/').next().unwrap()
    } else {
        name
    };
    let (name, power) = name
        .split_once('*')
        .map_or((name, 1), |(n, p)| (n, p.parse().unwrap()));
    let out = mode.contains("walk") || mode.contains("sprint");
    if t == 0 {
        g.server.choose_human(human);
        let (actors, play) = g.server.stage();
        actors.truncate(6);
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = Vec2::new(16., 10. + i as f32);
            a.hp = 100.;
        }
        actors[0].at = match name {
            "swim" | "down-wet" => Vec2::new(1.6, -4.6),
            _ if out || matches!(name, "walk" | "sprint" | "stop") => Vec2::new(-1.8, 0.4),
            _ => Vec2::new(0., 0.4),
        };
        play.fighters[0].gear = Default::default();
        for id in gear.split('+').filter(|id| !id.is_empty()) {
            g.server.equip(0, id);
        }
    }
    let heading = if mode.contains("side") {
        Vec2::X
    } else if mode.contains("back") {
        Vec2::new(-0.35, -1.)
    } else if mode.contains("left") {
        Vec2::NEG_X
    } else {
        Vec2::new(0.8, 0.75)
    }
    .normalize();
    let mut p = Pad {
        power,
        ..Pad::default()
    };
    let mut aim = heading;
    let after = t.saturating_sub(8);
    let on = |n: u32| t >= 8 && after < n;
    if let Some(a) = action(name) {
        let hold = match a {
            Bow => 64,
            Sword | Knife | Punch | Wand => 36,
            Staff => 30,
            Axe | Pick => 60,
            Cast(Spell::Inferno) => 56,
            a if a.channel() => 44,
            _ => 4,
        };
        p.action = on(hold).then_some(a);
    }
    match name {
        "walk" => p.movement = heading,
        "sprint" => (p.movement, p.sprint) = (heading, true),
        "strafe" => (p.movement, aim) = (Vec2::X * if t < 34 { 1. } else { -1. }, Vec2::Y),
        "backwards" => (p.movement, aim) = (Vec2::NEG_Y, Vec2::Y),
        "stop" => p.movement = heading * f32::from(on(26)),
        "turn" => aim = Vec2::from_angle(1.2 - after.min(50) as f32 * 0.07),
        "swim" => p.movement = heading * f32::from(on(200)),
        "roll" => (p.roll, p.movement) = (t == 8, heading),
        "pickup" => {
            if t == 7 {
                let at = g.server.snapshot().actors[0].at + heading * 0.3;
                let item = items::index("A02").unwrap();
                g.server.stage().1.items.push(items::Loose {
                    thing: items::Thing::new(item),
                    at,
                    lift: 0.,
                });
            }
            p.pickup = t == 8;
        }
        "drink" => {
            if t == 0 {
                g.server.equip(0, "T02");
            }
            p.quaff = t == 8;
        }
        "flinch" if t == 8 => g.server.stage().0[0].flinch = 0.15,
        "freeze" if t == 14 => g.server.stage().1.fighters[0].frozen = 0.6,
        "cancel" => {
            p.action = on(34).then_some(Bow);
            p.roll = t == 42;
            p.movement = heading * f32::from(t >= 40 && t < 46);
        }
        "change" => {
            p.action = match after {
                0..14 => Some(Sword),
                14..34 => Some(Cast(Spell::Beam)),
                34..44 => Some(Sword),
                _ => None,
            };
        }
        "offhand" => (p.action, p.off) = (on(30).then_some(Knife), true),
        "down" | "dead" | "down-wet" if t == 8 => {
            let (actors, _) = g.server.stage();
            if name == "dead" {
                actors[0].hp = 0.;
            }
            let push = if mode.contains("hard") { 330. } else { 60. };
            g.server
                .shove(0, bevy::math::Vec3::new(-heading.x, 0.3, -heading.y) * push);
        }
        _ => {}
    }
    if out {
        p.movement = heading;
        p.sprint = mode.contains("sprint");
    }
    p.aim = g.server.snapshot().actors[0].at + aim * 5.;
    p.ground = p.aim;
    let away = Pad {
        aim: Vec2::new(30., 11.),
        ..Pad::default()
    };
    g.server.play_step([p, away]);
}
/// Ticks at which the swing script lets go.
const LET_GO: u32 = 361;
/// Hold still 1 s, sweep 90 degrees in 1.2 s, 180 degrees in 0.35 s, left and right twice,
/// sweep while walking, then let go.
fn swing(g: &mut Range, spec: &str, t: u32) {
    use std::f32::consts::{PI, TAU};
    let (spec, mode) = spec.split_once('%').unwrap_or((spec, ""));
    let (name, power) = spec
        .split_once('*')
        .map_or((spec, 1), |(n, p)| (n, p.parse().unwrap()));
    let weight = match mode {
        "light" => Some(flow::PLASMA_LIGHT),
        "heavy" => Some(flow::PLASMA_HEAVY),
        _ => None,
    };
    if t == 0 {
        if let Some(ticks) = weight {
            g.server.weigh_plasma(ticks);
        }
        let (actors, play) = g.server.stage();
        if mode != "stone" {
            actors.truncate(6);
        }
        play.items.clear();
        for (i, a) in actors
            .iter_mut()
            .enumerate()
            .filter(|(_, a)| a.kind != Body::Rock)
        {
            a.at = Vec2::new(16., 10. + i as f32);
            a.hp = 100.;
        }
        actors[0].at = Vec2::new(-0.6, 0.6);
        actors[1].at = Vec2::new(4.4, 3.1);
        if mode == "stone" {
            actors[0].at = Vec2::new(-2.2, -0.9);
            let rock = actors.iter_mut().find(|a| a.kind == Body::Rock).unwrap();
            rock.at = Vec2::new(2.2, -0.2);
        }
        if mode == "down" {
            actors[1].at = Vec2::new(16., 12.);
        }
        if mode == "foe" {
            actors[1].at = Vec2::new(4.9, -0.4);
        }
        if mode == "out" {
            // Enough for one payment.
            let f = &mut play.fighters[0];
            f.endless = false;
            f.gear.equip(items::index("G02").unwrap());
            for place in &mut f.gear.pack {
                place.runes = place.runes.map(|_| u16::from(power * power + 1) * 2 / 3);
            }
        }
    }
    let part = |from: u32, len: u32| ((t.max(from) - from) as f32 / len as f32).min(1.);
    let (start, end) = match mode {
        "tap" => (8, 18),
        "roll" | "dash" | "hit" => (8, 52),
        "foe" => (8, 68),
        "still" => (8, 90),
        _ => (8, LET_GO),
    };
    let mut p = Pad {
        power,
        ..Pad::default()
    };
    let mut angle = -0.2;
    if mode.is_empty() || weight.is_some() {
        angle += PI * 0.5 * part(68, 72) + PI * part(160, 21) + 2.2 * part(271, 75);
        angle += 0.9 * (2. * TAU * part(211, 60)).sin();
        p.movement = Vec2::X * f32::from((271..346).contains(&t));
    }
    if mode == "down" {
        angle = 1.37;
    }
    if mode == "stone" {
        angle += 0.1 - 0.4 * part(60, 60);
    }
    p.roll = mode == "roll" && t == end;
    p.sprint = mode == "dash" && t == end;
    p.movement += Vec2::Y * f32::from(p.roll || p.sprint);
    p.action = action(name).filter(|_| (start..end).contains(&t));
    p.aim = g.server.snapshot().actors[0].at + Vec2::from_angle(angle) * 8.;
    p.ground = p.aim;
    let away = Pad {
        aim: Vec2::new(30., 11.),
        ..Pad::default()
    };
    if mode == "hit" && t == end {
        g.server.shove(0, bevy::math::Vec3::new(-3., 3., 1.));
    }
    g.server.play_step([p, away]);
}
/// One Bolt, or an Inferno charged to the full, at a character 4.6 m away.
fn shot(g: &mut Range, spec: &str, t: u32) {
    let (spec, mode) = spec.split_once('%').unwrap_or((spec, ""));
    let (name, power) = spec
        .split_once('*')
        .map_or((spec, 1), |(n, p)| (n, p.parse().unwrap()));
    let (me, foe) = (Vec2::new(-2.6, 0.9), Vec2::new(2., 0.4));
    if t == 0 {
        let (actors, play) = g.server.stage();
        actors.truncate(6);
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = Vec2::new(16., 10. + i as f32);
            a.hp = 100.;
        }
        actors[0].at = me;
        actors[1].at = foe;
        if mode == "pair" {
            actors[2].at = foe + Vec2::new(0.9, 0.9);
        }
        if matches!(mode, "still" | "pair") {
            // No push moves who wears this, so a picture shows how well they are seen.
            for id in 1..3 {
                g.server.equip(id, "O05");
            }
        }
    }
    let cast = Numbers::default().cast_ticks(Spell::Orb, power);
    let hold = match (name, mode) {
        ("Inferno", _) => 8..98,
        (_, "stop") => 8..8 + cast * 3 / 4,
        _ => 8..9 + cast,
    };
    let p = Pad {
        power,
        aim: foe,
        ground: foe,
        action: action(name).filter(|_| hold.contains(&t)),
        roll: mode == "stop" && t == hold.end,
        movement: Vec2::Y * f32::from(mode == "stop" && t == hold.end),
        ..Pad::default()
    };
    let rival = Pad {
        aim: me,
        ground: me,
        action: (mode == "ward").then_some(Cast(Spell::Shield)),
        ..Pad::default()
    };
    g.server.play_step([p, rival]);
    // Staging costs a tick, so only when somebody is about to die.
    let weak = (g.server.snapshot().actors[1..3].iter()).any(|a| a.hp < 50.);
    if weak && matches!(mode, "still" | "pair") {
        let (actors, _) = g.server.stage();
        for (i, at) in [(1, foe), (2, foe + Vec2::new(0.9, 0.9))] {
            if i == 1 || mode == "pair" {
                (actors[i].at, actors[i].velocity, actors[i].hp) = (at, Vec2::ZERO, 100.);
            }
        }
    }
}
/// Six people hold Chain on each other, to measure what it costs.
fn chains(g: &mut Range, t: u32) {
    let place = |i: usize| {
        let turn = std::f32::consts::TAU * i as f32 / 6.;
        Vec2::new(3.4 * turn.cos(), 2.6 * turn.sin())
    };
    // Only once: `stage` moves time on, which starts held spells anew.
    if t == 0 {
        let (actors, play) = g.server.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = if i < 6 {
                place(i)
            } else {
                Vec2::new(16., i as f32)
            };
            a.hp = 90000.;
        }
    }
    let pads: Vec<_> = (0..6)
        .map(|i| Pad {
            aim: place((i + 2) % 6),
            ground: place((i + 2) % 6),
            power: 1,
            action: Some(Cast(Spell::Chain)),
            ..Pad::default()
        })
        .collect();
    g.server.play_step(pads);
}
/// Three Infernos and two streams at once, from the left at people on the right.
fn fires(g: &mut Range, t: u32) {
    let from = [
        (-4.2, -1.6),
        (-4.6, 1.2),
        (-1.2, 3.6),
        (-1.4, -3.2),
        (-2.4, 0.2),
    ];
    let to = [(1.4, -1.8), (0.4, 1.6), (4., 2.6), (4., -3.2), (3.4, 0.2)];
    if t == 0 {
        let (actors, play) = g.server.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = from
                .get(i)
                .map_or(Vec2::new(16., 10. + i as f32), |&p| p.into());
            a.hp = 100.;
        }
        actors[5].at = to[4].into();
    }
    let pads: Vec<_> = (0..5)
        .map(|i| Pad {
            aim: to[i].into(),
            ground: to[i].into(),
            power: [1, 2, 1, 1, 2][i],
            action: if i < 3 {
                (t < 48 + 5 * i as u32).then_some(Cast(Spell::Inferno))
            } else {
                (8..84).contains(&t).then_some(Cast(Spell::Fire))
            },
            ..Pad::default()
        })
        .collect();
    g.server.play_step(pads);
}
/// Two Novas, a stream of Orbs and two Beams that meet, all at once among the same people.
/// `bolt/stand/2/-3` lets a Strike fall on the player there, `bolt/roll/2/-3` lets them roll out of
/// its mark after 0.2 s. `world/bolt/...` does it out in the world, a fourth number is the power.
fn bolt(g: &mut Range, spec: &str, t: u32) {
    const PRESS: u32 = 10;
    // It starts anew every 90 ticks.
    let t = t % 90;
    let mut parts = spec.split('/');
    let rolls = parts.next() == Some("roll");
    let mut next = |or: f32| parts.next().and_then(|v| v.parse().ok()).unwrap_or(or);
    let at = Vec2::new(next(0.), next(0.));
    let power = next(1.) as u8;
    let from = at + Vec2::new(-4.4, 1.7);
    if t == 0 {
        let (actors, play) = g.server.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = match i {
                0 => at,
                1 => from,
                _ => at + Vec2::new(15., i as f32),
            };
            (a.lift, a.hp) = (WORLD.stand(a.at, 0.), 100.);
        }
        g.frame.cam.lift = actors[0].lift;
    }
    let pads = vec![
        Pad {
            aim: from,
            ground: from,
            movement: if rolls && t >= PRESS + 12 && t < PRESS + 40 {
                Vec2::new(1., 0.25).normalize()
            } else {
                Vec2::ZERO
            },
            roll: rolls && t == PRESS + 12,
            ..Pad::default()
        },
        Pad {
            aim: at,
            ground: at,
            power,
            action: (t == PRESS).then_some(Cast(Spell::Strike)),
            ..Pad::default()
        },
    ];
    g.server.play_step(pads);
}
/// `burst/tap/0/0` lets a Burst go among four people, the last of them stands just out of its reach, and
/// starts anew every 90 ticks. `burst/hold/0/0` holds it. A fourth number is the power, and
/// `world/burst/...` does it out in the world.
fn burst(g: &mut Range, spec: &str, t: u32) {
    const PRESS: u32 = 10;
    let mut parts = spec.split('/');
    let holds = parts.next() == Some("hold");
    let mut next = |or: f32| parts.next().and_then(|v| v.parse().ok()).unwrap_or(or);
    let at = Vec2::new(next(0.), next(0.));
    let power = next(1.) as u8;
    let t = if holds { t } else { t % 90 };
    // `stage` moves time on, and a Burst hits on one tick only.
    if t == 0 {
        let (actors, play) = g.server.stage();
        play.items.clear();
        let there = [(0., 0.), (2.3, 0.4), (-3.1, 2.2), (4.6, -1.7)];
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = at
                + there
                    .get(i)
                    .map_or(Vec2::new(16., i as f32), |p| Vec2::from(*p));
            a.lift = WORLD.stand(a.at, 0.);
            a.hp = 900.;
        }
        g.frame.cam.lift = actors[0].lift;
    }
    let mut pads = vec![Pad::default(); 4];
    let on = if holds { PRESS..370 } else { PRESS..PRESS + 1 };
    pads[0] = Pad {
        aim: at + Vec2::new(0.3, 2.),
        ground: at,
        power,
        action: on.contains(&t).then_some(Cast(Spell::Burst)),
        ..Pad::default()
    };
    pads[1..].iter_mut().for_each(|p| p.aim = at);
    g.server.play_step(pads);
}
/// `cure/Link/0/0`, `cure/Mend/0/0` and `cure/Revive/0/0` show healing on people who need it: somebody
/// wounded who walks, two wounded and one healthy, or somebody who lies dead. A fourth number is the
/// power. `world/cure/...` does it out in the world.
fn cure(g: &mut Range, spec: &str, t: u32) {
    const PRESS: u32 = 10;
    let mut parts = spec.split('/');
    let spell = parts.next().unwrap_or("Mend");
    let mut next = |or: f32| parts.next().and_then(|v| v.parse().ok()).unwrap_or(or);
    let at = Vec2::new(next(0.), next(0.));
    let power = next(1.) as u8;
    let (spell, from, to, until): (_, _, &[(f32, f32, f32)], u32) = match spell {
        "Link" => (Spell::Link, (-1.7, 0.5), &[(1.2, -0.3, 30.)], 110),
        // The same for longer, and with both on their feet.
        "Long" | "Moving" => (Spell::Link, (-1.7, 0.5), &[(1.2, -0.3, 30.)], 340),
        "Revive" => (Spell::Revive, (-1.2, 0.5), &[(1.1, -0.2, 0.)], PRESS + 1),
        _ => (
            Spell::Mend,
            (0., 0.),
            &[(2.2, 0.5, 8.), (-1.9, -1.2, 12.), (0.9, -2.2, 100.)],
            130,
        ),
    };
    if t == 0 {
        let (actors, play) = g.server.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            let (x, y, hp) = match i {
                0 => (from.0, from.1, 100.),
                i if i <= to.len() => to[i - 1],
                _ => (15., i as f32, 100.),
            };
            a.at = at + Vec2::new(x, y);
            (a.lift, a.hp) = (WORLD.stand(a.at, 0.), hp);
        }
        g.frame.cam.lift = actors[0].lift;
        if spell == Spell::Revive {
            // The dead have come to rest.
            (0..90).for_each(|_| g.server.play_step([Pad::default(); 2]));
        }
    }
    let one = g.server.snapshot().actors[1].at;
    let goal = if spell == Spell::Link {
        one
    } else {
        at + Vec2::from(from)
    };
    let mut pads = vec![Pad::default(); to.len() + 1];
    pads[0] = Pad {
        aim: if spell == Spell::Mend {
            at + Vec2::Y
        } else {
            one
        },
        ground: goal,
        power,
        action: (PRESS..until).contains(&t).then_some(Cast(spell)),
        ..Pad::default()
    };
    for (i, p) in to.iter().enumerate() {
        pads[i + 1].aim = at + Vec2::new(0.6 * p.0, p.1 + 2.);
    }
    if spell == Spell::Link {
        let way = Vec2::from_angle(t as f32 * 0.035 - 0.9);
        (pads[1].movement, pads[1].aim) = (way * 0.45, one + way);
    }
    if spec.starts_with("Moving") {
        // Both walk to and fro, turn on their heels and stop.
        let steps = [
            (0., 1.),
            (-1., -0.2),
            (1., 0.7),
            (0., 0.),
            (1., -0.5),
            (-0.4, -1.),
        ];
        let step = |k: usize| 0.75 * Vec2::from(steps[k % 6]).normalize_or_zero();
        let k = t as usize / 42;
        (pads[0].movement, pads[1].movement) = (step(k), step(k + 2));
        pads[1].aim = one + step(k + 2);
    }
    g.server.play_step(pads);
}
/// `cures/4`: four wounded people close together, two hold Mend and two hold Heal. `cures/beam`: a Heal
/// meets a Beam. `cures/free`: a Heal that has nobody. `cures/one`: four wounded people under one Mend.
/// `cures/gold`: a held Revive among them. `cures/many`: three heal the same person. `cures/fight`: healing
/// among Beam, Fire and Orb. A number after it is the power, as in `cures/ring/3`.
fn cures(g: &mut Range, kind: &str, t: u32) {
    use Spell::*;
    let (kind, power) = kind
        .split_once('/')
        .map_or((kind, 1), |(k, p)| (k, p.parse().unwrap_or(1)));
    type Part = ((f32, f32), Option<Spell>, usize);
    let parts: &[Part] = match kind {
        "beam" => &[((-2.6, 0.4), Some(Link), 1), ((2.6, -0.2), Some(Beam), 0)],
        "free" => &[((-2.6, 0.4), Some(Link), 1), ((9., -9.), None, 0)],
        "one" | "gold" => &[
            ((0., 0.), Some(if kind == "one" { Mend } else { Revive }), 0),
            ((1.8, 0.9), None, 0),
            ((-1.7, 1.1), None, 0),
            ((1.3, -1.9), None, 0),
            ((-1.6, -1.6), None, 0),
        ],
        "many" => &[
            ((0.4, 0.2), None, 0),
            ((-2.6, 0.9), Some(Link), 0),
            ((3.0, 1.0), Some(Link), 0),
            ((0.2, -2.8), Some(Link), 0),
        ],
        "fight" => &[
            ((-0.4, 0.4), None, 0),
            ((-3.0, 1.0), Some(Link), 0),
            ((-1.4, -1.5), Some(Mend), 2),
            ((3.4, 0.7), Some(Beam), 0),
            ((3.0, -1.4), Some(Fire), 2),
            ((2.6, 2.6), Some(Orb), 1),
        ],
        // Everybody heals the next.
        "ring" => &[
            ((-1.6, 0.9), Some(Link), 1),
            ((1.5, 1.1), Some(Link), 2),
            ((1.7, -1.2), Some(Link), 3),
            ((-1.5, -1.3), Some(Link), 0),
        ],
        _ => &[
            ((-1.3, 0.8), Some(Mend), 1),
            ((1.4, -0.7), Some(Mend), 0),
            ((1.7, 1.3), Some(Link), 3),
            ((-1.6, -1.2), Some(Link), 2),
        ],
    };
    if t == 0 {
        let (actors, play) = g.server.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            let far = ((15., i as f32), None, 0);
            let ((x, y), ..) = parts.get(i).copied().unwrap_or(far);
            let tough = kind == "fight" && i > 2;
            (a.at, a.hp) = (Vec2::new(x, y), if tough { 900. } else { 35. });
            a.lift = WORLD.stand(a.at, 0.);
        }
        g.frame.cam.lift = actors[0].lift;
    }
    let pads: Vec<_> = (parts.iter())
        .map(|&(_, spell, to)| {
            let goal = match kind {
                "free" => Vec2::new(3., 0.),
                _ => Vec2::from(parts[to].0),
            };
            Pad {
                aim: goal,
                ground: goal,
                power,
                action: spell.filter(|_| t >= 10).map(Cast),
                ..Pad::default()
            }
        })
        .collect();
    g.server.play_step(pads);
}
/// `novas/3/1`: a held Nova at that place, with one person in the open and one under a dome.
/// `world/nova/3/1` does the same out in the world.
/// `meet/blink`, `meet/shock` (Strike into the pond), `meet/frost` (Chain on somebody in frost).
fn meet(g: &mut Range, kind: &str, t: u32) {
    const PRESS: u32 = 10;
    let there: &[(f32, f32)] = match kind {
        "shock" => &[(-0.6, -1.4), (0.8, -5.2), (2.6, -6.2), (-1.6, -6.0)],
        _ => &[(-2.6, 0.4), (2.0, 0.6), (3.0, -0.8)],
    };
    if t == 0 {
        let (actors, play) = g.server.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = (there.get(i)).map_or(Vec2::new(16., i as f32), |p| Vec2::from(*p));
            a.lift = WORLD.stand(a.at, 0.);
            a.hp = 900.;
            if kind == "frost" && i > 0 {
                (a.chill, a.grip) = (3., 0);
            }
        }
        g.server.equip(0, "P08");
    }
    let foe = Vec2::from(there[1]);
    let goal = match kind {
        "blink" => Vec2::new(1.4, 0.9),
        "shock" => Vec2::new(0.6, -4.4),
        _ => foe,
    };
    let spell = match kind {
        "shock" => Some(Spell::Strike),
        "frost" => Some(Spell::Chain),
        _ => None,
    };
    let mut pads = vec![Pad::default(); there.len()];
    pads[0] = Pad {
        aim: goal,
        ground: goal,
        power: 1,
        ring: (kind == "blink" && t == PRESS).then_some(0),
        action: spell.filter(|_| (PRESS..PRESS + 40).contains(&t)).map(Cast),
        ..Pad::default()
    };
    g.server.play_step(pads);
}
/// `ward/Guard/Orb` raises Guard, Wall or Dome and throws something at it: any spell, `Sword`, `Bow` or
/// `none`. `Guard/break` has too little stamina left. Then the place x and y, and the power of both.
fn ward(g: &mut Range, spec: &str, t: u32) {
    const RAISE: u32 = 8;
    const BLOW: u32 = 60;
    const LOWER: u32 = 140;
    let mut parts = spec.split('/');
    let shield = parts.next().and_then(action);
    let blow = parts.next().unwrap_or("none");
    let mut next = |or: f32| parts.next().and_then(|v| v.parse().ok()).unwrap_or(or);
    let at = Vec2::new(next(0.), next(0.));
    let power = next(1.) as u8;
    let breaks = blow == "break";
    let with = action(if breaks { "Orb" } else { blow });
    let close = with.is_some_and(|a| matches!(a, Sword | Knife | Axe | Punch));
    let me = at + Vec2::new(-1., 0.1);
    let way = Vec2::from_angle(0.36);
    let far = match shield {
        Some(Cast(Spell::Dome)) => 2.55,
        Some(Cast(Spell::Wall)) => 1.7,
        _ => 1.18,
    };
    let foe = me + way * if close { far + 0.35 } else { far + 3. };
    if t == 0 {
        let (actors, play) = g.server.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = match i {
                0 => me,
                1 => foe,
                _ => at + Vec2::new(16., i as f32),
            };
            a.lift = WORLD.stand(a.at, 0.);
            a.hp = 900.;
        }
        play.fighters[0].stamina = if breaks { 1. } else { 900. };
        // No strength comes back.
        play.fighters[0].winded = 90.;
        play.fighters[1].endless = true;
        g.frame.cam.lift = actors[0].lift;
        // Whoever strikes from close by has to stay where they are.
        g.server.equip(1, "O05");
        if with == Some(Bow) {
            g.server.equip(1, "C01");
            g.server.equip(1, "D03");
        }
    }
    let begin = match with {
        Some(Cast(s)) if s.lasting() => BLOW - 14,
        // The longest take more time than there is before the blow, and land later.
        Some(Cast(s)) => (BLOW - 6).saturating_sub(Numbers::default().cast_ticks(s, power)),
        Some(Bow) => BLOW - 48,
        _ => BLOW - 14,
    };
    let end = match with {
        Some(Cast(Spell::Inferno)) => BLOW,
        // It shoots when the hand lets go.
        Some(Bow) => BLOW - 4,
        _ => BLOW + 40,
    };
    let mine = Pad {
        aim: me + way * 1.7,
        ground: me + way * 1.7,
        power,
        action: shield.filter(|_| (RAISE..LOWER).contains(&t)),
        ..Pad::default()
    };
    let goal = if matches!(shield, Some(Cast(Spell::Dome))) {
        me + way * 0.9
    } else {
        me
    };
    let theirs = Pad {
        aim: goal,
        ground: goal,
        power,
        action: with.filter(|_| (begin..end).contains(&t)),
        ..Pad::default()
    };
    g.server.play_step([mine, theirs]);
}
/// Four Domes that overlap and six Guards. Two people throw an Orb and a Beam at them.
fn wards(g: &mut Range, t: u32) {
    let place = |i: usize| {
        let at = [
            (-2.3, -1.2),
            (0.9, -1.8),
            (-1.2, 1.4),
            (2.2, 1.0),
            (-5.6, 1.6),
            (5.6, -0.9),
        ];
        at.get(i)
            .map_or(Vec2::new(16., i as f32), |p| Vec2::from(*p))
    };
    if t == 0 {
        let (actors, play) = g.server.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = place(i);
            a.hp = 900.;
        }
        play.fighters.iter_mut().for_each(|f| f.stamina = 900.);
    }
    let pads: Vec<_> = (0..6)
        .map(|i| {
            let goal = place([4, 5, 4, 5, 2, 3][i]);
            let start = 8 + 5 * i as u32;
            let throws = (80..120).contains(&t);
            Pad {
                aim: goal,
                ground: goal,
                power: 1,
                action: match i {
                    0..4 if (start..start + 4).contains(&t) => Some(Cast(Spell::Dome)),
                    4 if throws => Some(Cast(Spell::Beam)),
                    5 if throws => Some(Cast(Spell::Orb)),
                    _ => (t >= 40).then_some(Cast(Spell::Shield)),
                },
                ..Pad::default()
            }
        })
        .collect();
    g.server.play_step(pads);
}
/// Heal, Beam and a stream of fire side by side, over the same distance.
fn trio(g: &mut Range, t: u32) {
    use Spell::*;
    let row = |i: usize| [0., -2.7, 3.3][i];
    if t == 0 {
        let (actors, play) = g.server.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            (a.at, a.hp) = match i {
                0..3 => (Vec2::new(-1.6, row(i)), 900.),
                3 => (Vec2::new(1.6, row(0)), 10.),
                4 | 5 => (Vec2::new(1.6, row(i - 3)), 9000.),
                _ => (Vec2::new(16., i as f32), 100.),
            };
            a.lift = WORLD.stand(a.at, 0.);
        }
        g.frame.cam.lift = actors[0].lift;
    }
    let pads: Vec<_> = (0..3)
        .map(|i| Pad {
            aim: Vec2::new(1.6, row(i)),
            ground: Vec2::new(1.6, row(i)),
            power: 1,
            action: (10..330)
                .contains(&t)
                .then_some(Cast([Link, Beam, Fire][i])),
            ..Pad::default()
        })
        .collect();
    g.server.play_step(pads);
}
/// Six people close together, each with another spell. They are all lit at once.
fn mixed(g: &mut Range, t: u32) {
    use Spell::*;
    let place = |i: usize| {
        let turn = std::f32::consts::TAU * i as f32 / 6.;
        Vec2::new(3.6 * turn.cos(), 2.8 * turn.sin())
    };
    // Only once: `stage` moves time on, which starts held spells anew.
    if t == 0 {
        let (actors, play) = g.server.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = if i < 6 {
                place(i)
            } else {
                Vec2::new(16., i as f32)
            };
            a.lift = WORLD.stand(a.at, 0.);
            // Two are wounded, the others outlast everything.
            a.hp = if matches!(i, 1 | 3) { 60. } else { 900. };
        }
        g.frame.cam.lift = actors[0].lift;
    }
    let spells = [Chain, Mend, Beam, Burst, Fire, Link];
    let pads: Vec<_> = (0..6)
        .map(|i| {
            let goal = place((i + 2) % 6);
            Pad {
                aim: goal,
                ground: goal,
                power: 1,
                action: (t >= 6 + 3 * i as u32).then_some(Cast(spells[i])),
                ..Pad::default()
            }
        })
        .collect();
    g.server.play_step(pads);
}
fn novas(g: &mut Range, spec: &str, t: u32) {
    let at: Vec<f32> = spec.split('/').filter_map(|v| v.parse().ok()).collect();
    let at = Vec2::new(at[0], at[1]);
    let off = [Vec2::ZERO, Vec2::new(2.9, 1.2), Vec2::new(-3.4, 0.9)];
    if t == 0 {
        let (actors, play) = g.server.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = at + off.get(i).map_or(Vec2::new(14., i as f32), |&p| p);
            (a.lift, a.hp) = (WORLD.stand(a.at, 0.), 100.);
        }
        g.frame.cam.lift = actors[0].lift;
    }
    let pads: Vec<_> = (0..3)
        .map(|i| Pad {
            aim: at + if i == 2 { Vec2::new(-1., 0.) } else { off[1] },
            ground: at,
            action: match i {
                0 => (t >= 30).then_some(Cast(Spell::Nova)),
                2 => Some(Cast(Spell::Dome)),
                _ => None,
            },
            ..Pad::default()
        })
        .collect();
    g.server.play_step(pads);
}
fn arcanes(g: &mut Range, t: u32) {
    let from = [
        (-2.6, -1.4),
        (1.6, 1.4),
        (-4.4, 2.4),
        (-4.2, 0.2),
        (4.2, 0.2),
    ];
    let to = [(0., 0.), (0., 0.), (3.4, 2.8), (4.2, 0.2), (-4.2, 0.2)];
    if t == 0 {
        let (actors, play) = g.server.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = from
                .get(i)
                .map_or(Vec2::new(16., 10. + i as f32), |&p| p.into());
            a.hp = 100.;
        }
        actors[5].at = to[2].into();
    }
    let pads: Vec<_> = (0..5)
        .map(|i| Pad {
            aim: to[i].into(),
            ground: to[i].into(),
            power: [1, 2, 1, 1, 2][i],
            action: match i {
                0 | 1 => (20 + 8 * i as u32..70)
                    .contains(&t)
                    .then_some(Cast(Spell::Nova)),
                2 => (t < 84).then_some(Cast(Spell::Orb)),
                _ => (8..84).contains(&t).then_some(Cast(Spell::Beam)),
            },
            ..Pad::default()
        })
        .collect();
    g.server.play_step(pads);
}
/// `GROUNDS_GUEST=noble` puts a plan that stands nowhere on empty land for this run,
/// `noble+snowy` with some wear. The scenes then find it as `town/guest`.
pub fn invite() {
    let Ok(plans) = std::env::var("GROUNDS_GUEST") else {
        return;
    };
    let (name, wear) = plans.split_once('+').unwrap_or((&plans, ""));
    let row = format!("\nguest={name} {GUEST_LAND} 0\n");
    let wear = Wear::named(wear).unwrap_or_default();
    let _ = GUEST.set((row, wear));
}
const GUEST_LAND: &str = "203,-118";
/// `town/inn` looks into a building, `town/inn/1` into its upper floor, `town/inn//3/8` with the
/// player 3 m right of and 8 m below its middle. The player stands on the nearest free place there.
/// `town/inn/over` has the closed building below the middle and the player in the air.
/// With `GROUNDS_SIZE=3200x2600` and zoom 0.5 a cut of 1600x1000+800+1557 shows it at play zoom.
fn town(g: &mut Range, spec: &str) {
    let mut parts = spec.split('/');
    let name = parts.next().unwrap();
    let place = TOWN
        .iter()
        .find(|p| p.label == name)
        .expect("a building in town.txt");
    let floor = parts.next().unwrap_or_default();
    if floor == "over" {
        let (eye, lift) = (g.frame.cam.eye, 28.);
        let eye2 = Vec2::new(eye.x, eye.z);
        let at = eye2 * ((lift - 3.5) / eye.y) - eye2.normalize() * 12.;
        put(g, 0, place.middle() + at, lift);
        return;
    }
    let storey: usize = floor.parse().unwrap_or(0);
    let mut next = || parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.);
    let middle = place.middle() + Vec2::new(next(), next());
    let height = storey as f32 * STOREY + 0.1;
    let stood = middle != place.middle();
    let free = (0..4000)
        .map(|i| middle + Vec2::from_angle(i as f32 * 2.4) * (0.2 * (i as f32).sqrt()))
        .find(|&p| {
            let lift = WORLD.stand(p, height);
            (stood || place.inside(p, storey)) && (lift - height).abs() < 0.2 && WORLD.room(p, lift)
        });
    let at = free.unwrap_or(middle);
    put(g, 0, at, WORLD.stand(at, height));
}
fn put(g: &mut Range, id: usize, at: Vec2, lift: f32) {
    let a = &mut g.server.stage().0[id];
    (a.at, a.lift) = (at, lift);
    if id == 0 {
        g.frame.cam.lift = lift;
    }
}
fn numbers(text: &str) -> Option<Vec<f32>> {
    text.split(':').map(|v| v.parse().ok()).collect()
}
/// Plays real input along a list of steps. `walk/29:-5/27:-15` starts at the first place, given as
/// x:z or x:z:height, and walks to the others. `run` and `stroll` change the pace, `wait:30` stands
/// still, `roll` rolls on, `push:90:27:-15` heads for a place for 90 ticks whatever is in the way,
/// `foe:2:27:-15:3` puts character 2 at a place, and `Beam*2:40` does that with two runes for 40
/// ticks, aimed at the nearest character on the storey.
fn walk(g: &mut Range, spec: &str, t: u32) {
    // Which step is played, and since when.
    static STEP: Mutex<(usize, u32)> = Mutex::new((1, 0));
    let steps: Vec<&str> = spec.split('/').collect();
    let mut now = STEP.lock().unwrap();
    if t == 0 {
        *now = (1, 0);
        let start = numbers(steps[0]).expect("a place to start from");
        let place = |n: &[f32]| {
            let (at, lift) = (Vec2::new(n[0], n[1]), n.get(2).copied().unwrap_or(0.));
            (at, WORLD.stand(at, lift))
        };
        let (at, lift) = place(&start);
        put(g, 0, at, lift);
        for foe in steps.iter().filter_map(|s| s.strip_prefix("foe:")) {
            let n = numbers(foe).expect("foe:number:x:z:height");
            let (at, lift) = place(&n[1..]);
            put(g, n[0] as usize, at, lift);
        }
    }
    let state = g.server.snapshot();
    let me = state.actors[0];
    let foe = state.actors[1..6]
        .iter()
        .filter(|a| a.hp > 0. && (a.lift - me.lift).abs() < 1.5)
        .min_by(|a, b| a.at.distance(me.at).total_cmp(&b.at.distance(me.at)));
    let mut p = Pad {
        aim: me.at + me.dir * 4.,
        ..Pad::default()
    };
    while let Some(&step) = steps.get(now.0) {
        let since = t - now.1;
        if let Some(n) = numbers(step) {
            let way = Vec2::new(n[0], n[1]) - me.at;
            if way.length() > 0.25 {
                p.movement = way.normalize();
                p.aim = me.at + way.normalize() * 4.;
                break;
            }
        } else if let Some(n) = step.strip_prefix("push:").and_then(numbers) {
            if since < n[0] as u32 {
                p.movement = (Vec2::new(n[1], n[2]) - me.at).normalize_or(me.dir);
                p.aim = me.at + p.movement * 4.;
                break;
            }
        } else if let Some((what, ticks)) = step.split_once(':').filter(|s| s.0 != "foe") {
            if since < ticks.parse().unwrap() {
                let (name, power) = what.split_once('*').unwrap_or((what, "1"));
                p.action = action(name);
                p.power = power.parse().unwrap();
                if let Some(foe) = foe {
                    p.aim = foe.at;
                }
                break;
            }
        } else if step == "roll" && since == 0 {
            let ahead = steps[now.0..].iter().find_map(|s| numbers(s));
            let to = ahead.map_or(me.dir, |n| Vec2::new(n[0], n[1]) - me.at);
            (p.roll, p.movement) = (true, to.normalize_or(me.dir));
            break;
        }
        *now = (now.0 + 1, t);
    }
    let paces = steps[..now.0.min(steps.len())].iter().rev();
    p.sprint = paces.copied().find(|s| matches!(*s, "run" | "stroll")) == Some("run");
    p.ground = p.aim;
    drop(now);
    g.server.play_step([p, Pad::default()]);
}
/// Walks from one stop to the next.
struct Tour {
    stops: Vec<(Vec2, f32)>,
    next: usize,
}
impl Brain for Tour {
    fn think(&mut self, _: &View, orders: &mut Orders, _: &mut Dice) -> Result<(), Fault> {
        if orders.walk == Walk::Stay && orders.once.is_empty() {
            if let Some(&(at, lift)) = self.stops.get(self.next) {
                orders.go_up(at, lift, 0.4, false);
            }
            self.next += 1;
        }
        Ok(())
    }
}
/// `town/castle/live/8.3/13/0` stands at a place of the castle's grid with a height, with everybody
/// who lives there. `town/castle/live/tour` walks from the street through the yard, the hall and all
/// rooms, and once round on the walls.
fn court(g: &mut Range, spec: &str, t: u32) {
    static BOTS: Mutex<Option<Bots>> = Mutex::new(None);
    let mut bots = BOTS.lock().unwrap();
    let house = TOWN.iter().find(|p| p.label == "castle").unwrap();
    let cell = |x: f32, z: f32| house.site.to_world(Vec2::new(x, z) * 2.);
    let touring = spec == "tour";
    if t == 0 {
        let n = numbers(&spec.replace('/', ":")).unwrap_or_default();
        let at = match n[..] {
            [x, z, ..] => cell(x, z),
            _ => cell(8.2, 30.),
        };
        let me = Part {
            name: "Guest".into(),
            at,
            dir: Vec2::X,
            human: 0,
            kit: vec![],
            runes: 0,
            skills: Default::default(),
        };
        let lives = |f: &&folk::Folk| f.at.distance(cell(8., 11.)) < 24.;
        let people = folk::ALL.iter().filter(lives).map(|f| Part {
            name: f.name.clone(),
            at: f.at,
            dir: (f.looks - f.at).normalize(),
            human: f.human,
            kit: f.kit.clone(),
            runes: 0,
            skills: Default::default(),
        });
        let all: Vec<_> = std::iter::once(me).chain(people).collect();
        g.server = Server::river(&all);
        if let Some(&lift) = n.get(2) {
            put(g, 0, at, WORLD.stand(at, lift));
        }
        *bots = Some(Bots::default());
        let stops = [
            // Street, gate, yard, and the rooms at the ground.
            (8., 24., 0),
            (8., 14.6, 0),
            (9.4, 11.8, 0),
            (12.4, 11., 0),
            (13.2, 16., 0),
            (12.6, 5.4, 0),
            (9.7, 8., 0),
            (8., 2.6, 0),
            (9.6, 11.4, 0),
            (4.6, 13.6, 0),
            (5.5, 12.6, 0),
            // Terrace and hall, then up the great tower.
            (5.5, 8.6, 1),
            (8., 7., 1),
            (8., 5., 1),
            (10.4, 5.2, 1),
            (8., 7.4, 1),
            (3.8, 8.2, 1),
            (2.4, 3.3, 1),
            (2.6, 3.4, 2),
            (2.4, 2.8, 3),
            (3., 2.6, 4),
            (1.8, 3.4, 5),
            (3.4, 2.6, 6),
            // Down again and once round on the walls.
            (3.3, 2.2, 1),
            (8.5, 0.9, 1),
            (12., 0.5, 1),
            (14.2, 1.5, 1),
            (14.5, 14.6, 1),
            (13.6, 16.8, 1),
            (11., 16.5, 1),
            (8.5, 16.9, 1),
            (5.6, 18.4, 1),
            (4.8, 17., 2),
            (3., 16.5, 1),
            (0.5, 12., 1),
            (5.5, 8.6, 1),
        ];
        let brain = Tour {
            stops: stops
                .map(|(x, z, storey)| (cell(x, z), storey as f32 * STOREY))
                .to_vec(),
            next: 0,
        };
        let bots = bots.as_mut().unwrap();
        bots.add(0, Temper::default(), 1, Box::new(brain));
    }
    let pads = match bots.as_mut() {
        Some(bots) if touring => bots.pads(g.server.snapshot()),
        _ => vec![Pad::default()],
    };
    g.server.play_step(pads);
}
/// `town/mansion/fight/0.6` lets six players come through the gate and fight the master of the
/// house, who begins with that share of his health. `back` shows him return after his death,
/// `walk` one player on the way from the graveyard trail into the hall, `rooms` one in all other
/// rooms while he is dead, and `empty` the hall without him.
fn hunt(g: &mut Range, share: &str, t: u32) {
    let house = TOWN.iter().find(|p| p.label == "mansion").unwrap();
    let cell = |x: f32, z: f32| house.site.to_world(Vec2::new(x, z) * 2.);
    let master = Body::Beast(Beast::Dracula);
    // Two swords, a knife, a bow and two wands.
    const KITS: [&[&str]; 6] = [
        &["A04", "H04", "J04", "K04", "L04", "M04"],
        &["A03", "H03", "J04", "K04", "L04", "M04"],
        &["B03", "J04", "K04", "L04", "M04"],
        &["C01", "D01", "J06", "K06", "L06", "M03"],
        &["F02", "G02", "J07", "K07", "L07", "M01"],
        &["F02", "G02", "J07", "K07", "L07", "M01"],
    ];
    if share == "walk" {
        static STEP: Mutex<usize> = Mutex::new(0);
        let mut step = STEP.lock().unwrap();
        let drive = [
            [-508., -216.5],
            [-515., -211.],
            [-523., -208.5],
            [-530., -207.5],
            [-536., -205.5],
        ];
        let rooms = [
            [8.8, 22.4],
            [7.4, 20.2],
            [6.1, 18.6],
            [6., 13.],
            [7.6, 11.9],
            [9.5, 10.6],
        ];
        let way: Vec<Vec2> = (drive.into_iter().map(Vec2::from))
            .chain(rooms.into_iter().map(|[x, z]| cell(x, z)))
            .collect();
        if t == 0 {
            g.server = Server::river(&[Part {
                name: "Hunter".into(),
                at: Vec2::new(-502., -221.),
                dir: Vec2::NEG_X,
                human: 0,
                kit: KITS[0].to_vec(),
                runes: 0,
                skills: Default::default(),
            }]);
            g.server.endless(0, true);
            *step = 0;
        }
        let me = g.server.snapshot().actors[0].at;
        if way.get(*step).is_some_and(|p| p.distance(me) < 0.6) {
            *step += 1;
        }
        let movement = way
            .get(*step)
            .map_or(Vec2::ZERO, |p| (*p - me).normalize_or_zero());
        let aim = way.get(*step).copied().unwrap_or(cell(9.75, 8.));
        g.server.play_step([Pad {
            movement,
            aim,
            ground: aim,
            ..Pad::default()
        }]);
        return;
    }
    // Both without him: the empty hall for `RANGE_BENCH`, and a walk through all rooms.
    if share == "empty" || share == "rooms" {
        static BOTS: Mutex<Option<Bots>> = Mutex::new(None);
        let mut bots = BOTS.lock().unwrap();
        if t == 0 {
            g.server = Server::river(&[Part {
                name: "Hunter".into(),
                at: cell(9.4, 8.4),
                dir: Vec2::NEG_Y,
                human: 0,
                kit: KITS[0].to_vec(),
                runes: 0,
                skills: Default::default(),
            }]);
            g.server.endless(0, true);
            let him = g.server.stage().0.iter_mut().find(|a| a.kind == master);
            let him = him.expect("the master is at home");
            (him.at, him.hp) = (cell(60., 9.), 0.);
            let tour = [
                (12.2, 3., 0.),
                (7.4, 2.9, 0.),
                (2., 3.6, 0.),
                (1.4, 8.9, 0.),
                (3.5, 12.4, 0.),
                (16.5, 11.6, 0.),
                (6.2, 14.2, 0.),
                (6.4, 14.7, STOREY),
                (2.2, 9.6, STOREY),
                (9.5, 2.5, STOREY),
                (1.7, 6.5, 2. * STOREY),
            ];
            let stops = tour.map(|(x, z, lift)| (cell(x, z), lift));
            *bots = Some(Bots::default());
            let brain = Tour {
                stops: stops.to_vec(),
                next: 0,
            };
            let bots = bots.as_mut().unwrap();
            bots.add(0, Temper::default(), 1, Box::new(brain));
        }
        let pads = match bots.as_mut() {
            Some(bots) if share == "rooms" => bots.pads(g.server.snapshot()),
            _ => vec![Pad::default()],
        };
        g.server.play_step(pads);
        return;
    }
    if share == "back" {
        if t == 0 {
            // How long he stays away, then the same again up to two seconds before his return.
            let away = |stop: Option<usize>| {
                let mut server = Server::river(&[Part {
                    name: "Hunter".into(),
                    at: cell(8., 11.5),
                    dir: Vec2::NEG_Y,
                    human: 0,
                    kit: KITS[0].to_vec(),
                    runes: 0,
                    skills: Default::default(),
                }]);
                let id = server
                    .snapshot()
                    .actors
                    .iter()
                    .position(|a| a.kind == master);
                let id = id.expect("the master is at home");
                server.stage().0[id].hp = 0.;
                let mut ticks = 0;
                while stop.is_none_or(|n| ticks < n) {
                    server.play_step([Pad::default()]);
                    ticks += 1;
                    let gone = ticks > 1200 && server.snapshot().actors[id].kind == master;
                    if stop.is_none() && gone {
                        break;
                    }
                }
                (server, ticks)
            };
            let (_, ticks) = away(None);
            g.server = away(Some(ticks - 120)).0;
        }
        g.server.play_step([Pad::default()]);
        return;
    }
    if t == 0 {
        let people: Vec<_> = (KITS.iter().enumerate())
            .map(|(i, kit)| Part {
                name: format!("Hunter{i}"),
                at: cell(5.5 + (i % 2) as f32, 13.6 + (i / 2) as f32 * 0.7),
                dir: Vec2::NEG_Y,
                human: i,
                kit: kit.to_vec(),
                runes: 0,
                skills: Default::default(),
            })
            .collect();
        g.server = Server::river(&people);
        (0..6).for_each(|i| g.server.endless(i, true));
        let share: f32 = share.parse().unwrap_or(1.);
        let him = g.server.stage().0.iter_mut().find(|a| a.kind == master);
        him.expect("the master is at home").hp *= share;
    }
    let s = g.server.snapshot();
    let him = s.actors.iter().find(|a| a.kind == master).map(|a| a.at);
    let foe = him.unwrap_or(cell(9.75, 8.));
    let pads: Vec<_> = (0..6u32)
        .map(|i| {
            let me = &s.actors[i as usize];
            let (way, far) = ((foe - me.at).normalize_or(Vec2::NEG_Y), foe.distance(me.at));
            let side = way.perp() * if i % 2 == 0 { 1. } else { -1. };
            let (near, most) = if i < 3 { (1.3, 1.9) } else { (7., 9.) };
            let inside = house.site.to_plan(me.at).y / 2. < 12.4;
            let beat = t + i * 17;
            let movement = if !inside {
                (cell(6., 11.6) - me.at).normalize_or_zero()
            } else if far > most {
                way
            } else if far < near {
                (side - way).normalize()
            } else {
                side * 0.5
            };
            let action = match i {
                0 | 1 => Sword,
                2 => Knife,
                3 => Bow,
                _ => Cast(Spell::Orb),
            };
            let pressed = match i {
                0..=2 => far < 2.6 && beat % 45 < 6,
                3 => beat % 100 < 80,
                _ => beat % 90 < 50,
            };
            Pad {
                aim: foe,
                ground: foe,
                movement,
                sprint: far > most + 3.,
                roll: beat % 170 == 0 && far < 4.,
                action: (inside && pressed).then_some(action),
                power: 1 + u8::from(i == 4),
                ..Pad::default()
            }
        })
        .collect();
    g.server.play_step(pads);
}
/// `world/circle/Mine` stands in a teleport circle, with these words after it: `by:3:-1` that far
/// from its middle, `cast:1.5` so many seconds after a tablet was taken in hand, which is past the
/// arrival from 3 on, `to:Abbey` for another goal, `party` with five others around, `other` if
/// somebody else casts and the player looks on, `broke:0.2` so long after a step ended the cast,
/// and `knows:Castle+Mine` for the circles on the map.
fn circle(g: &mut Range, spec: &str, t: u32) {
    const ROUND: [[f32; 2]; 5] = [
        [1.4, 1.],
        [-1.7, 0.5],
        [0.5, -2.],
        [-1.3, -1.5],
        [2.6, -0.7],
    ];
    let find = |name: &str| {
        let c = CIRCLES.iter().position(|c| c.name == name);
        c.expect("a circle in circles.txt")
    };
    let words: Vec<&str> = spec.split('/').collect();
    let word = |key: &str| words.iter().find_map(|w| w.strip_prefix(key));
    let seconds = |key: &str| word(key).map_or(0., |v| v.parse::<f32>().unwrap());
    let (here, to) = (find(words[0]), find(word("to:").unwrap_or(words[0])));
    let (party, who) = (
        words.contains(&"party"),
        usize::from(words.contains(&"other")),
    );
    let still = [Pad::default(); 6];
    if t > 0 {
        g.server.play_step(still);
        return;
    }
    let by = word("by:").and_then(numbers).unwrap_or(vec![1.9, 0.5]);
    let at = CIRCLES[here].at + Vec2::new(by[0], by[1]);
    let known = word("knows:").map_or(u32::MAX, |all| all.split('+').map(|n| 1 << find(n)).sum());
    let (actors, play) = g.server.stage();
    for (i, f) in play.fighters.iter_mut().take(6).enumerate() {
        let off = match i {
            0 => Vec2::ZERO,
            1 if who == 1 => Vec2::new(-1.7, 0.4),
            _ if party => ROUND[i - 1].into(),
            _ => continue,
        };
        (actors[i].at, actors[i].lift) = (at + off, WORLD.stand(at + off, 0.));
        actors[i].dir = if i == who {
            Vec2::Y
        } else {
            -off.normalize_or(Vec2::NEG_Y)
        };
        (f.circles, f.endless, f.party) = (known, true, u32::from(party && i >= who));
        let tablets = CIRCLES.iter().map(|c| items::Thing::new(c.tablet));
        f.gear.pack.extend(tablets);
    }
    let (cast, broke) = (
        (seconds("cast:") * 60.) as u32,
        (seconds("broke:") * 60.) as u32,
    );
    for tick in 0..cast + broke {
        let mut pads = still;
        if tick == 0 {
            let tablet = CIRCLES[to].tablet;
            pads[who].pick = Some(items::Pick::Travel { tablet, party });
        }
        if tick >= cast {
            pads[who].movement = Vec2::NEG_X;
        }
        g.server.play_step(pads);
    }
    let me = g.server.snapshot().actors[0].lift;
    g.frame.cam.lift = me;
}
/// `world/53/90` looks at the place x 53, z 90 of the world, with the player there. A third number
/// is the height to stand at. `/off` at the end takes all roofs off.
pub fn scene(g: &mut Range, name: &str, t: u32) -> bool {
    if let Some(spec) = name.strip_prefix("shot/") {
        shot(g, spec, t);
        return true;
    }
    if let Some(spec) = name.strip_prefix("novas/") {
        novas(g, spec, t);
        return true;
    }
    if name == "arcanes" {
        arcanes(g, t);
        return true;
    }
    if name == "chains/6" {
        chains(g, t);
        return true;
    }
    if name == "chains/mixed" {
        mixed(g, t);
        return true;
    }
    if let Some(kind) = name.strip_prefix("meet/") {
        meet(g, kind, t);
        return true;
    }
    if let Some(spec) = name
        .strip_prefix("ward/")
        .or_else(|| name.strip_prefix("world/ward/"))
    {
        ward(g, spec, t);
        return true;
    }
    if name == "wards" {
        wards(g, t);
        return true;
    }
    if name == "trio" {
        trio(g, t);
        return true;
    }
    if name == "fires" {
        fires(g, t);
        return true;
    }
    if let Some(spec) = name.strip_prefix("swing/") {
        swing(g, spec, t);
        return true;
    }
    if let Some(spec) = name.strip_prefix("act/") {
        act(g, spec, t);
        return true;
    }
    if let Some(share) = name.strip_prefix("town/mansion/fight/") {
        hunt(g, share, t);
        return true;
    }
    if let Some(spec) = name.strip_prefix("town/castle/live/") {
        court(g, spec, t);
        return true;
    }
    if let Some(spec) = name.strip_prefix("town/") {
        town(g, spec);
        return true;
    }
    if let Some(spec) = name.strip_prefix("walk/") {
        walk(g, spec, t);
        return true;
    }
    if let Some(spec) = name.strip_prefix("world/circle/") {
        circle(g, spec, t);
        return true;
    }
    if let Some(spec) = name
        .strip_prefix("bolt/")
        .or_else(|| name.strip_prefix("world/bolt/"))
    {
        bolt(g, spec, t);
        return true;
    }
    if let Some(spec) = name
        .strip_prefix("burst/")
        .or_else(|| name.strip_prefix("world/burst/"))
    {
        burst(g, spec, t);
        return true;
    }
    if let Some(spec) = name
        .strip_prefix("cure/")
        .or_else(|| name.strip_prefix("world/cure/"))
    {
        cure(g, spec, t);
        return true;
    }
    if let Some(kind) = name.strip_prefix("cures/") {
        cures(g, kind, t);
        return true;
    }
    if let Some(spec) = name.strip_prefix("world/nova/") {
        novas(g, spec, t);
        return true;
    }
    if name.starts_with("world/cast/") || name.starts_with("world/look/") {
        return false;
    }
    if let Some(spec) = name.strip_prefix("world/") {
        let mut parts = spec.split('/').filter_map(|v| v.parse().ok());
        let at = Vec2::new(parts.next().unwrap_or(0.), parts.next().unwrap_or(0.));
        let height = parts.next().unwrap_or(0.);
        put(g, 0, at, WORLD.stand(at, height));
        return true;
    }
    if name == "tour" {
        tour(g, t);
        return true;
    }
    if let Some((x, y)) = name.strip_prefix("rows/").and_then(|s| s.split_once('/')) {
        let at = Vec2::new(x.parse().unwrap(), y.parse().unwrap());
        g.server.stage().0[0].at = at;
        return true;
    }
    if let Some(spec) = name.strip_prefix("lay/") {
        if t == 0 {
            let (actors, play) = g.server.stage();
            let ids: Vec<_> = spec.split('+').collect();
            let wide = ids.len().div_ceil(3).max(1);
            play.items = (ids.iter().enumerate())
                .map(|(i, id)| items::Loose {
                    thing: items::Thing::new(items::index(id).unwrap()),
                    at: actors[0].at
                        + Vec2::new(
                            ((i % wide) as f32 - (wide - 1) as f32 / 2.) * 0.8,
                            0.8 * (i / wide + 1) as f32,
                        ),
                    lift: actors[0].lift,
                })
                .collect();
        }
        g.server.play_step([Pad::default(); 2]);
        return true;
    }
    let Some(spec) = name.strip_prefix("line") else {
        return false;
    };
    let (spec, mode) = spec.split_once('%').unwrap_or((spec, ""));
    let (spec, act) = spec.split_once('@').unwrap_or((spec, ""));
    let mut parts = spec.split('/');
    let dir = match parts.next() {
        Some("-back") => Vec2::NEG_Y,
        Some("-side") => Vec2::X,
        Some("-left") => Vec2::NEG_X,
        _ => Vec2::Y,
    };
    let outfits: Vec<&str> = parts.collect();
    let mut act = act.split('.');
    let gesture = Hand {
        action: act.next().and_then(action),
        age: act.next().map_or(8, |n| n.parse().unwrap()),
        release: act.next().map_or(0, |n| n.parse().unwrap()),
        power: 1,
        ..Hand::default()
    };
    if t == 0 {
        let (actors, play) = g.server.stage();
        actors.truncate(6);
        play.items.clear();
        for (i, (a, f)) in actors.iter_mut().zip(&mut play.fighters).enumerate() {
            a.at = Vec2::new(PLACES[i] * 1.15, -0.7);
            if mode == "swim" {
                a.at = Vec2::new(PLACES[i] * 0.9 + 0.6, -4.);
            }
            a.dir = dir;
            a.hp = 100.;
            f.gear = Default::default();
            f.depth = 0.;
        }
        for i in 0..6 {
            let outfit = outfits.get(i % outfits.len().max(1)).copied();
            for id in outfit.unwrap_or("").split('+').filter(|id| !id.is_empty()) {
                g.server.equip(i, id);
            }
        }
    }
    if matches!(mode, "down" | "dead") {
        for a in g.server.stage().0.iter_mut() {
            a.hp = if mode == "dead" || t < 2 { 0. } else { 100. };
        }
        g.server.play_step([Pad::default(); 2]);
        return true;
    }
    let (actors, play) = g.server.stage();
    for (a, f) in actors.iter_mut().zip(&mut play.fighters) {
        f.gesture = gesture;
        f.chop_reach = 1.32;
        f.aim = Vec2::ZERO;
        a.locomotion = dir;
        match mode {
            "walk" => (a.speed, a.stride) = (1., 1.1 + t as f32 * 0.1),
            "run" => (a.speed, a.stride) = (1.66, 1.3 + t as f32 * 0.14),
            "roll" => (f.roll, f.roll_dir) = (8 + t % 16, dir),
            "crouch" => f.reaching = 11,
            "wet" => f.wet = 3.6,
            "burn" => (a.heat, a.heat_power) = (0.7, 2),
            "frozen" => f.frozen = 1.,
            "heal" => (a.heal, a.heal_power) = (1., 2),
            "swim" => f.depth = 1.5,
            _ => {}
        }
    }
    true
}
