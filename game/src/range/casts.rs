//! Capture scenes for casts that are gathered or held.
//!
//! `cast/Push*3%full` gathers a Push and lets go. Modes, joined with `+`:
//! `tap`, `half`, `full` set how long it gathers, `stop` rolls out of it at two thirds,
//! `out` lets a held spell run out of runes, `grass`, `path` and `water` set the place,
//! `at:140:-195` casts out in the world, with `world/` before `cast/`,
//! `cape` puts a cape on the caster, `human:3` takes another body, `walk` walks all the time,
//! `met:2` puts that body in the way, dressed as the caster, `near` puts it closer,
//! `three` lets the neighbours cast too, `keep` holds a Frost, `frozen:40` freezes the one in the way
//! at that tick, `thaw:80` heats them then, `calm` casts nothing.
//! Of the one in the way: `face:90` turns him by that much from the caster, `runs` lets him run that way,
//! `casts` lets him gather a Push, `guard` holds a shield up, `wet` has him wet. `from:180` casts from another side.
//! `foe:Beam*2` lets him cast that too, or hold up `Guard`, `Wall` or `Dome`. `many` are three against three.
//! Works for Push, Gust, Vortex, Bolt, Fire, Inferno, Ice, Lance and Frost.
use bellward_effects::{
    Range,
    sim::{
        Action::{Block, Cast},
        Pad, Spell, WORLD, items, rules,
    },
};
use bevy::math::Vec2;

const START: u32 = 10;

pub fn scene(g: &mut Range, name: &str, t: u32) -> bool {
    let spec = name
        .strip_prefix("cast/")
        .or_else(|| name.strip_prefix("world/cast/"));
    let Some(spec) = spec else {
        return false;
    };
    let (spec, mode) = spec.split_once('%').unwrap_or((spec, ""));
    let (name, power) = spec
        .split_once('*')
        .map_or((spec, 1), |(n, p)| (n, p.parse().unwrap()));
    let has = |m: &str| mode.split('+').any(|x| x == m);
    let spell = match name {
        "Push" => Spell::Push,
        "Gust" => Spell::Gust,
        "Vortex" => Spell::Vortex,
        "Fire" => Spell::Fire,
        "Inferno" => Spell::Inferno,
        "Ice" => Spell::Ice,
        "Lance" => Spell::Lance,
        "Frost" => Spell::Flash,
        _ => Spell::Spark,
    };
    // `at:140:-195` casts there, out in the world.
    let place = mode.split('+').find_map(|m| {
        let (x, z) = m.strip_prefix("at:")?.split_once(':')?;
        Some(Vec2::new(x.parse().ok()?, z.parse().ok()?))
    });
    let (me, way) = if let Some(at) = place {
        (at, Vec2::new(1., -0.12))
    } else if has("water") {
        (Vec2::new(1.2, -1.9), Vec2::NEG_Y)
    } else if has("path") {
        (Vec2::new(-2.6, 0.9), Vec2::new(1., -0.1))
    } else {
        (Vec2::new(-4.2, 4.1), Vec2::new(1., -0.12))
    };
    let degrees = |m: &str| -> Option<f32> {
        (mode.split('+')).find_map(|x| x.strip_prefix(m)?.parse::<f32>().ok())
    };
    let middle = me + way * 4.4;
    let (me, way) = degrees("from:").map_or((me, way), |turn| {
        let way = Vec2::from_angle(turn.to_radians()).rotate(way);
        (middle - way * 4.4, way)
    });
    let foe = me + way * if has("near") { 2.2 } else { 4.4 };
    // `foe:Fire*2`: what the one in the way does meanwhile. Shields are up before, `early` starts anything before.
    let foe_spell = (mode.split('+'))
        .find_map(|x| x.strip_prefix("foe:"))
        .map(|x| {
            let (name, power) = x
                .split_once('*')
                .map_or((x, 1), |(n, p)| (n, p.parse().unwrap()));
            let spell = match name {
                "Guard" => Spell::Shield,
                "Wall" => Spell::Wall,
                "Dome" => Spell::Dome,
                "Beam" => Spell::Beam,
                "Fire" => Spell::Fire,
                "Ice" => Spell::Ice,
                "Lance" => Spell::Lance,
                _ => Spell::Spark,
            };
            (spell, power)
        });
    let n = g.server.snapshot().balance();
    if t == 0 {
        let (actors, play) = g.server.stage();
        // Out in the world everybody is needed.
        if place.is_none() {
            actors.truncate(6);
        }
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = Vec2::new(16., 10. + i as f32);
            a.hp = 100.;
        }
        actors[0].at = me;
        if !has("water") {
            // Who runs starts earlier on his way, so that it meets him in the middle of it.
            let looks = Vec2::from_angle(degrees("face:").unwrap_or(0.).to_radians()).rotate(-way);
            actors[1].at = foe - looks * degrees("lead:").unwrap_or(0.);
        }
        if place.is_some() {
            for a in actors.iter_mut().take(2) {
                a.lift = WORLD.stand(a.at, 0.);
            }
            g.frame.cam.lift = actors[0].lift;
        }
        if has("three") {
            actors[1].at = me + Vec2::new(3.2, -2.2);
        }
        let f = &mut play.fighters[0];
        f.endless = !has("out");
        f.gear.equip(items::index("G02").unwrap());
        f.gear.book = items::PAGES.map(items::Page::new).to_vec();
        let number = |m: &str| -> Option<usize> {
            (mode.split('+')).find_map(|x| x.strip_prefix(m)?.parse().ok())
        };
        if has("cape") {
            f.gear.equip(items::index("O03").unwrap());
        }
        f.human = number("human:").unwrap_or(f.human);
        if let Some(human) = number("met:") {
            play.fighters[1].human = human;
            // Without armor its own clothes show.
            play.fighters[1].gear = play.fighters[0].gear.clone();
        }
        if has("guard") {
            let f = &mut play.fighters[1];
            f.gear.equip(items::index("B01").unwrap());
            f.gear.equip(items::index("H03").unwrap());
        }
        play.fighters[1].endless = true;
        if foe_spell.is_some() {
            let f = &mut play.fighters[1];
            f.gear.equip(items::index("G02").unwrap());
            f.gear.book = items::PAGES.map(items::Page::new).to_vec();
        }
        if has("many") {
            // Two rows against each other, all with the same spell.
            for i in 2..6 {
                let side = way.perp() * [1.5, 1.5, -1.5, -1.5][i - 2];
                actors[i].at = side + if i % 2 == 0 { me } else { foe };
                let book = play.fighters[0].gear.clone();
                (play.fighters[i].gear, play.fighters[i].endless) = (book, true);
            }
            play.fighters[1].gear = play.fighters[0].gear.clone();
        }
        if has("wet") {
            play.fighters[1].wet = 5.;
        }
        if has("pair") {
            // A dry one beside the one in the way.
            actors[2].at = actors[1].at + way * 1.3 + way.perp() * 0.5;
            play.fighters[2].human = 5;
            play.fighters[2].gear = play.fighters[0].gear.clone();
        }
        let f = &mut play.fighters[0];
        if has("out") {
            // Two payments and no more.
            let cost = n.rune_cost(power);
            for place in &mut f.gear.pack {
                place.runes = place.runes.map(|_| 2 * cost);
            }
        }
    }
    let tick = |m: &str| -> Option<u32> {
        (mode.split('+')).find_map(|x| x.strip_prefix(m)?.parse().ok())
    };
    if tick("frozen:") == Some(t) {
        g.server.stage().1.fighters[1].frozen = 1.2;
    }
    if tick("thaw:") == Some(t) {
        let a = &mut g.server.stage().0[1];
        (a.heat, a.heat_power) = (2., 1);
    }
    let cast = n.cast_ticks(Spell::Orb, power);
    let hold = match spell {
        Spell::Push if has("tap") => 1,
        Spell::Push if has("half") => n.holding.push / 2,
        Spell::Push => n.holding.push + 16,
        Spell::Gust => n.holding.gust + 2 * rules::ECHO_TICKS + 25,
        Spell::Vortex => cast + 245,
        Spell::Fire => 70,
        Spell::Inferno => 42,
        Spell::Ice => 80,
        Spell::Flash if has("keep") => 150,
        Spell::Flash => 12,
        _ => cast + 1,
    };
    let full = match spell {
        Spell::Push => n.holding.push,
        Spell::Gust => n.holding.gust,
        _ => cast,
    };
    let hold = if has("stop") { full * 2 / 3 } else { hold };
    let end = START + hold;
    let roll = has("stop") && t == end;
    let me = g.server.snapshot().actors[0].at;
    let ground = if has("water") {
        me + way * 3.6
    } else {
        foe - way
    };
    let pad = Pad {
        aim: if roll { me + way } else { foe },
        ground,
        action: (!has("calm") && (START..end).contains(&t)).then_some(Cast(spell)),
        power,
        roll,
        movement: if roll {
            Vec2::new(-0.4, 0.7)
        } else if has("walk") {
            Vec2::new(0.8, 0.3)
        } else {
            Vec2::ZERO
        },
        ..Pad::default()
    };
    let he = g.server.snapshot().actors[1].at;
    let looks = Vec2::from_angle(degrees("face:").unwrap_or(0.).to_radians()).rotate(-way);
    let rival = Pad {
        aim: he + 4. * looks,
        ground: if foe_spell.is_some() {
            he.lerp(me, 0.45)
        } else {
            me - Vec2::X * 2.
        },
        action: if let Some((s, _)) = foe_spell {
            let shield = matches!(s, Spell::Shield | Spell::Wall | Spell::Dome);
            let from = if shield || has("early") { 0 } else { START };
            let held = shield || matches!(s, Spell::Beam | Spell::Fire | Spell::Ice);
            let to = if held {
                end + 60
            } else {
                from + n.cast_ticks(s, 1) + 1
            };
            (from..to).contains(&t).then_some(Cast(s))
        } else if has("casts") {
            Some(Cast(Spell::Push))
        } else if has("guard") {
            Some(Block)
        } else {
            (has("three") && (START..end).contains(&t)).then_some(Cast(spell))
        },
        power: foe_spell.map_or(power, |f| f.1),
        movement: if has("runs") { looks } else { Vec2::ZERO },
        ..Pad::default()
    };
    let mut pads = vec![pad, rival];
    if has("many") {
        for i in 1..6 {
            let on = way * if i % 2 == 0 { 4.4 } else { -4.4 };
            let goal = g.server.snapshot().actors[i].at + on;
            let action = pads[0].action;
            let one = Pad {
                aim: goal,
                ground: goal,
                power,
                action,
                ..Pad::default()
            };
            if i == 1 {
                pads[1] = one
            } else {
                pads.push(one)
            }
        }
    }
    g.server.play_step(pads);
    true
}
