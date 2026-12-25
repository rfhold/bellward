//! Capture scenes for the rules. Names start with `rule-`. These scenes pay for their spells.
use crate::{
    grounds::Session,
    ui::layout::{Screen, Spot},
};
use bellward_effects::{
    Range,
    sim::{
        Action::{self, Cast},
        Gear, Pad,
        Spell::*,
        items::{self, Page, Pick, Shelf, Thing},
        play::Find,
    },
};
use bevy::math::Vec2;

fn thing(id: &str) -> Thing {
    Thing::new(items::index(id).unwrap())
}
/// Runes, a book in hand with every page, and one stack of potions.
fn outfit(gear: &mut Gear) {
    gear.equip(items::index("G02").unwrap());
    gear.book = items::PAGES.map(|(id, _)| Page::new(id)).to_vec();
    gear.equip(items::index("T01").unwrap());
}
pub fn scene(p: &mut Session, g: &mut Range, name: &str, t: u32) -> bool {
    let Some(name) = name.strip_prefix("rule-") else {
        return false;
    };
    let foe = g.server.snapshot().actors[1].at;
    let me = g.server.snapshot().actors[0].at;
    let mut pad = Pad {
        aim: foe,
        ground: foe,
        power: 1,
        ..Pad::default()
    };
    let mut rival = Pad {
        aim: me,
        ground: me,
        power: 1,
        ..Pad::default()
    };
    let mut show = false;
    if t == 0 {
        p.hud = true;
        p.slots = [0, 1, 6, 4, 5];
        let (actors, play) = g.server.stage();
        outfit(&mut play.fighters[0].gear);
        actors[2].hp = 100.;
    }
    // Queue `level` runes on a key, then hold a spell from `from` to `to`.
    let cast =
        |p: &mut Session, pad: &mut Pad, key: usize, spell, level: u8, from: u32, to: u32| {
            let first = from.saturating_sub(12 * u32::from(level) + 4);
            if t >= first && t < from && (t - first) % 12 == 0 && (t - first) / 12 < level.into() {
                p.queue(key);
            }
            if t == from {
                p.queued = None;
            }
            if (from..to).contains(&t) {
                (pad.action, pad.power) = (Some(Cast(spell)), level);
            }
        };
    if let Some((what, level)) = name.strip_prefix("held-").and_then(|n| n.split_once('-')) {
        held(p, g, what, level, t);
        return true;
    }
    if let Some((what, how)) = name.strip_prefix("keep-").and_then(|n| n.split_once('-')) {
        keep(p, g, what, how, t);
        return true;
    }
    if let Some((what, level)) = name.strip_prefix("cast-").and_then(|n| n.split_once('-')) {
        grow(p, g, what, level, t);
        return true;
    }
    if let Some((what, how)) = name.strip_prefix("own-").and_then(|n| n.split_once('-')) {
        alone(p, g, what, how, t);
        return true;
    }
    match name {
        "bolts" => {
            cast(p, &mut pad, 1, Spark, 1, 20, 66);
            cast(p, &mut pad, 1, Spark, 2, 110, 160);
            cast(p, &mut pad, 1, Spark, 3, 225, 298);
        }
        "beam-out" => {
            if t == 0 {
                g.server.stage().1.fighters[0].gear.pack[0].runes[0] = 3;
            }
            cast(p, &mut pad, 0, Beam, 1, 20, 230);
            cast(p, &mut pad, 0, Orb, 1, 260, 262);
        }
        "nova" => {
            if t == 0 {
                g.server.stage().0[1].at = Vec2::new(2.3, -0.3);
            }
            cast(p, &mut pad, 0, Nova, 2, 32, 290);
        }
        "mend" => {
            if t == 0 {
                let actors = g.server.stage().0;
                actors[1].at = Vec2::new(1.9, -0.3);
                (actors[0].hp, actors[1].hp) = (25., 20.);
            }
            cast(p, &mut pad, 3, Mend, 1, 20, 260);
        }
        "vortex" => {
            if t == 0 {
                p.slots[4] = 5;
            }
            pad.ground = Vec2::new(4., 0.4);
            pad.aim = pad.ground;
            cast(p, &mut pad, 4, Vortex, 1, 20, 230);
        }
        "push" => {
            cast(p, &mut pad, 4, Push, 1, 20, 21);
            if t == 95 {
                let (actors, _) = g.server.stage();
                actors[1].at = Vec2::new(3.6, -0.4);
            }
            cast(p, &mut pad, 4, Push, 1, 210, 268);
        }
        "gust" => {
            if t == 0 {
                g.server.stage().0[1].at = Vec2::new(1.9, -0.3);
            }
            cast(p, &mut pad, 4, Gust, 1, 20, 190);
        }
        "guard" => {
            if t == 0 {
                p.slots[2] = 3;
                g.server.equip(1, "A05");
                g.server.stage().0[1].at = Vec2::new(1.7, -0.2);
            }
            cast(p, &mut pad, 2, Shield, 1, 20, 260);
            rival.action = (t > 50 && t < 200).then_some(Action::Sword);
        }
        "shield" => {
            if t == 0 {
                g.server.equip(0, "H02");
                g.server.equip(0, "A01");
                g.server.equip(1, "A04");
                g.server.stage().0[1].at = Vec2::new(1.5, -0.2);
            }
            pad.action = (t > 10).then_some(Action::Block);
            rival.action = (t > 30 && t < 190).then_some(Action::Sword);
        }
        "dome" => {
            if t == 0 {
                p.slots[2] = 3;
            }
            cast(p, &mut pad, 2, Dome, 1, 20, 260);
            rival.action = (t > 50).then_some(Cast(Orb));
        }
        "pages" => {
            if t == 0 {
                p.slots[2] = 2;
                let mut last = Page::new("X02");
                last.uses = 2;
                g.server.stage().1.fighters[0].gear.book[1] = last;
            }
            show = true;
            cast(p, &mut pad, 2, Strike, 1, 40, 41);
            cast(p, &mut pad, 2, Strike, 1, 130, 131);
            cast(p, &mut pad, 2, Strike, 1, 220, 221);
        }
        "pack" => {
            if t == 0 {
                let gear = &mut g.server.stage().1.fighters[0].gear;
                gear.pack
                    .extend(["G04", "A03", "K02", "U05", "U06", "T02"].map(thing));
                gear.pack[2].pages = vec![Page::new("X01"), Page::new("X06"), Page::new("X03")];
                gear.pack.push(thing("X05"));
            }
            show = true;
            let from = Shelf::Held;
            pad.pick = match t {
                60 => Some(Pick::Unshelve { from, page: 0 }),
                110 => Some(Pick::Shelve {
                    place: 8,
                    into: Shelf::Packed(2),
                }),
                160 => Some(Pick::DropRunes(6)),
                210 => Some(Pick::Wear(3)),
                _ => None,
            };
        }
        "logs" | "stones" => {
            let wood = name == "logs";
            if t == 0 {
                let id = if wood { "I01" } else { "I02" };
                g.server.equip(0, id);
                let target = if wood { 6 } else { 7 };
                // The item rows would hide the pieces.
                g.server.stage().1.items.clear();
                g.server.stage().0[target].hp = if wood { 30. } else { 78. };
            }
            show = true;
            let play = g.server.snapshot().play.as_ref().unwrap();
            let target = g.server.snapshot().actors[if wood { 6 } else { 7 }];
            if target.hp > 0. {
                pad.aim = target.at;
                pad.movement = target.at - me;
                let tool = if wood { Action::Axe } else { Action::Pick };
                pad.action = Some(tool);
            } else {
                // Walk to what lies nearest and take it.
                let way = play.chunks().min_by(|a, b| {
                    let far = |p: &Vec2| p.distance(me);
                    far(a).total_cmp(&far(b))
                });
                if let Some(way) = way.map(|at| at - me).filter(|_| t < 330) {
                    pad.aim = me + way.normalize_or(Vec2::X) * 3.;
                    pad.movement = way.normalize_or_zero() * (way.length() / 0.5).min(1.);
                    let chunk = matches!(play.within_reach(me), Some(Find::Chunk(_)));
                    pad.pickup = way.length() < 0.8 && chunk && t % 30 == 0;
                }
                let logs = play.fighters[0].gear.pack.iter();
                let id = items::index(if wood { "U05" } else { "U06" }).unwrap();
                let place = logs.enumerate().find(|(_, t)| t.item == id).map(|(i, _)| i);
                if t >= 340 && t % 24 == 0 {
                    pad.pick = place.map(Pick::DropPack);
                }
            }
        }
        "self" => {
            if t == 0 {
                let (actors, play) = g.server.stage();
                actors[0].hp = 30.;
                play.fighters[0].wet = 5.;
            }
            for (key, level, at) in [(4, 1, 40), (3, 2, 120), (3, 3, 215), (0, 1, 290)] {
                cast(p, &mut pad, key, Beam, level, at, at);
                if t == at {
                    pad.own = Some(p.slots[key]);
                    pad.power = level;
                    p.queued = None;
                }
            }
        }
        "stamina" => {
            pad.movement = Vec2::from_angle(-0.6 + t as f32 * 0.012);
            pad.aim = me + pad.movement * 5.;
            pad.sprint = t < 60;
            pad.roll = t >= 80 && t % 44 == 0;
            if t > 270 {
                pad.movement = Vec2::ZERO;
            }
        }
        "ring" => {
            if t == 0 {
                g.server.equip(0, "P08");
            }
            pad.ring = (t == 30 || t == 200 || t == 345).then_some(0);
            pad.ground = me + Vec2::new(if t < 300 { 3. } else { -3. }, 0.);
        }
        _ => {}
    }
    p.screen = show.then_some(Screen::Pack);
    p.hover = None::<Spot>;
    g.server.play_step([pad, rival]);
    p.listen(g);
    p.age(1. / 60.);
    true
}

/// `rule-held-SPELL-LEVEL`: first burst at 30, held to 250, one hit from the right.
/// The level `9` stands for level 1 with runes for a few seconds only.
fn held(p: &mut Session, g: &mut Range, what: &str, level: &str, t: u32) {
    let spell = match what {
        "nova" => Nova,
        "burst" => Burst,
        "frost" => Flash,
        "mend" => Mend,
        _ => Revive,
    };
    let level: u8 = level.parse().unwrap_or(1);
    let out = level == 9;
    let level = if out { 1 } else { level };
    let me = g.server.snapshot().actors[0].at;
    if t == 0 {
        p.hud = false;
        g.server.stage().1.items.clear();
        g.server.stage().0[1].at = me + Vec2::new(2.3, 0.5);
        if out {
            let runes = &mut g.server.stage().1.fighters[0].gear.pack[0].runes;
            runes[spell.element()] = 2;
        }
    }
    let foe = g.server.snapshot().actors[1].at;
    let actors = g.server.stage().0;
    for a in &mut actors[1..5] {
        a.hp = a.hp.max(60.);
    }
    let mut pad = Pad {
        aim: me + Vec2::new(3., 0.8),
        ground: foe,
        power: level,
        ..Pad::default()
    };
    if (18..250).contains(&t) {
        pad.action = Some(Cast(spell));
    }
    let rival = Pad {
        aim: me,
        ground: me,
        power: 1,
        action: (t == 150).then_some(Cast(Spark)),
        ..Pad::default()
    };
    g.server.play_step([pad, rival]);
    p.listen(g);
    p.age(1. / 60.);
}

fn bare(p: &mut Session, g: &mut Range) -> Vec2 {
    p.hud = false;
    g.server.stage().1.items.clear();
    g.server.snapshot().actors[0].at
}
fn finish(p: &mut Session, g: &mut Range, pads: [Pad; 2]) {
    g.server.play_step(pads);
    p.listen(g);
    p.age(1. / 60.);
}
/// `rule-keep-SHIELD-LEVEL`: raised at 10, one hit near 90, quick hits from 150, lowered at 250.
/// Level `9` is a tap.
fn keep(p: &mut Session, g: &mut Range, what: &str, how: &str, t: u32) {
    let spell = match what {
        "guard" => Shield,
        "wall" => Wall,
        _ => Dome,
    };
    let me = g.server.snapshot().actors[0].at;
    if t == 0 {
        bare(p, g);
        g.server.stage().0[1].at = me + Vec2::new(4.3, 0.9);
    }
    let foe = g.server.snapshot().actors[1].at;
    let level: u8 = how.parse().unwrap_or(1);
    let until = if level == 9 { 13 } else { 250 };
    let mut pad = Pad {
        aim: foe,
        ground: me + (foe - me).normalize() * 2.2,
        power: if level == 9 { 1 } else { level },
        ..Pad::default()
    };
    pad.action = (10..until).contains(&t).then_some(Cast(spell));
    let hits = level != 9 && (t == 62 || (125..215).contains(&t));
    let rival = Pad {
        aim: me + Vec2::new(0., if t > 170 { 0.5 } else { 0. }),
        ground: me,
        power: 1,
        action: hits.then_some(Cast(Orb)),
        ..Pad::default()
    };
    finish(p, g, [pad, rival]);
}
/// `rule-cast-SPELL-LEVEL`: from the first tick at 10 to the shot. Level `9` is a level 3 cast
/// that a roll breaks off at 60.
fn grow(p: &mut Session, g: &mut Range, what: &str, level: &str, t: u32) {
    let spell = if what == "orb" { Orb } else { Lance };
    let me = g.server.snapshot().actors[0].at;
    if t == 0 {
        bare(p, g);
        g.server.stage().0[1].at = me + Vec2::new(5.2, 1.4);
    }
    let foe = g.server.snapshot().actors[1].at;
    let level: u8 = level.parse().unwrap_or(1);
    let pad = Pad {
        aim: if t < 84 { foe } else { me + Vec2::X },
        ground: foe,
        power: level.min(3),
        action: (10..14).contains(&t).then_some(Cast(spell)),
        roll: level == 9 && t == 60,
        ..Pad::default()
    };
    finish(p, g, [pad, Pad::default()]);
}
/// `rule-own-ELEMENT-LEVEL`: cast on oneself at 10. A trailing `w` starts in wet clothes.
fn alone(p: &mut Session, g: &mut Range, what: &str, how: &str, t: u32) {
    let element = match what {
        "fire" => 1,
        "life" => 4,
        _ => 5,
    };
    let wet = how.ends_with('w');
    let level: u8 = how.trim_end_matches('w').parse().unwrap_or(1);
    let me = g.server.snapshot().actors[0].at;
    if t == 0 {
        bare(p, g);
        let (actors, play) = g.server.stage();
        actors[0].hp = 30.;
        play.fighters[0].wet = if wet { 5. } else { 0. };
    }
    if t == 10 {
        let (actors, play) = g.server.stage();
        if !wet {
            // Something for the element to do.
            match element {
                1 => actors[0].chill = 0.05,
                5 => play.fighters[0].wet = 0.001,
                _ => {}
            }
        }
    }
    let pad = Pad {
        aim: me + Vec2::new(3., 0.8),
        own: (t == 10).then_some(element),
        power: level,
        ..Pad::default()
    };
    finish(p, g, [pad, Pad::default()]);
}
