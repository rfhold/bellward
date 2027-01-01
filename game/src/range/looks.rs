//! Capture scenes for what is small and happens often: blows, steps through the air, an element on oneself.
//!
//! `look/Sword%wear:K03` strikes somebody in a steel cuirass. Before `%`: a weapon or a spell with its power
//! as in `Fire*2`, `own:1*3` for an element on oneself, `blink`, `wisp`, or for a creature the key of a move:
//! `left`, `right`, `space`, `1`, `2`, `3`. Modes, joined with `+`:
//! `as:imp` turns the one who acts into that creature, `foe:crab` the one who is struck,
//! `gear:A03` and `wear:K03` dress them, with `&` between items, `met:2` and `human:3` choose their bodies,
//! `far:4` sets the distance, `from:90` turns both, `path` takes bare ground, `wet` wets who acts,
//! `at:-235:60` goes there, `alone` leaves room for a step, `dry` has who acts cold and not wet,
//! `foe-does:Sword` has the other one do that, a little later, and `spent` breaks the guard of who acts.
//! `comes%foe:imp` lets that creature arrive at tick 90, with `delayed` after its door was shut,
//! and `waits%foe:scorpion+gear:J08` has it buried before somebody who sees such things.
//! `foe-acts` lets the other one strike back, `hold:30` sets how long the key is down, `many` are two rows, six against six if there is room.
use crate::lineup::action;
use bellward_effects::{
    Range,
    sim::{
        Action, Pad, Spell, WORLD,
        beasts::{Beast, Button, Clip, Coming, Place},
        items,
    },
};
use bevy::math::Vec2;

const START: u32 = 10;

pub fn scene(g: &mut Range, name: &str, t: u32) -> bool {
    let spec = name
        .strip_prefix("look/")
        .or_else(|| name.strip_prefix("world/look/"));
    let Some(spec) = spec else {
        return false;
    };
    let (act, mode) = spec.split_once('%').unwrap_or((spec, ""));
    let (act, power) = act
        .split_once('*')
        .map_or((act, 1), |(n, p)| (n, p.parse().unwrap()));
    let has = |m: &str| mode.split('+').any(|x| x == m);
    let word = |m: &str| mode.split('+').find_map(|x| x.strip_prefix(m));
    let number = |m: &str| word(m).and_then(|v| v.parse::<f32>().ok());
    let place = word("at:")
        .and_then(|p| p.split_once(':'))
        .and_then(|(x, z)| Some(Vec2::new(x.parse().ok()?, z.parse().ok()?)));
    let middle = if let Some(at) = place {
        at
    } else if has("path") {
        Vec2::new(0.2, 0.7)
    } else {
        Vec2::new(-1.6, 3.8)
    };
    let way = Vec2::from_angle(number("from:").unwrap_or(0.).to_radians())
        .rotate(Vec2::new(1., -0.12).normalize());
    let far = number("far:").unwrap_or(1.15);
    // The small stage holds fewer than twelve.
    let most = (g.server.snapshot().play.as_ref()).map_or(2, |p| p.fighters.len() & !1);
    let count = if has("many") { most.min(12) } else { 2 };
    if t == 0 {
        println!("LOOK {name} has {count} fighters");
    }
    let place = |i: usize| {
        let side = way.perp() * (1.6 * ((i / 2) as f32 - if count > 2 { 2.5 } else { 0. }));
        middle + side + way * far * if i % 2 == 0 { -0.5 } else { 0.5 }
    };
    if t == 0 {
        for id in 0..count {
            let kind = word(if id % 2 == 0 { "as:" } else { "foe:" });
            let Some(kind) = kind else { continue };
            let kind = Beast::named(kind).expect("no such animal");
            // Only the first one can change. The others take over what it became.
            let (actors, play) = g.server.stage();
            let was = (actors[0], play.fighters[0].clone());
            g.server.become_beast(kind);
            let (actors, play) = g.server.stage();
            let now = (actors[0], play.fighters[0].clone());
            (actors[0], play.fighters[0]) = was;
            (actors[id], play.fighters[id]) = now;
        }
        let (actors, play) = g.server.stage();
        play.items.clear();
        for (i, a) in actors.iter_mut().enumerate() {
            if a.kind.rooted() {
                if a.at.distance(middle) < 6. {
                    (a.kind, a.hp) = (bellward_effects::sim::Body::Gone, 0.);
                }
            } else if i < count && !(has("alone") && i == 1) {
                (a.at, a.dir) = (place(i), if i % 2 == 0 { way } else { -way });
            } else {
                a.at = Vec2::new(16., 10. + i as f32);
            }
        }
        if name.starts_with("world/") {
            for a in actors.iter_mut().take(count) {
                a.lift = WORLD.stand(a.at, 0.);
            }
        }
        for id in 0..count {
            let me = id % 2 == 0;
            let f = &mut play.fighters[id];
            if let Some(human) = number(if me { "human:" } else { "met:" }) {
                f.human = human as usize;
            }
            if f.beast.is_some() {
                continue;
            }
            f.endless = !(has("spent") && me);
            f.admin = act == "wisp" && me;
            f.gear = Default::default();
            let ids = word(if me { "gear:" } else { "wear:" }).unwrap_or("");
            for item in ids.split('&').filter_map(items::index) {
                f.gear.equip(item);
            }
            if ids.contains("G02") {
                f.gear.book = items::PAGES.map(items::Page::new).to_vec();
            }
            let arms = [
                ("Sword", "A03"),
                ("Knife", "B03"),
                ("Staff", "E01"),
                ("blink", "P08"),
                ("wisp", "S91"),
            ];
            if let Some((_, id)) = arms.iter().find(|a| me && a.0 == act && ids.is_empty()) {
                f.gear.equip(items::index(id).unwrap());
            } else if me && ids.is_empty() && act != "Punch" {
                f.gear.equip(items::index("G02").unwrap());
                f.gear.book = items::PAGES.map(items::Page::new).to_vec();
            }
            if me && (has("wet") || act.starts_with("own:")) {
                // An element helps only who is wet, cold or hurt.
                f.wet = if has("dry") { 0. } else { 5. };
                actors[id].chill = if has("dry") { 2. } else { 0. };
                actors[id].hp = 60.;
            }
        }
    }
    let hold = number("hold:").unwrap_or(30.) as u32;
    let on = (START..START + hold).contains(&t);
    let key = match act {
        "left" => Some(Button::Left),
        "right" => Some(Button::Right),
        "space" => Some(Button::Space),
        "1" => Some(Button::One),
        "2" => Some(Button::Two),
        "3" => Some(Button::Three),
        _ => None,
    };
    let does = match act {
        "Breath" => Some(Action::Cast(Spell::Breath)),
        _ => action(act),
    };
    let answer = word("foe-does:").and_then(action);
    if has("spent") && t <= START + 1 {
        g.server.stage().1.fighters[0].stamina = 6.;
    }
    let state = g.server.snapshot();
    let pads: Vec<_> = (0..count)
        .map(|i| {
            let other = if has("alone") {
                place(i) + way * far
            } else {
                state.actors[i ^ 1].at
            };
            let acts = i % 2 == 0 || has("foe-acts");
            let first = acts && t == START;
            Pad {
                aim: other,
                ground: other,
                power,
                action: if i % 2 == 1 && answer.is_some() {
                    answer.filter(|_| (START + 12..START + 12 + hold).contains(&t))
                } else {
                    does.filter(|_| acts && on)
                },
                press: key.filter(|_| acts && on),
                own: act
                    .strip_prefix("own:")
                    .filter(|_| first)
                    .map(|n| n.parse().unwrap()),
                pick: (act == "wisp" && i == 0 && (t == START || t == START + hold))
                    .then_some(items::Pick::Wisp { dark: false }),
                ring: (act == "blink" && first).then_some(0),
                ..Pad::default()
            }
        })
        .collect();
    g.server.play_step(pads);
    if act == "comes" || act == "waits" {
        const BIRTH: u32 = 90;
        let (at, lift) = (
            place(1),
            if name.starts_with("world/") {
                WORLD.stand(place(1), 0.)
            } else {
                0.
            },
        );
        let (actors, play) = g.server.stage();
        let b = play.fighters[1].beast.as_mut().expect("foe:KIND");
        if act == "waits" {
            (actors[1].at, b.place, b.act) = (at, Place::Sand, None);
        } else {
            let here = t >= BIRTH;
            if t == BIRTH {
                match b.kind {
                    Beast::Scorpion => b.begin(Clip::Emerge),
                    Beast::Zombie => b.begin(Clip::Unearth),
                    Beast::Troll | Beast::Vampire | Beast::Goblin | Beast::Imp => {
                        b.begin(Clip::Rising)
                    }
                    _ => {}
                }
            }
            b.coming = Some(Coming {
                at,
                lift,
                way: -way,
                wait: BIRTH.saturating_sub(t),
                age: if here { t - BIRTH + 1 } else { 0 },
                delayed: has("delayed"),
                skull: None,
            });
            actors[1].at = if here { at } else { at + Vec2::new(60., 0.) };
        }
    }
    for c in &g.server.snapshot().play.as_ref().unwrap().cues {
        if c.age == 0 {
            println!("LOOK {name} {t} {:?} {} {:.1}", c.kind, c.owner, c.amount);
        }
    }
    true
}
