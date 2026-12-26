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
//! `%stop` rolls out of the cast at three quarters.
//! From the left: Ratcatcher, Hearth Tender, Reed Cutter, Potter, Drover, Ferryman.
use crate::grounds::{FORMS, label};
use bellward_effects::{
    LANTERNS, Range,
    build::{STOREY, TOWN},
    sim::{
        Action, Action::*, Body, Hand, Numbers, Pad, Spell, WORLD, flow, items, teleport::CIRCLES,
    },
};
use bevy::math::Vec2;
use std::sync::{
    Mutex,
    atomic::{AtomicU32, Ordering::Relaxed},
};

const PLACES: [f32; 6] = [0., 1., 2., 3., -2., -1.];

fn action(name: &str) -> Option<Action> {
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
}
/// `town/inn` looks into a building, `town/inn/1` into its upper floor, `town/inn//3/8` with the
/// player 3 m right of and 8 m below its middle. The player stands on the nearest free place there.
fn town(g: &mut Range, spec: &str) {
    let mut parts = spec.split('/');
    let name = parts.next().unwrap();
    let place = TOWN
        .iter()
        .find(|p| p.label == name)
        .expect("a building in town.txt");
    let storey: usize = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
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
    if let Some(spec) = name.strip_prefix("swing/") {
        swing(g, spec, t);
        return true;
    }
    if let Some(spec) = name.strip_prefix("act/") {
        act(g, spec, t);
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
