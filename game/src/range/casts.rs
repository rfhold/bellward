//! Capture scenes for casts that are gathered or held.
//!
//! `cast/Push*3%full` gathers a Push and lets go. Modes, joined with `+`:
//! `tap`, `half`, `full` set how long it gathers, `stop` rolls out of it at two thirds,
//! `out` lets a held spell run out of runes, `grass`, `path` and `water` set the place,
//! `three` lets the neighbours cast too. Works for Push, Gust, Vortex and Bolt.
use bellward_effects::{
    Range,
    sim::{Action::Cast, Pad, Spell, items, rules},
};
use bevy::math::Vec2;

const START: u32 = 10;

pub fn scene(g: &mut Range, name: &str, t: u32) -> bool {
    let Some(spec) = name.strip_prefix("cast/") else {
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
        _ => Spell::Spark,
    };
    let (me, way) = if has("water") {
        (Vec2::new(1.2, -1.9), Vec2::NEG_Y)
    } else if has("path") {
        (Vec2::new(-2.6, 0.9), Vec2::new(1., -0.1))
    } else {
        (Vec2::new(-4.2, 4.1), Vec2::new(1., -0.12))
    };
    let foe = me + way * 4.4;
    if t == 0 {
        let (actors, play) = g.server.stage();
        actors.truncate(6);
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = Vec2::new(16., 10. + i as f32);
            a.hp = 100.;
        }
        actors[0].at = me;
        if !has("water") {
            actors[1].at = foe;
        }
        if has("three") {
            actors[1].at = me + Vec2::new(3.2, -2.2);
        }
        let f = &mut play.fighters[0];
        f.endless = !has("out");
        f.gear.equip(items::index("G02").unwrap());
        f.gear.book = items::PAGES.map(|(id, _)| items::Page::new(id)).to_vec();
        if has("out") {
            // Two payments and no more.
            let cost = rules::RUNE_COST[usize::from(power) - 1];
            for place in &mut f.gear.pack {
                place.runes = place.runes.map(|_| 2 * cost);
            }
        }
    }
    let cast = rules::CAST_TICKS[usize::from(power) - 1];
    let hold = match spell {
        Spell::Push if has("tap") => 1,
        Spell::Push if has("half") => rules::PUSH_TICKS / 2,
        Spell::Push => rules::PUSH_TICKS + 16,
        Spell::Gust => rules::GUST_TICKS + 2 * rules::ECHO_TICKS + 25,
        Spell::Vortex => cast + 245,
        _ => cast + 1,
    };
    let full = match spell {
        Spell::Push => rules::PUSH_TICKS,
        Spell::Gust => rules::GUST_TICKS,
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
        action: (START..end).contains(&t).then_some(Cast(spell)),
        power,
        roll,
        movement: if roll {
            Vec2::new(-0.4, 0.7)
        } else {
            Vec2::ZERO
        },
        ..Pad::default()
    };
    let rival = Pad {
        aim: me,
        ground: me - Vec2::X * 2.,
        action: (has("three") && (START..end).contains(&t)).then_some(Cast(spell)),
        power,
        ..Pad::default()
    };
    g.server.play_step([pad, rival]);
    true
}
