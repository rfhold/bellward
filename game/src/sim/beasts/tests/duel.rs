//! How the strong with a `Style` move and choose, see `duel.rs`.
use super::{
    super::duel::{Plan, SWINGS},
    minds::Wild,
    *,
};

use crate::sim::ails::Ail;

const KINDS: [Beast; 4] = [
    Beast::Troll,
    Beast::Dracula,
    Beast::SpiderQueen,
    Beast::Dragon,
];
/// Ticks in the quickest `Style::sees` of all.
const QUICKEST: usize = 12;

/// Somebody and a boss before them, who have seen each other.
fn meet(kind: Beast, gap: f32, seed: usize) -> Wild {
    let at = vec2(0., 11.);
    let mut w = Wild::new(&[at + Vec2::X * gap], kind, &[at]);
    assert!(w.until(120, |w| w.fights(1)));
    w.wait(seed * 7);
    let mind = w.stage().1.fighters[1].beast.as_mut().unwrap();
    let mind = mind.mind.as_mut().unwrap();
    // Other dice each time.
    (0..seed).for_each(|_| _ = mind.roll());
    w
}
fn plan(w: &Wild) -> Plan {
    w.mind(1).fight.duel.plan
}
/// The blow or spell that it is busy with, and for how long.
fn act(w: &Wild) -> Option<(&'static str, f32)> {
    Some((w.act(1)?, w.mob(1).act?.time))
}

/// With their eyes on their foe they go round them and neither tremble nor spin. Three of them are
/// on their feet all the time. The troll holds his ground instead and lets them come.
#[test]
fn they_go_round_their_foe_and_look_at_them() {
    for kind in KINDS {
        let mut w = meet(kind, 5., 0);
        let (mut idle, mut longest, mut free, mut looks, mut aside) = (0, 0, 0, 0, 0);
        let mut near = 0;
        let (mut shakes, mut turned, mut pause) = (0, 0., 0);
        let mut ways = std::collections::VecDeque::new();
        for tick in 0..60 * 90 {
            // Somebody who stays about, walks in a small circle and stands now and then.
            let round = Vec2::from_angle(tick as f32 / 60.);
            w.pads[0].movement = if tick / 240 % 2 == 0 {
                round
            } else {
                Vec2::ZERO
            };
            let (at, dir) = (w.at(1), w.s.snapshot().actors[1].dir);
            w.tick();
            let p = &w.s.snapshot().actors[1];
            let busy = w.mob(1).act.is_some();
            let (way, to) = (p.at - at, (w.at(0) - p.at).normalize());
            let rests = plan(&w) == Plan::Rest;
            let stands = !busy && way.length() <= 0.004;
            idle = if stands && !rests { idle + 1 } else { 0 };
            longest = longest.max(idle);
            // The pause after a string or a web is meant, but it ends.
            pause = if stands && rests { pause + 1 } else { 0 };
            assert!(pause < 180, "{kind:?} rests for too long");
            if busy {
                ways.clear();
                continue;
            }
            free += 1;
            looks += usize::from(p.dir.dot(to) > 0.8);
            // Nobody goes round somebody far off, or out of breath after a string.
            if w.at(0).distance(p.at) < 7. && plan(&w) != Plan::Rest {
                near += 1;
                aside += usize::from(way.length() > 0.008 && way.normalize().dot(to).abs() < 0.8);
            }
            turned += dir.angle_to(p.dir).abs();
            ways.push_front(way.normalize_or_zero());
            ways.truncate(13);
            // There and back again within a fifth of a second.
            if ways.len() == 13 && ways[0].dot(ways[6]) < -0.5 && ways[6].dot(ways[12]) < -0.5 {
                shakes += 1;
                ways.clear();
            }
        }
        let share = |n: usize| n as f32 / free as f32;
        let aside = aside as f32 / near as f32;
        let spin = turned / (free as f32 * DT);
        println!(
            "{kind:?}: free {free}, still {longest}, looks {:.2}, aside {:.2}, shakes {shakes}, {spin:.2} rad/s",
            share(looks),
            aside
        );
        assert!(share(looks) > 0.85, "{kind:?}");
        // The troll has a test of his own for this.
        let (most, least) = if kind == Beast::Troll {
            (120, 0.)
        } else {
            (60, 0.25)
        };
        assert!(longest < most, "{kind:?} stands about for {longest} ticks");
        assert!(aside >= least, "{kind:?}");
        assert!(shakes <= 1 && spin < 1.5, "{kind:?} {shakes} {spin}");
    }
}

/// He only turns to somebody who goes round him, and hardly leaves his place.
#[test]
fn the_troll_holds_his_ground() {
    let mut w = meet(Beast::Troll, 3., 0);
    let (mut walked, mut looks, mut free) = (0., 0, 0);
    for tick in 0..60 * 120 {
        let (at, side) = (w.at(1), if tick / 400 % 2 == 0 { 1. } else { -1. });
        w.around(0, at, 3.8);
        let to = (at - w.at(0)).normalize();
        let way = w.pads[0].movement;
        w.pads[0].movement = (way - to.perp() * way.dot(to.perp()) * (1. - side)) * 0.5;
        w.tick();
        let p = &w.s.snapshot().actors[1];
        if w.mob(1).act.is_none() {
            free += 1;
            walked += p.at.distance(at);
            looks += usize::from(p.dir.dot((w.at(0) - p.at).normalize()) > 0.7);
        }
    }
    let (walked, looks) = (walked / 2., looks as f32 / free as f32);
    println!("the troll walks {walked:.0} m a minute and looks {looks:.2}");
    assert!((3. ..25.).contains(&walked), "{walked} m a minute");
    assert!(looks > 0.8, "{looks}");
}

/// He gives way to two, and to one never.
#[test]
fn the_troll_steps_back_from_two() {
    for (people, some) in [(1, false), (2, true)] {
        let mut steps = 0;
        let at = vec2(0., 11.);
        let all = [at + vec2(3., 0.9), at + vec2(3., -0.9)];
        let mut w = Wild::new(&all[..people], Beast::Troll, &[at]);
        let mut was = false;
        for tick in 0..60 * 180 {
            let at = w.at(people);
            for i in 0..people {
                w.pads[i] = Pad {
                    aim: at,
                    ground: at,
                    action: ((tick + 20 * i) % 90 < 45).then_some(Action::Sword),
                    movement: (at - w.at(i)).normalize_or_zero() * 0.5,
                    ..Default::default()
                };
            }
            w.tick();
            let now = matches!(w.mind(people).fight.duel.plan, Plan::Step(_));
            steps += u32::from(now && !was);
            was = now;
        }
        println!("{people} before the troll: {steps} steps");
        assert_eq!(steps > 0, some, "{people}: {steps}");
    }
}

/// A raised sword is seen after a moment and not each time, and one behind it not at all.
#[test]
fn nobody_is_read_before_there_is_something_to_see() {
    for kind in KINDS {
        let (mut steps, mut tries) = (0, 0);
        for seed in 0..60 {
            for behind in [false, true] {
                let mut w = meet(kind, 4., seed);
                // Nothing that it still remembers, and nothing that it is busy with.
                assert!(w.until(3600, |w| {
                    let d = &w.mind(1).fight.duel;
                    w.act(1).is_none() && d.plan == Plan::Keep && d.steady == 0
                }));
                let sword = Pad {
                    action: Some(Action::Sword),
                    ..Default::default()
                };
                let mut shown = None;
                for tick in 0..50 {
                    let p = &w.s.snapshot().actors[1];
                    let (at, dir) = (p.at, if behind { -p.dir } else { p.dir });
                    w.seat(0, at + dir * 1.9);
                    w.stage().0[0].dir = -dir;
                    w.pads[0] = Pad {
                        aim: at,
                        ground: at,
                        ..sword
                    };
                    let was = plan(&w);
                    w.tick();
                    let d = &w.mind(1).fight.duel;
                    if d.now() & SWINGS != 0 && shown.is_none() {
                        shown = Some(tick);
                    }
                    // The step back at the end of a feint or a string answers nobody.
                    let own = matches!(was, Plan::Step(_) | Plan::Rest | Plan::In { feint: true });
                    if !own && matches!(d.plan, Plan::Step(_)) {
                        let first = shown.expect("it saw something");
                        assert!(!behind, "{kind:?} sees behind itself");
                        assert!(tick - first >= QUICKEST, "{kind:?} {}", tick - first);
                        steps += 1;
                        break;
                    }
                    if w.act(1).is_some() {
                        break;
                    }
                }
                assert!(!behind || shown.is_none());
                tries += usize::from(!behind && shown.is_some());
            }
        }
        println!("{kind:?} steps away from {steps} of {tries}");
        // The dragon gives way to nobody, and the troll to no single one.
        let some = steps > 0 && steps < tries * 3 / 4;
        let right = if matches!(kind, Beast::Dragon | Beast::Troll) {
            steps == 0
        } else {
            some
        };
        assert!(right, "{kind:?} {steps} of {tries}");
    }
}

/// One to three blows, and then a second in which anybody can hit it.
#[test]
fn a_string_ends_after_three_blows_with_a_pause() {
    for kind in KINDS {
        let mut w = meet(kind, 3., 0);
        let blows = [
            "club",
            "backhand",
            "claw",
            "second claw",
            "leg stab",
            "bite",
            "sweep",
        ];
        let blow = |name: &str| blows.contains(&name);
        let mut lengths = [0; 3];
        let (mut count, mut last, mut since) = (0, None::<(&str, f32)>, 0);
        for _ in 0..60 * 240 {
            w.tick();
            let now = act(&w);
            since += 1;
            let begins = match (now, last) {
                (Some(a), Some(b)) => a.0 != b.0 || a.1 < b.1,
                (now, _) => now.is_some(),
            };
            if begins {
                let (name, _) = now.unwrap();
                if last.is_some() {
                    assert!(blow(name), "{name} of a {kind:?} in a string");
                    count += 1;
                } else {
                    if count > 0 {
                        lengths[count - 1] += 1;
                        assert!(since >= 60, "{kind:?} gives nobody a pause: {since}");
                    }
                    count = usize::from(blow(name));
                }
                assert!(count <= 3, "{kind:?} strikes {count} times");
            }
            if let Some(a) = w.mob(1).act
                && w.mob(1)
                    .model()
                    .hits(a.clip)
                    .last()
                    .is_some_and(|h| a.time <= *h)
            {
                since = 0;
            }
            last = now;
        }
        println!("{kind:?}: strings of one, two and three: {lengths:?}");
        // The queen is away again after a stab or two, and nobody makes a mistake for Dracula.
        let most = match kind {
            Beast::SpiderQueen | Beast::Dracula => 2,
            _ => 3,
        };
        assert!(kind != Beast::Dracula || lengths[2] == 0, "{lengths:?}");
        assert!(
            lengths[..most].iter().all(|n| *n > 0),
            "{kind:?} {lengths:?}"
        );
    }
}

/// Her web is no chain: whoever got free has six seconds, and she looks at them before her one stab.
#[test]
fn a_web_gives_time_to_get_away() {
    let mut w = meet(Beast::SpiderQueen, 4., 0);
    let (mut held, mut since, mut webs, mut longest) = (0, None::<usize>, 0, 0);
    let (mut stabs, mut struck, mut last) = (0, 0, None);
    for _ in 0..60 * 240 {
        w.tick();
        let hangs = w.play().fighters[0].ails.get(Ail::Hold).is_some();
        let now = act(&w);
        let begins = now.is_some_and(|a| last.is_none_or(|b: (&str, f32)| a.0 != b.0 || a.1 < b.1));
        last = now;
        if !hangs {
            held = 0;
            since = since.map(|t| t + 1);
            continue;
        }
        if held == 0 {
            assert!(since.is_none_or(|t| t >= 350), "again after {since:?}");
            (webs, stabs) = (webs + 1, 0);
        }
        (held, since) = (held + 1, Some(0));
        longest = longest.max(held);
        if begins {
            assert!(held >= 60, "{now:?} after {held} ticks");
            stabs += 1;
            struck += 1;
            assert!(stabs == 1, "{now:?} on top");
        }
    }
    println!("{webs} webs, {struck} stabs, {longest} ticks at most");
    assert!(webs > 5 && struck > 2 && longest < 200);
}

/// One quick step, and then something else before the next one.
#[test]
fn nobody_hops_about() {
    for kind in [Beast::Dracula, Beast::SpiderQueen] {
        let mut w = meet(kind, 3., 0);
        let (mut steps, mut since, mut was) = (0, 1000, false);
        for tick in 0..60 * 120 {
            // A sword all the time, right before it.
            w.pads[0] = Pad {
                aim: w.at(1),
                ground: w.at(1),
                action: (tick % 90 < 45).then_some(Action::Sword),
                movement: (w.at(1) - w.at(0)).normalize_or_zero() * 0.5,
                ..Default::default()
            };
            w.tick();
            let steps_now = matches!(plan(&w), Plan::Step(_));
            since = if w.act(1).is_some() { 1000 } else { since + 1 };
            if steps_now && !was {
                assert!(since >= 70, "{kind:?} steps again after {since} ticks");
                (steps, since) = (steps + 1, 0);
            }
            was = steps_now;
        }
        println!("{kind:?}: {steps} quick steps");
        assert!(steps > 10, "{kind:?} {steps}");
    }
}

/// His third claw is for somebody who made a mistake, here with a long spell right before him.
#[test]
fn a_third_claw_is_for_a_mistake() {
    let mut w = meet(Beast::Dracula, 3., 0);
    w.arm(0, &["G04"]);
    w.s.endless(0, true);
    let (mut threes, mut last) = (0, 0);
    for tick in 0..60 * 240 {
        w.pads[0] = Pad {
            aim: w.at(1),
            ground: w.at(1),
            action: (tick % 120 < 100).then_some(Action::Cast(Spell::Beam)),
            ..Default::default()
        };
        w.tick();
        let done = w.mind(1).fight.duel.done;
        threes += u32::from(done == 3 && last == 2);
        last = done;
    }
    println!("{threes} strings of three");
    assert!(threes > 1, "{threes}");
}

/// The troll knows only after a moment that somebody is behind him.
#[test]
fn a_backhand_is_for_somebody_behind() {
    let mut w = meet(Beast::Troll, 3., 0);
    let (mut behind, mut blows, mut last) = (0, 0, None);
    for tick in 0..60 * 120 {
        let p = &w.s.snapshot().actors[1];
        let (at, dir) = (p.at, p.dir);
        if w.act(1).is_none() {
            // Behind him for a second, then before him for two.
            let side = if tick % 180 < 60 { -1. } else { 1. };
            w.seat(0, at + dir * side * 2.2);
        }
        let off = (w.at(0) - at).dot(dir);
        behind = if off < 0. { behind + 1 } else { 0 };
        w.tick();
        let now = w.act(1);
        if now == Some("backhand") && last != now {
            assert!(behind > QUICKEST, "after {behind} ticks");
            blows += 1;
        }
        last = now;
    }
    assert!(blows > 3, "{blows}");
}

/// The back of the hand leads, so the club only comes round to one side. It still hits.
#[test]
fn a_backhand_goes_round_to_the_right() {
    for side in [-1., 1.] {
        let mut w = meet(Beast::Troll, 3., 0);
        let (mut blows, mut hits) = (0, 0);
        for _ in 0..60 * 90 {
            let p = &w.s.snapshot().actors[1];
            let (at, dir) = (p.at, p.dir);
            if w.act(1).is_none() {
                w.seat(0, at + (-dir + dir.perp() * side * 0.6).normalize() * 2.2);
            }
            let was = w.act(1);
            let hp = w.s.snapshot().actors[0].hp;
            w.tick();
            if w.act(1) != Some("backhand") {
                continue;
            }
            blows += u32::from(was != Some("backhand"));
            let p = &w.s.snapshot().actors[1];
            assert!(dir.perp_dot(p.dir) > -0.02, "he turns to his left");
            hits += u32::from(w.s.snapshot().actors[0].hp < hp);
        }
        println!("side {side}: {blows} backhands, {hits} hits");
        assert!(blows > 3 && hits * 2 > blows, "{hits} of {blows}");
    }
}

/// Scripts from before there was a `me.foe` still work, one that presses nothing waits, and one that
/// is wrong leaves the choice to somebody else.
#[cfg(feature = "minds")]
#[test]
fn old_scripts_still_choose() {
    use super::super::boss::Brain;
    let old = "
        local keys, turn, used = { club='left', ['throw ice']='right' }, 0, {}
        while true do
            local best = nil
            for _, move in {'club', 'throw ice'} do
                if table.find(me.available, move) and (not best or (used[move] or -1) < (used[best] or -1)) then best = move end
            end
            if best then press(keys[best]) turn += 1 used[best] = turn end
            wait(0)
        end";
    let view = serde_json::json!({"time":0,"lag":0,"me":{"at":{"x":0,"y":0},"facing":{"x":1,"y":0},"animal":"troll",
        "available":["club","throw ice"],"phase":1,"belt":{},"skills":{},"runes":{},"most_runes":{}}});
    let mut brain = Brain::new(5);
    let picks: Vec<_> = (0..4)
        .map(|t| brain.decide(old, t as f64, &view).ok().unwrap())
        .collect();
    use Button::*;
    assert_eq!(picks, [Left, Right, Left, Right].map(Some));
    assert!(matches!(brain.decide("wait(0)", 5., &view), Ok(None)));
    assert!(brain.decide("error('oops')", 6., &view).is_err());
    assert!(brain.decide("press(", 7., &view).is_err());
}
