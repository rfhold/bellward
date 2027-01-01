//! Scenes that put the UI in one known state, for captures. Names start with `ui-`.
use super::{layout::*, page::Page};
use crate::{grounds::Session, keys::Act};
use bellward_effects::sim::items::ItemIndex;
use bellward_effects::{
    Range,
    link::folk,
    sim::{
        Action::{self, Cast},
        Pad, Server,
        Spell::*,
        bell::{self, Pupil, Step},
        duel::{self, Rules},
        items::{self, Page as Leaf, Shelf, Thing},
        trade::{self, Command, Op},
    },
};
use bevy::math::Vec2;

const KIT: [&str; 23] = [
    "A04", "H03", "D02", "J03", "K03", "L02", "M04", "N02", "O03", "Q05", "P08", "P01", "T01",
    "T01", "T01", "T02", "R01", "R01", "R04", "V05", "U05", "W01", "W05",
];

pub fn scene(p: &mut Session, g: &mut Range, name: &str, t: u32) -> bool {
    let Some(name) = name.strip_prefix("ui-") else {
        return false;
    };
    p.scripted = true;
    // `ui-holds/I11+Y03/1` has these things in the pack and points at the place with that number.
    // `ui-list` does the same in a party and opens the list of that thing.
    let (name, spec) = name.split_once('/').unwrap_or((name, ""));
    let (things, place) = spec.split_once('/').unwrap_or((spec, ""));
    let gear: &[&str] = match name {
        "holds" | "list" => &[],
        "idle" | "start" | "help" | "elements" | "ring-empty" | "ring-take" | "map-ring"
        | "keys" | "keys-wait" => &[],
        "kit" | "pack" | "worn" | "ring-item" | "potion" | "menu" | "tip" | "paused" => &KIT,
        "underfoot" => &["K03", "A03", "T01"],
        "bow" => &["C02", "D03", "T01", "P08"],
        "bow-empty" => &["C02"],
        "ring-ready" | "ring-cool" | "ring-done" => &["P08"],
        "ring-plain" => &["P01"],
        "ring-both" | "ring-swap" => &["P01", "P08"],
        "better" => &["A01", "B02", "T01"],
        "worse" => &["K05", "T01"],
        "status" => &["T02", "T03", "A01"],
        "took" => &["A03", "H02", "T01"],
        _ => &["A03", "H02", "T01", "T02", "T01", "P08", "K03", "D01"],
    };
    let mut pad = Pad::default();
    if t == 0 {
        g.server.endless(0, matches!(name, "cast" | "charge"));
    }
    let south = g.frame.cam.walk(Vec2::Y);
    if t == 0 {
        for id in gear {
            g.server.equip(0, id);
        }
        // Stand on the item the prompt should offer.
        let by = match name {
            "ring-take" | "ring-swap" => "P08",
            "took" => "P08",
            "better" => "A04",
            "worse" => "K02",
            "underfoot" => "K04",
            "both" => "E03",
            _ => "",
        };
        let on = if name == "ring-swap" { "P05" } else { by };
        if let Some(index) = items::index(on) {
            g.server.stand_on(index);
        }
        if name == "start" {
            p.tip = 30.;
        }
        g.cursor = Vec2::new(0.35, -0.3);
    }
    let at = g.server.snapshot().actors[0].at;
    pad.aim = at + south * 5.;
    pad.ground = pad.aim;
    let mut rival = Pad {
        aim: at,
        ground: at,
        ..Pad::default()
    };
    let point = |p: &mut Session, g: &mut Range, screen, spot: Option<Spot>| {
        p.screen = screen;
        let size = Page::size(g.frame.cam.ratio);
        let all = spots(&p.view(g, size));
        if let Some((_, r)) = spot.and_then(|s| all.iter().find(|(o, _)| *o == s)) {
            g.cursor = r.middle() / size * 2. - Vec2::ONE;
            p.hover = spot;
        }
        mouse_at(g, size)
    };
    let foe = g.server.snapshot().actors[1].at;
    match name {
        "page" | "page-worn" | "book" | "leaf-tip" | "element-tip" | "travel" | "bag" | "full"
        | "bag-tip" | "page-list" | "rune-list" | "drag" | "drag-full" | "move" | "play"
            if t == 0 =>
        {
            stock(g, name);
        }
        "queue1" | "queue2" | "queue3" => {
            let runes = match name {
                "queue1" => 1,
                "queue2" => 2,
                _ => 3,
            };
            if t % 8 == 1 && t / 8 < runes {
                p.queue(1);
            }
        }
        "storm" => {
            (p.slots[2], p.slots[3]) = (2, 3);
            if t < 2 {
                p.queue(2);
            }
        }
        "cast" | "charge" => {
            let spell = if name == "cast" { Beam } else { Inferno };
            (pad.aim, pad.action, pad.power) = (foe, Some(Cast(spell)), 3);
            p.active = Some((usize::from(name == "charge") * 2, Cast(spell)));
            p.power = 3;
        }
        "bow" => {
            (pad.aim, pad.action) = (foe, Some(Action::Bow));
            p.active = Some((0, Action::Bow));
        }
        "ring-cool" => pad.ring = (t == 0).then_some(0),
        "ring-done" => pad.ring = (t == 0).then_some(0),
        "ring-plain" if t == 1 => {
            p.tell("Sun signet has no power yet");
        }
        "ring-empty" if t == 1 => {
            p.tell(&p.ringless(0));
        }
        // Two of the same ring, each with its own time.
        "ring-two" => {
            if t == 0 {
                let blink = items::index(items::BLINK_RING);
                for slot in items::RINGS {
                    set(g).worn[slot] = blink;
                }
            }
            pad.ring = match t {
                1 => Some(0),
                130 => Some(1),
                _ => None,
            };
        }
        "denied" => {
            if t == 1 || t == 9 {
                p.queue(1);
            }
            if t == 20 {
                p.queued = None;
                p.power = 2;
                pad.action = Some(Cast(Inferno));
            }
        }
        "course" => {
            pad.aim = at + Vec2::new(4., 1.);
            pad.ground = pad.aim;
            if t == 20 || t == 30 {
                p.queue(1);
            }
            let way = match t {
                40..200 => Vec2::X,
                200..330 => Vec2::new(-0.6, 0.8),
                330..470 => Vec2::NEG_X,
                _ => Vec2::ZERO,
            };
            pad.movement = way;
            // Short presses dash.
            pad.sprint = [380..440, 130..135, 270..275]
                .iter()
                .any(|r| r.contains(&t));
            pad.roll = t == 170 || t == 360;
        }
        "need" if t == 1 => p.tell(&p.unqueued()),
        "took" => pad.pickup = t == 2,
        "hurt" | "low" | "foes" | "fallen" => {
            // The drill character hits the player; the player hits back.
            rival.action = (t < if name == "hurt" { 60 } else { 999 }).then_some(Cast(Beam));
            if name == "foes" {
                rival.action = None;
                pad.aim = foe;
                pad.action = (t < 46).then_some(Cast(Beam));
                g.cursor = aim_at(g, foe);
            }
        }
        "status" => {
            if t < 70 {
                pad.movement = Vec2::NEG_Y;
            }
            pad.quaff = t == 40 || t == 42;
        }
        "pack" => {
            point(p, g, Some(Screen::Pack), Some(Spot::Packed(5)));
        }
        // `ui-chest/0` stands at the first chest, `ui-chest/0/open` has it open.
        "chest" => {
            let at = trade::CHESTS[things.parse().unwrap_or(0)] + Vec2::new(0.3, 1.7);
            if t == 0 {
                let coins = |count| Thing {
                    count,
                    ..Thing::new(items::index("Z49").unwrap())
                };
                // The practice ground ends before most chests.
                g.server = Server::village();
                let (actors, play) = g.server.stage();
                actors[0].at = at;
                actors[0].dir = Vec2::NEG_Y;
                let f = &mut play.fighters[0];
                f.trade.chest = vec![coins(120)];
                for id in ["A03", "K04", "I02", "U05"] {
                    let thing = Thing::new(items::index(id).unwrap());
                    f.trade.chest.push(thing);
                }
            }
            p.store = (place == "open").then(|| {
                let mut w = super::chest::Window::default();
                let size = Page::size(1.6);
                let over = super::chest::cell(size, super::chest::Cell::Chest(1));
                w.point(size, over.middle());
                w
            });
        }
        // `ui-lessons/3` is a pupil at the bell who has done three things, and `ui-lessons/3/idle`
        // one who has not got on for a while.
        "lessons" => {
            if t == 0 {
                g.server = Server::village();
                let (actors, play) = g.server.stage();
                actors[0].at = bell::BELL + Vec2::new(0., 2.);
                actors[0].dir = Vec2::NEG_Y;
                let done = Step::ALL.into_iter().take(things.parse().unwrap_or(0));
                play.fighters[0].pupil = Some(Pupil::resumed(true, done));
            }
            if place == "idle" {
                g.server.stage().1.fighters[0].pupil.as_mut().unwrap().idle = 60 * 60;
            }
        }
        // `ui-shop/Garrick` stands before him, `ui-shop/Garrick/open` has begun to buy.
        "shop" => {
            let folk = folk::find(things).expect("somebody in folk.txt");
            if t == 0 {
                g.server = Server::village();
                let (actors, play) = g.server.stage();
                let way = (folk.looks - folk.at).normalize();
                actors[0].at = folk.at + way * 2.2;
                actors[0].dir = -way;
                (actors[1].at, actors[1].dir) = (folk.at, way);
                let f = &mut play.fighters[1];
                (f.name, f.human) = (folk.name.clone(), folk.human);
                f.gear = Default::default();
                for id in &folk.kit {
                    f.gear.equip(items::index(id).unwrap());
                }
                folk.stock(f);
                let life = f.life;
                let sold = folk.sell[0];
                let slot = f
                    .gear
                    .pack
                    .iter()
                    .position(|t| t.item == sold.item)
                    .unwrap();
                let coin = items::index("Z49").unwrap();
                let coins = Thing {
                    count: 14,
                    ..Thing::new(coin)
                };
                let me = &mut play.fighters[0];
                me.gear.pack = vec![coins];
                for id in ["Y01", "Y01", "Y01", "U05", "V04", "T01"] {
                    let _ = me.gear.stow(Thing::new(items::index(id).unwrap()));
                }
                let ask = Op::Request {
                    item: sold.item,
                    count: 1,
                };
                let price = Op::Request {
                    item: coin,
                    count: sold.coins,
                };
                let begun = [
                    (0, Op::Invite { who: 1, life }),
                    (1, Op::Accept),
                    (1, Op::Reveal),
                    (0, ask),
                    (1, Op::Offer { slot, count: 1 }),
                    (1, price),
                ];
                g.server.play_step([Pad::default(); 2]);
                for (who, op) in begun.into_iter().filter(|_| place == "open") {
                    let revision = g.server.stage().1.fighters[who].trade.revision;
                    let mut pads = [0, 1].map(|i| Pad {
                        aim: g.server.snapshot().actors[1 - i].at,
                        ..Pad::default()
                    });
                    pads[who].trade = Some(Command { revision, op });
                    g.server.play_step(pads);
                }
            }
            p.shop = (place == "open").then(|| {
                let mut w = super::shop::Window::new(g.server.snapshot(), 1);
                let size = Page::size(1.6);
                let over = super::shop::cell(size, super::shop::Cell::Goods(1));
                w.point(size, over.middle());
                w
            });
        }
        // `ui-stake/table` stands there, `/open` has the window with terms, `ui-stake/ring` fights.
        "stake" => {
            if t == 0 {
                g.server = Server::village();
                let (actors, play) = g.server.stage();
                let at = duel::TABLE + Vec2::new(0., 2.);
                (actors[0].at, actors[0].dir) = (at - Vec2::X, Vec2::X);
                (actors[1].at, actors[1].dir) = (at + Vec2::X, Vec2::NEG_X);
                let life = play.fighters[1].life;
                for (f, ids) in (play.fighters.iter_mut()).zip([["A03", "U05"], ["K04", "V04"]]) {
                    f.gear.pack = ids.map(|id| Thing::new(items::index(id).unwrap())).to_vec();
                }
                let rules = Some(Rules::default());
                let give = |slot| Op::Offer { slot, count: 1 };
                let mut begun = vec![
                    (0, Op::Invite { who: 1, life }),
                    (1, Op::Accept),
                    (0, give(0)),
                    (1, give(0)),
                    (1, give(1)),
                    (0, Op::Terms { rules }),
                ];
                if things == "ring" {
                    begun.extend([(1, Op::Duel), (0, Op::Duel)]);
                }
                g.server.play_step([Pad::default(); 2]);
                let begun = begun
                    .into_iter()
                    .filter(|_| place == "open" || things == "ring");
                for (who, op) in begun {
                    for _ in 0..if op == Op::Duel { duel::READ } else { 0 } {
                        g.server.play_step([Pad::default(); 2]);
                    }
                    let revision = g.server.stage().1.fighters[who].trade.revision;
                    let mut pads = [0, 1].map(|i| Pad {
                        aim: g.server.snapshot().actors[1 - i].at,
                        ..Pad::default()
                    });
                    pads[who].trade = Some(Command { revision, op });
                    g.server.play_step(pads);
                }
            }
            p.stake = (place == "open").then(|| super::stake::Window::new(g.server.snapshot(), 1));
        }
        "potion" => {
            point(p, g, Some(Screen::Pack), Some(Spot::Packed(0)));
        }
        "holds" | "list" => {
            if t == 0 {
                set(g).pack.clear();
                for id in things.split('+') {
                    let mut thing = Thing::new(items::index(id).expect("unknown item ID"));
                    if thing.info().kind.counted() {
                        thing.count = 15;
                    }
                    set(g).stow(thing).expect("room in the pack");
                }
            }
            let spot = place.parse().ok().map(Spot::Packed);
            let at = point(p, g, Some(Screen::Pack), spot);
            if let Some(spot) = spot.filter(|_| name == "list" && t == 1) {
                g.server.stage().1.fighters[0].party = 1;
                p.list(g, spot, at);
            }
            if p.menu.is_some() {
                point(p, g, Some(Screen::Pack), Some(Spot::Deed(0)));
            }
        }
        "worn" => {
            point(p, g, Some(Screen::Worn), None);
        }
        "ring-item" => {
            point(p, g, Some(Screen::Worn), Some(Spot::Worn(items::RING)));
        }
        "underfoot" => {
            point(p, g, Some(Screen::Worn), Some(Spot::Worn(items::CHEST)));
        }
        "tip" => {
            point(p, g, None, Some(Spot::Potion));
        }
        "menu" => {
            let at = point(p, g, Some(Screen::Pack), Some(Spot::Packed(1)));
            if t == 1 {
                p.list(g, Spot::Packed(1), at);
            }
            if p.menu.is_some() {
                point(p, g, Some(Screen::Pack), Some(Spot::Deed(1)));
            }
        }
        "elements" => {
            p.slot = 2;
            point(p, g, Some(Screen::Elements), Some(Spot::Base(3)));
        }
        "help" => {
            point(p, g, Some(Screen::Help), None);
        }
        "keys" => {
            point(p, g, Some(Screen::Keys), Some(Spot::Cell(Act::Cursor, 1)));
        }
        "keys-wait" => {
            p.asks = Some((Act::Worn, 0));
            point(p, g, Some(Screen::Keys), Some(Spot::Cell(Act::Worn, 0)));
        }
        "paused" => p.paused = true,
        "page" | "page-worn" | "short" => {
            if t == 0 {
                set(g).pack[0].runes[1] = if name == "short" { 3 } else { 100 };
            }
            if t % 8 == 1 && t < 24 {
                p.queue(1);
            }
        }
        "runes" => {
            if t == 0 {
                set(g).pack[0].runes = [32, 118, 7, 41, 12, 21, 0];
            }
        }
        "returning" | "winded" | "broken" => {
            let f = &mut g.server.stage().1.fighters[0];
            if t == 0 {
                f.stamina = if name == "returning" { 40. } else { 0. };
                f.tired = name == "winded";
                f.broken = name == "broken";
            }
        }
        "orb" | "push" | "dome" => {
            (pad.aim, pad.ground, pad.power) = (foe, foe, 3);
            if t == 0 {
                set(g).equip(items::index("G02").unwrap());
                set(g).book = vec![Leaf::new("X03")];
            }
            let spell = match name {
                "orb" => Orb,
                "push" => Push,
                _ => Dome,
            };
            pad.action = Some(Cast(spell));
        }
        "play" => {
            if t == 2 || t == 10 || t == 18 {
                p.queue(1);
            }
            g.server.stage().1.fighters[0].stamina = 68.;
            point(p, g, Some(Screen::Pack), None);
        }
        "book" => {
            point(p, g, Some(Screen::Pack), None);
        }
        "travel" | "bag" | "full" => {
            p.open = opened(g, if name == "bag" { "R08" } else { "G04" });
            point(p, g, Some(Screen::Pack), None);
        }
        "leaf-tip" => {
            point(p, g, Some(Screen::Pack), Some(Spot::Leaf(Shelf::Held, 0)));
        }
        "element-tip" => {
            point(p, g, None, Some(Spot::Element(1)));
        }
        "bag-tip" => {
            point(p, g, Some(Screen::Pack), Some(Spot::Packed(0)));
        }
        "page-list" | "rune-list" => {
            let spot = if name == "page-list" {
                Spot::Packed(4)
            } else {
                p.open = opened(g, "R08");
                Spot::Rune(4)
            };
            let at = point(p, g, Some(Screen::Pack), Some(spot));
            if t == 1 {
                p.list(g, spot, at);
            }
            if p.menu.is_some() {
                point(p, g, Some(Screen::Pack), Some(Spot::Deed(0)));
            }
        }
        "drag" | "drag-full" => {
            let (from, to) = if name == "drag" {
                (Spot::Packed(4), Spot::Leaf(Shelf::Held, 4))
            } else {
                (Spot::Leaf(Shelf::Held, 0), Spot::Leaf(Shelf::Packed(3), 6))
            };
            p.open = (name == "drag-full").then(|| opened(g, "G04")).flatten();
            if t == 1 {
                let at = point(p, g, Some(Screen::Pack), Some(from));
                p.press(g, from, false, at);
            }
            let at = point(p, g, Some(Screen::Pack), Some(to));
            p.haul(g, true, at);
        }
        // A page let go over the ground while the pack is full.
        "drag-out" => {
            let from = Spot::Leaf(Shelf::Held, 0);
            p.pointer = true;
            if t == 0 {
                stock(g, "full");
            }
            if t == 1 {
                let at = point(p, g, Some(Screen::Pack), Some(from));
                p.press(g, from, false, at);
            }
            if t > 1 {
                p.hover = None;
                g.cursor = Vec2::new(0.2, -0.1);
                let at = mouse_at(g, Page::size(g.frame.cam.ratio));
                p.haul(g, t < 20, at);
            }
        }
        // Shift stays down after the bar ran empty, until the scene is nearly over.
        "sprint-out" => {
            if t == 0 {
                g.server.stage().1.fighters[0].stamina = 3.;
            }
            pad.movement = south * if t < 60 { 1. } else { -1. };
            pad.sprint = t < 180;
        }
        "move" => {
            p.pointer = true;
            hand(p, g, t);
        }
        // The ten newest items, laid out around the start.
        "new" => {
            if t == 0 {
                let play = g.server.stage().1;
                let ids = [
                    "R06", "R07", "R08", "G04", "X01", "X02", "X03", "X04", "X05", "X06",
                ];
                play.items = (ids.iter().enumerate())
                    .map(|(i, id)| items::Loose {
                        thing: Thing::new(items::index(id).unwrap()),
                        at: if i < 4 {
                            Vec2::new(i as f32 * 0.7 - 1.05, 1.75)
                        } else {
                            Vec2::new((i - 4) as f32 * 0.5 - 1.25, 2.35)
                        },
                        lift: 0.,
                    })
                    .collect();
            }
        }
        "frozen" => {
            if t == 0 {
                g.server.stage().1.fighters[0].frozen = 9.;
                p.queue(1);
            }
        }
        "down" => {
            if t == 0 {
                g.server.shove(0, bevy::math::Vec3::new(4., 2., 0.));
            }
        }
        "burning" => rival.action = Some(Cast(Fire)),
        "north" => {
            point(p, g, None, Some(Spot::North));
        }
        "large" => p.large = true,
        "map-turn" => p.turning = true,
        "help-roofs" => {
            p.roofless = true;
            p.screen = Some(Screen::Help);
        }
        // Along the path and back over the field while the camera turns.
        "walk" | "walk-turn" => {
            p.turning = name == "walk-turn";
            let k = t as f32 / 60.;
            pad.movement = Vec2::from_angle(k * 0.75 - 0.9);
            pad.aim = at + pad.movement * 5.;
            g.frame.cam.yaw = 1.6 * (k * 0.7).sin() * (k / 2.).min(1.);
        }
        "map-near" => p.zoom = 0,
        "map-far" => p.zoom = 2,
        // Beams at the pine beside the start until it falls.
        "map-felled" => {
            pad.aim = g.server.snapshot().actors[6].at;
            pad.action = Some(Cast(Beam));
            pad.power = 3;
        }
        "fight" => {
            if t % 8 == 1 && t < 24 {
                p.queue(1);
            }
            (pad.aim, pad.power) = (foe, 3);
            pad.action = Some(Cast(if t < 60 { Fire } else { Chain }));
            p.active = Some((0, pad.action.unwrap()));
            p.power = 3;
            p.screen = Some(Screen::Pack);
            pad.quaff = t == 70;
            pad.ring = (t == 50).then_some(0);
            rival.action = Some(Cast(Ice));
            g.cursor = aim_at(g, foe);
        }
        _ => {}
    }
    if let Some(pick) = p.step() {
        pad.pick = Some(pick);
    }
    g.server.play_step([pad, rival]);
    p.listen(g);
    p.age(1. / 60.);
    true
}
/// Where the mouse is on the page.
fn mouse_at(g: &Range, size: Vec2) -> Vec2 {
    (g.cursor + Vec2::ONE) * 0.5 * size
}
fn aim_at(g: &Range, at: Vec2) -> Vec2 {
    let cam = &g.frame.cam;
    let d = at - cam.center;
    let right = Vec2::new(cam.right.x, cam.right.z);
    let down = Vec2::new(cam.eye.x, cam.eye.z).normalize();
    let half = cam.width * 0.5;
    Vec2::new(
        d.dot(right) / half,
        (d.dot(down) * cam.eye.y - 0.1 * cam.up.y) * cam.ratio / half,
    )
}

fn set(g: &mut Range) -> &mut items::Gear {
    &mut g.server.stage().1.fighters[0].gear
}
fn opened(g: &Range, id: &str) -> Option<(usize, ItemIndex)> {
    let item = items::index(id)?;
    let gear = &g.server.snapshot().play.as_ref()?.fighters[0].gear;
    let place = gear.pack.iter().position(|t| t.item == item)?;
    Some((place, item))
}
fn stock(g: &mut Range, name: &str) {
    let page = |id, uses| Leaf {
        uses,
        ..Leaf::new(id)
    };
    let gear = set(g);
    gear.equip(items::index("G02").unwrap());
    gear.book = vec![
        page("X01", 2),
        page("X02", 6),
        page("X04", 3),
        page("X06", 9),
    ];
    if name == "page-worn" {
        gear.book[0].uses = 1;
    }
    gear.pack[0].runes = [32, 18, 7, 5, 12, 21, 9];
    let mut travel = Thing::new(items::index("G04").unwrap());
    travel.pages = vec![
        page("X01", 5),
        page("X02", 5),
        page("X03", 4),
        page("X04", 1),
        page("X05", 7),
        page("X06", 4),
    ];
    if name == "move" {
        travel.pages.truncate(2);
    }
    gear.pack.push(travel);
    let more = [
        "X05", "U05", "U05", "U06", "T01", "T01", "T02", "K03", "G03",
    ];
    for id in more {
        let thing = Thing::new(items::index(id).unwrap());
        // Straight into the pack, not on the body or in the book.
        match gear
            .pack
            .iter_mut()
            .find(|t| t.item == thing.item && id.starts_with('T'))
        {
            Some(stack) => stack.count += 1,
            None => gear.pack.push(thing),
        }
    }
    if name == "full" {
        let log = Thing::new(items::index("U06").unwrap());
        gear.pack.resize(items::PACK_SLOTS, log);
    }
}
/// A hand on the mouse: goes to each part by its tick, and is down from there if told.
fn hand(p: &mut Session, g: &mut Range, t: u32) {
    let held = |i| Spot::Leaf(Shelf::Held, i);
    let travel = |i| Spot::Leaf(Shelf::Packed(3), i);
    let way = [
        (0, Spot::Tab(Screen::Pack), false),
        (30, Spot::Packed(4), true),
        (75, held(4), false),
        (120, Spot::Packed(3), true),
        (124, Spot::Packed(3), false),
        (165, held(0), true),
        (210, travel(2), false),
        (255, travel(1), true),
        (259, travel(1), false),
        (300, Spot::Packed(0), true),
        (304, Spot::Packed(0), false),
        (345, Spot::Rune(1), true),
        (390, Spot::Element(0), true),
        (400, Spot::Tip, false),
        (445, Spot::Packed(2), true),
        (490, Spot::Tip, false),
    ];
    p.screen = Some(Screen::Pack);
    let size = Page::size(g.frame.cam.ratio);
    let place = |p: &Session, g: &Range, spot| {
        let world = Vec2::new(size.x * 0.62, size.y * 0.62);
        let all = spots(&p.view(g, size));
        all.iter()
            .find(|(s, _)| *s == spot)
            .map_or(world, |(_, r)| r.middle())
    };
    let now = way.iter().rposition(|w| w.0 <= t).unwrap();
    let from = place(p, g, way[now].1);
    let at = way.get(now + 1).map_or(from, |next| {
        let k = (t - way[now].0) as f32 / (next.0 - way[now].0) as f32;
        from.lerp(place(p, g, next.1), k * k * (3. - 2. * k))
    });
    g.cursor = at / size * 2. - Vec2::ONE;
    p.hover = hit(&p.view(g, size), at);
    if way[now].0 == t
        && way[now].2
        && let Some(spot) = p.hover
        && p.drag.is_none()
    {
        p.press(g, spot, false, at);
    }
    p.haul(g, way[now].2, at);
}
