//! Scenes of work at the stations of the world, for captures.
//!
//! `station/anvil` stands before the first anvil. More words follow after slashes: `nth:1` takes
//! another one, `make:Iron sword` begins to make it with everything it needs, `count:3` so many,
//! `level:20` is the level of its skill, `at:0.6` starts with that share of the first piece done,
//! `lost:1` shows it gone wrong for so many seconds, `hot` lights a furnace, `none` gives no
//! material and `bare` no tool, `hand` puts the tool in the hand, `with:A03+M01` gives more things,
//! `two` brings a second person, `side:2` stands at another place, and `away:2` steps so far back.
//!
//! `open` shows the panel, `tab:1` and `on:4` pick there, and `many:1` picks 5.
use crate::{
    grounds::Session,
    ui::{
        layout::{self, Spot},
        page::Page,
    },
};
use bellward_effects::sim::items::ItemIndex;
use bellward_effects::{
    Range,
    sim::{
        BENCHES, Make, Mess, Pad, Station, WORLD,
        items::{self, BELT, ITEMS, Thing},
    },
};
use bevy::math::{Vec2, Vec3Swizzles};

pub fn scene(p: &mut Session, g: &mut Range, name: &str, t: u32) -> bool {
    let Some(spec) = name.strip_prefix("station/") else {
        return false;
    };
    let mut words = spec.split('/');
    let slug = words.next().unwrap();
    let station = Station::ALL.into_iter().find(|s| s.slug() == slug);
    let station = station.expect("a station");
    let words: Vec<_> = words
        .map(|w| w.split_once(':').unwrap_or((w, "")))
        .collect();
    let word = |name: &str| words.iter().find(|w| w.0 == name).map(|w| w.1);
    let number = |name: &str| word(name).and_then(|n| n.parse::<f32>().ok());
    let nth = number("nth").unwrap_or(0.) as usize;
    let all = BENCHES.iter().enumerate();
    let mut all = all.filter(|(_, b)| b.station == station);
    let (place, bench) = all.nth(nth).expect("that many of the kind");
    let n = g.server.snapshot().balance();
    let item = word("make").map(|name| items::named(name).expect("an item"));
    let recipe = item.map(|item| n.recipe(item).expect("a recipe"));
    let people = if word("two").is_some() { 2 } else { 1 };
    let count = number("count").unwrap_or(1.) as u16;
    let mut pads = vec![Pad::default(); people];
    if t == 0 {
        g.server.endless(0, false);
        for id in 0..people {
            let (actors, play) = g.server.stage();
            let side = number("side").unwrap_or(0.) as usize + id;
            let stand = bench.stands[side % bench.stands.len()];
            let way = (bench.work.xz() - stand).normalize_or(Vec2::X);
            let at = stand - way * number("away").unwrap_or(0.);
            (actors[id].at, actors[id].lift) = (at, WORLD.stand(at, bench.at.y));
            actors[id].dir = way;
            let f = &mut play.fighters[id];
            (f.aim, f.led) = (way, true);
            for extra in word("with").into_iter().flat_map(|w| w.split('+')) {
                f.gear.equip(items::index(extra).expect("an item"));
            }
            let trades: Vec<_> = n.trades.iter().filter(|t| t.station == station).collect();
            for trade in &trades {
                let level = number("level").or(recipe.map(|r| r.level.into()));
                let level = level.unwrap_or(1.) as u8;
                f.skills.set(trade.skill, n.levels.start(level));
                let Some(place) = trade.tool else { continue };
                // Everybody starts with a full belt.
                f.gear.belt[place] = None;
                if word("bare").is_some() {
                    continue;
                }
                let tool = ITEMS.iter().position(|i| i.kind == BELT[place].1);
                let tool = tool.unwrap() as ItemIndex;
                // A bench has several tools, and only one fits in the hand.
                let its = recipe.is_none_or(|r| r.skill == trade.skill);
                if word("hand").is_some() && its {
                    f.gear.equip(tool);
                } else {
                    f.gear.belt[place] = Some(tool);
                }
            }
            for (item, each) in recipe.iter().flat_map(|r| &r.needs) {
                let many = if word("none").is_some() {
                    each - 1
                } else {
                    each * count
                };
                let stacks = ITEMS[usize::from(*item)].kind.counted();
                let (things, each) = if stacks { (1, many) } else { (many, 1) };
                for _ in 0..things {
                    let _ = f.gear.stow(Thing {
                        count: each.max(1),
                        ..Thing::new(*item)
                    });
                }
            }
            if word("hot").is_some() {
                play.warm(place, n.fuel);
            } else if station == Station::Furnace && word("none").is_none() {
                let _ = f.gear.stow(Thing::new(items::named("Log").unwrap()));
            }
        }
        g.frame.cam.lift = bench.at.y;
        if let Some(item) = item.filter(|_| word("open").is_none() || word("at").is_some()) {
            for pad in &mut pads {
                pad.make = Some(Make::Begin {
                    item,
                    count,
                    at: bench.at.xz(),
                });
            }
        }
    }
    g.server.play_step(pads);
    if t == 0
        && let Some(share) = number("at")
    {
        // Go on until so much of the piece is done.
        for _ in 0..4000 {
            let f = &g.server.snapshot().play.as_ref().unwrap().fighters[0];
            let m = f.making.as_ref().expect("it can be made");
            if m.done() >= share && m.works() {
                break;
            }
            g.server.play_step([]);
        }
    }
    if t == 0
        && let (Some(seconds), Some(r)) = (number("lost"), recipe)
    {
        let (kind, all) = r.risk.as_ref().expect("it can go wrong");
        let (_, play) = g.server.stage();
        play.messes.push(Mess {
            kind: *kind,
            bench: place,
            item: r.item,
            lost: all[0],
            age: 0,
        });
        for _ in 0..(seconds * 60.) as u32 {
            g.server.play_step([]);
        }
    }
    p.listen(g);
    if t == 0 && word("open").is_some() {
        p.visit(g, place);
        let picks = [
            number("tab").map(|i| Spot::Sort(i as usize)),
            number("on").map(|i| Spot::Piece(i as usize)),
            number("many").map(|i| Spot::Many(i as usize)),
        ];
        for spot in picks.into_iter().flatten() {
            assert!(p.choose(g, spot), "{spot:?}");
        }
    }
    if let Some(i) = number("over") {
        let size = Page::size(g.frame.cam.ratio);
        let spot = Spot::Piece(i as usize);
        let r = layout::find(&layout::spots(&p.view(g, size)), spot);
        g.cursor = r.middle() / size * 2. - Vec2::ONE;
        p.hover = Some(spot);
    }
    true
}
