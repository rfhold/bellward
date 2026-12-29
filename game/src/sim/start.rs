//! How a game begins: who stands where in the world, and where trees and boulders grow.
use super::{
    Actor, Balance, Body, Numbers, Part, Plant, Server, Sort, WORLD, beasts, foot, items,
    land::{Grove, depth},
    play::*,
    rules, stay, teleport,
};
use crate::{
    build::{
        CELL, Place, STOREY, TOWN,
        land::{LAND, metres, to_segment},
        plan::{border, covers, step},
    },
    draw::rand,
    terrain::{TERRAIN, Tree, cave},
};
use glam::{Vec2, vec2};
use std::sync::{Arc, LazyLock};

/// Where the player begins: on the road through the village, between the inn and the square.
pub const START: Vec2 = vec2(37.4, -5.6);
/// The other humans, by their number, with the way they look.
const PEOPLE: [(Vec2, Vec2); 5] = [
    // The Hearth Tender, in front of the inn.
    (vec2(41.2, -9.4), vec2(-0.7, 0.7)),
    // The Reed Cutter, at the first dock.
    (vec2(90.6, 92.8), vec2(0.9, 0.4)),
    // The Potter, at the market.
    (vec2(48.4, 9.6), vec2(-0.7, 0.7)),
    // The Drover, on the farm.
    (vec2(-17.6, 90.), vec2(-0.8, 0.6)),
    // The Ferryman, at the stone bridge.
    (vec2(29.5, 66.5), vec2(0.4, -0.9)),
];
/// Where a thing is at home when it lies about, by the label of the building and the storey from
/// the ground up. What lies about at all is in the balance.
const HOMES: [(&str, usize, &[&str]); 56] = [
    ("inn", 0, &["T01", "N01"]),
    ("inn", 1, &["T02", "M03"]),
    ("townhouse", 0, &["Q01"]),
    ("townhouse", 1, &["L06", "P04"]),
    ("cottage", 0, &["K06", "G01", "I21"]),
    ("market", 0, &["Q04", "M01", "R08"]),
    ("tower", 0, &["H02", "D03"]),
    ("tower", 1, &["J02"]),
    (
        "smithy",
        0,
        &["I16", "A01", "A02", "A03", "B01", "B02", "B03"],
    ),
    ("cabin", 0, &["M05", "N03"]),
    ("barn", 0, &["L07", "U02"]),
    ("stilts", 1, &["U01"]),
    ("castle", 0, &["J03", "K03", "L03", "H03", "M04", "N02"]),
    ("castle", 1, &["J04", "K04", "L04", "H04", "A04", "O03"]),
    ("headframe", 0, &["I02", "U06"]),
    (
        "smelter",
        0,
        &["V01", "V02", "V03", "V04", "V05", "V06", "V07", "V08"],
    ),
    ("minerow", 0, &["J01", "K01", "L01"]),
    ("abbey", 0, &["S05", "X04", "Q05", "I26"]),
    ("sawmill", 0, &["I01", "U05"]),
    ("lodge", 0, &["C01", "D01", "D02", "K07"]),
    ("hut", 0, &["U04"]),
    ("hut-b", 0, &["J07"]),
    ("treehouse", 1, &["C02", "O02"]),
    ("watermill", 0, &["H01"]),
    ("watermill", 1, &["O01"]),
    ("windmill", 0, &["P03"]),
    ("windmill", 1, &["X05"]),
    ("farmhouse", 0, &["Q02"]),
    ("longbarn", 0, &["M02"]),
    ("granary", 1, &["B04", "I11"]),
    ("guildhall", 0, &["G03", "W01"]),
    ("guildhall", 1, &["S01", "P05"]),
    ("warehouse", 0, &["U03", "O04"]),
    ("warehouse", 1, &["W02", "D04"]),
    ("stonerow", 0, &["J05"]),
    ("stonerow", 1, &["W04"]),
    ("stonerow-b", 0, &["K02"]),
    ("stonerow-b", 1, &["P02"]),
    ("timberrow", 0, &["L02"]),
    ("timberrow", 1, &["Q03"]),
    ("timberrow-b", 0, &["K05"]),
    ("timberrow-b", 1, &["P07"]),
    ("timberrow-c", 0, &["L05"]),
    ("timberrow-c", 1, &["P01"]),
    ("fishhouse", 0, &["B05"]),
    ("boathouse", 0, &["S02"]),
    ("netshed", 1, &["P06"]),
    ("netshed-b", 1, &["Q06"]),
    ("castle", 2, &["A05", "H05", "S04"]),
    ("beacon", 0, &["J06"]),
    ("beacon", 1, &["G04", "E01", "F01"]),
    (
        "beacon",
        2,
        &["R01", "R02", "R03", "R04", "R05", "R06", "R07"],
    ),
    ("beacon", 3, &["E02", "F02", "Q07"]),
    ("beacon", 4, &["X01", "X02", "X03", "X06", "S03"]),
    ("beacon", 5, &["E03", "E04", "F03", "W05", "W03"]),
    ("tower", 2, &["C03", "D05"]),
];
/// The home of everything else.
const STORE: &str = "warehouse";
/// Metres between two places where a tree can stand, and how far the woods go on past the bounds.
const PITCH: f32 = 2.75;
const BEYOND: f32 = 32.;

/// Free places on the floor of a building that one can walk to, along its walls, away from each other
/// and from what lies there already.
fn shelves(place: &Place, storey: usize, count: usize, lying: &[items::Loose]) -> Vec<Vec2> {
    let Some(s) = place.site.plan.storeys.get(storey) else {
        return vec![];
    };
    let cells = if s.rooms.is_empty() {
        &s.decks
    } else {
        &s.rooms
    };
    let steps: Vec<_> = (s.stairs.iter())
        .flat_map(|s| [s.cell, step(s.cell, s.way, 1)])
        .map(|c| metres(c) + CELL / 2.)
        .collect();
    let rim: Vec<_> = (border(cells).into_iter().map(|(e, _)| e))
        .chain(s.walls.keys().copied())
        .collect();
    let mut spots = vec![];
    for &c in cells.keys() {
        for k in 0..16 {
            let p = metres(c) + (vec2((k % 4) as f32, (k / 4) as f32) + 0.5) * CELL / 4.;
            let wall = (rim.iter())
                .map(|e| to_segment(p, metres(e.0), metres(e.1)))
                .fold(f32::MAX, f32::min);
            let prop = (s.props.iter())
                .map(|q| q.at.distance(p))
                .fold(f32::MAX, f32::min);
            if covers(cells, p / CELL)
                && wall > 0.45
                && prop > 0.75
                && steps.iter().all(|q| q.distance(p) > 1.5)
                && foot::reached(place.site.to_world(p), storey)
                && (lying.iter()).all(|l| l.at.distance(place.site.to_world(p)) > items::ITEM_GAP)
            {
                spots.push((p, (wall - 0.7).abs()));
            }
        }
    }
    let mut out: Vec<Vec2> = vec![];
    while out.len() < count && !spots.is_empty() {
        // Near a wall, but not next to the last one.
        let worth = |(p, wall): &(Vec2, f32)| {
            let world = place.site.to_world(*p);
            let others = lying.iter().map(|l| l.at.distance(world));
            let near = (out.iter().map(|q| q.distance(*p)).chain(others)).fold(4., f32::min);
            near - wall * 1.5
        };
        let best = (0..spots.len())
            .max_by(|a, b| worth(&spots[*a]).total_cmp(&worth(&spots[*b])))
            .unwrap();
        out.push(spots.swap_remove(best).0);
        spots.retain(|(p, _)| p.distance(*out.last().unwrap()) >= items::ITEM_GAP);
    }
    out.into_iter().map(|p| place.site.to_world(p)).collect()
}
/// The goods of the balance, each in the building it belongs to. What stacks lies in one pile.
pub fn goods(n: &Balance) -> Vec<items::Loose> {
    let floors = |place: &'static Place, first: usize| {
        let n = place.site.plan.storeys.len();
        let order = (first..n).chain((0..first.min(n)).rev());
        order.map(move |storey| (place, storey))
    };
    let mut all: Vec<items::Loose> = vec![];
    for good in &n.goods {
        let info = &items::ITEMS[usize::from(good.item)];
        let home = HOMES.iter().find(|h| h.2.contains(&info.id));
        let (label, storey) = home.map_or((STORE, 0), |h| (h.0, h.1));
        let named = |label| TOWN.iter().filter(move |p| p.label == label);
        let stacks = info.kind.counted();
        let mut left = if stacks { 1 } else { usize::from(good.count) };
        // A full floor leaves the rest to the next one, and a full house to others.
        let rooms = (named(label).flat_map(|p| floors(p, storey)))
            .chain(named(STORE).flat_map(|p| floors(p, 0)))
            .chain((TOWN.iter().filter(|p| p.is_building())).flat_map(|p| floors(p, 0)));
        for (place, storey) in rooms {
            for at in shelves(place, storey, left, &all) {
                let mut pile = items::pile(info.id, at);
                pile.lift = WORLD.floor(at, storey as f32 * STOREY + 0.45);
                if stacks {
                    pile.thing.count = good.count;
                }
                all.push(pile);
                left -= 1;
            }
            if left == 0 {
                break;
            }
        }
    }
    all.sort_by_key(|l| l.item);
    all
}
/// Room for a trunk or a boulder: dry, open ground, off the roads and away from walls.
fn free(p: Vec2) -> bool {
    let [trodden, gravel, mulch, _] = LAND.at(p);
    // From the south a tree covers what lies behind it, so the front of a house stays clear.
    // The same goes for paved yards and gates.
    let hides = (0..10).any(|k| {
        let [_, paved, _, wall] = LAND.at(p - vec2(0., k as f32));
        k < 5 && wall < 1.7 || paved < 0.4
    });
    TERRAIN.shore(p) < -1.3
        && depth(p) == 0.
        && trodden > 1.9
        && gravel.min(mulch) > 1.4
        && !hides
        && !TERRAIN.cliffs.iter().any(|c| c.near(p,1.4))
        && TERRAIN.fields.iter().all(|f| f.inside(p) < -1.2)
        && TERRAIN.decks.iter().all(|d| {
            let at = d.along(p);
            at.y.abs() > d.width / 2. + 2.6 || at.x < -2.5 || at.x > d.length() + 2.5
        })
        // Lamps, benches, moorings and fences keep a clear space.
        && TERRAIN.clutter(p) > 1.5
        && START.distance(p) > 4.
        && PEOPLE.iter().all(|(at, _)| at.distance(p) > 2.4)
}
/// Every place in the world where a tree or a boulder stands. The teleport circles are cleared after
/// all has grown, so nothing else comes up in their stead and every other tree keeps its place.
pub static GROWN: LazyLock<Vec<(Vec2, Body)>> = LazyLock::new(|| {
    let mut all = growth();
    all.retain(|(p, _)| teleport::gap(*p) > 0.);
    all
});
fn growth() -> Vec<(Vec2, Body)> {
    let t = &*TERRAIN;
    let mut out: Vec<_> = t.orchard.iter().map(|p| (*p, Body::Post)).collect();
    let spots = t.spots.iter();
    out.extend(spots.filter_map(|&(sort, p)| Some((p, sort.body()?))));
    // The seed grid of the original woods stays put as other districts open.
    let (low, high) = (t.grove[0] - BEYOND, t.grove[1] + BEYOND);
    let n = ((high - low) / PITCH).as_ivec2();
    let first = ((t.low - low) / PITCH).floor().as_ivec2();
    let end = ((t.high - low) / PITCH).ceil().as_ivec2();
    let slots = (end - first + 2).as_uvec2();
    let mut grid = vec![None::<Vec2>; (slots.x * slots.y) as usize];
    let cell = |i, j| ((j - first.y + 1) as usize) * slots.x as usize + (i - first.x + 1) as usize;
    let fixed = out.len();
    // Grow the old grid first, so new neighbours never move a tree in an existing world.
    for old in [true, false] {
        for j in first.y..end.y {
            for i in first.x..end.x {
                if ((0..n.y).contains(&j) && (0..n.x).contains(&i)) != old {
                    continue;
                }
                let key = if old {
                    j * 977 + i
                } else {
                    1_000_000 + (j - first.y) * 977 + i - first.x
                } as usize
                    * 5;
                let r = |k: usize| rand(key + k);
                let shift = vec2(r(0), r(1)) * 0.72 + vec2(0.5 * j.rem_euclid(2) as f32, 0.);
                let p = low + (vec2(i as f32, j as f32) + shift) * PITCH;
                let Some((thick, _)) = t.stand(p) else {
                    continue;
                };
                // Woods come in groups with glades between them, and close the edge of the world.
                let groups = 1. + 0.55 * crate::build::land::wave(p * 0.09, 11);
                let edge = (p - t.grove[0]).min(t.grove[1] - p).min_element();
                let share = if old {
                    (thick * groups).max(
                        0.9 * (1. - edge / 9.).clamp(0., 1.)
                            * (1. + (edge + 12.) / 12.).clamp(0.45, 1.),
                    )
                } else {
                    // Wide glades and thickets, apart from the small groups.
                    let glade = 0.7 * crate::build::land::wave(p * 0.037, 13);
                    thick * (groups + glade).clamp(0.08, 1.75) * 0.78
                };
                if r(2) > share
                    || t.shore(p) > -1.3
                    || t.trail(p) < 1.2
                    || t.soil(p).height > 0.001
                    || t.landmarks.iter().any(|m| {
                        let d = p - m.at;
                        let r = m.radius();
                        d.length_squared() < (r + 1.6).powi(2)
                            || d.x.abs() < r + 1. && (0. ..r + 6.).contains(&d.y)
                    })
                {
                    continue;
                }
                let covers = |q: Vec2, room: f32, plant: bool| {
                    let (side, south) = if plant { (2.5, 6.) } else { (1.4, 4.4) };
                    let d = p - q;
                    d.length() < room || d.x.abs() < side && (0. ..south).contains(&d.y)
                };
                let taken = t.spots.iter().any(|(sort, q)| {
                    let room = match sort {
                        Sort::Ancient => 3.6,
                        _ if sort.rock() => 2.6,
                        _ => 2.2,
                    };
                    // Nor does a crown hide it, seen from the south. Plants are lower than rocks.
                    covers(*q, room, sort.body().is_none())
                }) || old && t.clearings.iter().any(|q| covers(*q, 2.6, false));
                if taken
                    || !free(p)
                    || out[..fixed].iter().any(|(q, _)| q.distance(p) < 1.75)
                    || (j - 1..=j + 1).any(|y| {
                        (i - 1..=i + 1)
                            .any(|x| grid[cell(x, y)].is_some_and(|q| q.distance(p) < 1.75))
                    })
                {
                    continue;
                }
                let stony = t.cliffs.iter().any(|c| c.near(p, 9.));
                let rock = r(3) < if stony { 0.38 } else { 0.045 };
                grid[cell(i, j)] = Some(p);
                out.push((p, if rock { Body::Rock } else { Body::Post }));
            }
        }
    }
    out
}
/// A tree or a boulder that nothing has touched, for places outside the rules.
pub(crate) fn untouched(at: Vec2, kind: Body) -> Actor {
    let mut a = Actor::new(at, Vec2::X, kind);
    a.lift = TERRAIN.rest(at, a.radius());
    a
}
/// What kind of tree stands here. The same place always has the same kind.
pub fn species(at: Vec2) -> Tree {
    if TERRAIN.orchard.iter().any(|p| p.distance(at) < 0.1) {
        return Tree::Fruit;
    }
    let key = (at.x * 31.).to_bits() as usize ^ (at.y * 17.).to_bits() as usize;
    match TERRAIN.stand(at) {
        Some((_, trees)) => trees[key / 7 % trees.len()],
        None => Tree::Pine,
    }
}

impl Server {
    /// The world, with its people, woods and stones.
    pub fn world() -> Self {
        Self::settled(Self::villagers())
    }
    /// The same places and villagers, without herds, for testing routes in peace.
    pub fn village() -> Self {
        Self::populate(Self::villagers())
    }
    fn villagers() -> Vec<(Actor, Fighter)> {
        let mut people = vec![];
        let me = [(START, vec2(0.8, 0.5))];
        for (i, (at, dir)) in me.into_iter().chain(PEOPLE).enumerate() {
            let mut f = Fighter {
                previous_at: at,
                human: i,
                stamina: Numbers::default().stamina.all,
                endless: i > 0,
                ..Default::default()
            };
            for id in i.checked_sub(1).map_or(&[][..], |i| items::OUTFITS[i]) {
                f.gear.equip(items::index(id).unwrap());
            }
            people.push((Actor::new(at, dir.normalize(), Body::Person), f));
        }
        people[0].1.gear.pack.push(rules::rune_bag());
        people[0].1.gear.belt = items::first_belt();
        people
    }
    /// The same world with these people, on foot level.
    pub fn river(people: &[Part]) -> Self {
        Self::open_to(people, people.len())
    }
    /// The same with places for more people, who come and go while it runs. See `Server::join`.
    pub fn open_to(people: &[Part], room: usize) -> Self {
        foot::prepare();
        let mut all: Vec<_> = people.iter().map(Part::begin).collect();
        all.resize_with(room.max(people.len()), stay::vacant);
        Self::settled(all)
    }
    fn settled(mut people: Vec<(Actor, Fighter)>) -> Self {
        people.extend(beasts::settle());
        Self::world_with_reputation(people)
    }
    #[cfg(test)]
    pub(crate) fn river_with(people: &[Part], include: impl Fn(beasts::Beast) -> bool) -> Self {
        foot::prepare();
        let mobs = beasts::settle()
            .into_iter()
            .filter(|(_, f)| include(f.beast.as_ref().unwrap().kind));
        Self::world_with_reputation(people.iter().map(Part::begin).chain(mobs).collect())
    }
    // Arena trials may use the same terrain through `populate`.
    fn world_with_reputation(people: Vec<(Actor, Fighter)>) -> Self {
        let mut server = Self::populate(people);
        server.state.play.as_mut().unwrap().incidents.enabled = true;
        server
    }
    pub(crate) fn populate(people: Vec<(Actor, Fighter)>) -> Self {
        let mut server = Self::new(super::LIVE);
        let s = &mut server.state;
        s.effects.clear();
        let mut play = Play::default();
        (s.actors, play.fighters) = people.into_iter().unzip();
        for (id, (a, f)) in s.actors.iter().zip(&mut play.fighters).enumerate() {
            if stay::empty(a, f) {
                play.free.push_back((id, 0));
            } else {
                play.lives += 1;
                f.life = play.lives;
            }
        }
        let count = s.actors.len();
        s.actors
            .extend(GROWN.iter().map(|(at, kind)| untouched(*at, *kind)));
        let mut special: std::collections::BTreeMap<_, _> =
            (TERRAIN.spots.iter().filter(|(sort, _)| !sort.plant()))
                .zip(count + TERRAIN.orchard.len()..)
                .map(|((sort, _), id)| (id, *sort))
                .collect();
        for &(sort, at) in &TERRAIN.below {
            if let Some(kind) = sort.body() {
                special.insert(s.actors.len(), sort);
                let mut root = untouched(at, kind);
                root.lift = cave::FLOOR;
                s.actors.push(root);
            }
        }
        play.items = goods(&play.balance).into();
        play.land.solid = Some(&WORLD);
        play.herds = beasts::HERDS.clone();
        play.land.grove = Some(Arc::new(Grove::new(&s.actors)));
        play.land.special = Arc::new(special);
        let plants = TERRAIN.spots.iter().filter(|(sort, _)| sort.plant());
        play.plants = plants.map(|&(sort, at)| Plant::new(sort, at)).collect();
        play.plants.extend(
            TERRAIN
                .below
                .iter()
                .filter(|(s, _)| s.plant())
                .map(|&(s, p)| Plant {
                    lift: cave::FLOOR,
                    ..Plant::new(s, p)
                }),
        );
        for p in &mut s.actors[..count] {
            p.lift = WORLD.stand(p.at, p.lift);
        }
        s.play = Some(play);
        server
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_goods_below_are_on_reachable_stone() {
        let mut bad = vec![];
        let mut all = std::collections::HashSet::new();
        for &(sort, p) in &TERRAIN.below {
            all.insert(sort);
            let reached = (0..8).any(|i| {
                foot::reached(
                    p + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4),
                    8,
                )
            });
            if !reached
                || !WORLD.room(p, cave::FLOOR)
                || !cave::PLAN.under(p)
                || cave::depth(p) > 0.
                || cave::ramp(p).is_some()
            {
                bad.push((sort, p));
            }
            assert!(
                TERRAIN
                    .below
                    .iter()
                    .all(|&(_, q)| q == p || p.distance(q) > 1.5)
            );
        }
        assert_eq!(
            all,
            [Sort::Slate, Sort::Quartz, Sort::Mushrooms]
                .into_iter()
                .collect()
        );
        assert!(bad.is_empty(), "{bad:?}");
    }
    #[test]
    fn what_stands_below_leaves_the_ways_open() {
        let mut bad = vec![];
        for m in &TERRAIN.buried {
            let dry = cave::depth(m.at) <= 0. && cave::lake(m.at) < 0.;
            let level = (0..8).all(|i| {
                let p = m.at + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * 0.6;
                cave::drop(p) == cave::drop(m.at)
            });
            if !dry || !level || !cave::PLAN.under(m.at) || cave::ramp(m.at).is_some() {
                bad.push(("stands badly", m.at));
            }
            if matches!(m.site, crate::terrain::Site::Urn) {
                continue;
            }
            let near = |q: &&crate::terrain::Landmark| q.at != m.at && q.at.distance(m.at) < 0.8;
            if TERRAIN.buried.iter().any(|q| near(&q)) {
                bad.push(("two in one place", m.at));
            }
        }
        for way in cave::WAYS {
            for w in way.windows(2) {
                let along = (w[1] - w[0]).normalize();
                for i in 0..(w[0].distance(w[1]) / 2.) as usize {
                    let p = w[0] + along * i as f32 * 2.;
                    let open = (-3..=3).any(|k| {
                        let p = p + along.perp() * k as f32;
                        foot::reached(p, 8) && WORLD.room(p, cave::FLOOR)
                    });
                    if !open {
                        bad.push(("way shut", p));
                    }
                }
            }
        }
        for &(at, _) in cave::HALLS {
            let mut around =
                (0..24).map(|i| at + Vec2::from_angle(i as f32 * 0.7) * (0.5 + 0.12 * i as f32));
            if !around.any(|p| foot::reached(p, 8)) {
                bad.push(("hall shut", at));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    #[test]
    fn the_world_is_grown_and_leaves_room() {
        let s = Server::world();
        let actors = &s.state.actors;
        let (people, wild) = actors.split_at(6);
        assert!(
            people
                .iter()
                .all(|a| a.kind == Body::Person && depth(a.at) == 0.)
        );
        assert!(wild.iter().all(|a| a.kind != Body::Person));
        assert!((7000..10000).contains(&wild.len()), "{}", wild.len());
        let rocks = wild.iter().filter(|a| a.kind == Body::Rock).count();
        assert!((300..650).contains(&rocks), "{rocks}");
        for kind in [Tree::Pine, Tree::Oak, Tree::Gold, Tree::Fruit] {
            assert!(wild.iter().any(|a| species(a.at) == kind), "{kind:?}");
        }
        let lying = &s.state.play.as_ref().unwrap().items;
        // Hemp rope lies in two places, and three potions are one pile.
        assert_eq!(lying.len(), 7);
        let potions = lying.iter().filter(|l| l.info().id == "T01");
        assert_eq!(potions.map(|l| l.count).collect::<Vec<_>>(), [3]);
        for l in lying {
            let floor = (l.lift / STOREY).round() as usize;
            println!("{} {floor} {:.2} {:.2}", l.info().id, l.at.x, l.at.y);
            assert!(foot::reached(l.at, floor), "{l:?}");
        }
        for (i, a) in lying.iter().enumerate() {
            assert_ne!(a.info().id, items::THREEFOLD);
            assert_ne!(a.info().kind, items::Kind::Relic);
            for b in &lying[..i] {
                assert!(a.at.distance(b.at) >= items::ITEM_GAP, "{a:?} {b:?}");
            }
        }
        for a in people {
            assert!(TOWN.iter().all(|p| !p.inside(a.at, 0)), "{}", a.at);
        }
    }

    #[test]
    fn one_line_is_enough_for_any_item_of_the_game() {
        let list = |all: &mut dyn Iterator<Item = items::ItemIndex>| {
            let rows = all.map(|i| format!("{} | 1 | 5", items::ITEMS[usize::from(i)].name));
            let rows: Vec<_> = rows.collect();
            let text = include_str!("../../tests/data/balance.txt");
            let (before, _) = text.split_once("[goods]").unwrap();
            Balance::read(&format!("{before}[goods]\n{}\n", rows.join("\n"))).unwrap()
        };
        let count = items::ITEMS.len() as items::ItemIndex;
        let began = std::time::Instant::now();
        let all = goods(&list(&mut (0..count)));
        println!(
            "all goods in {:.1} ms",
            began.elapsed().as_secs_f32() * 1000.
        );
        assert!(all.iter().map(|l| l.item).eq(0..count));
        for (i, a) in all.iter().enumerate() {
            let floor = (a.lift / STOREY).round() as usize;
            assert!(foot::reached(a.at, floor), "{a:?}");
            let apart = |b: &items::Loose| a.at.distance(b.at) >= items::ITEM_GAP;
            assert!(all[..i].iter().all(apart), "{a:?}");
        }
        assert!(goods(&list(&mut std::iter::empty())).is_empty());
    }

    /// Prints how long a step takes in the village. Run it with `--ignored --nocapture`.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn step_time() {
        // The same run five times. The fastest of each tick counts, so that other work on the
        // machine does not.
        let runs: Vec<_> = (0..5).map(|_| timed_run()).collect();
        let ticks: Vec<f64> = (0..runs[0].len())
            .map(|t| runs.iter().map(|r| r[t]).fold(f64::MAX, f64::min))
            .collect();
        for (name, k) in [("walking", 0), ("casting", 1), ("falling", 2)] {
            let mut v = ticks[k * 1000..(k + 1) * 1000].to_vec();
            v.sort_by(f64::total_cmp);
            let mean = v.iter().sum::<f64>() / v.len() as f64;
            println!(
                "{name}: mean {mean:.3} ms, 99% {:.3} ms, longest {:.3} ms",
                v[989], v[999]
            );
        }
    }
    /// How long each tick takes: six characters walk, then cast, then fall again and again.
    fn timed_run() -> Vec<f64> {
        use crate::sim::{Spell::*, play::Action};
        let mut s = Server::world();
        for (i, a) in s.state.actors.iter_mut().take(6).enumerate() {
            a.at = START + Vec2::from_angle(i as f32 * 1.05) * if i == 0 { 0. } else { 3.2 };
        }
        for f in &mut s.state.play.as_mut().unwrap().fighters {
            f.endless = true;
        }
        s.play_step([Pad::default(); 2]);
        let spells = [
            Beam, Fire, Spark, Nova, Ice, Strike, Vortex, Orb, Chain, Dome,
        ];
        let mut took = vec![];
        for t in 0..3000usize {
            let way = Vec2::from_angle(t as f32 * 0.013);
            let mut pad = Pad {
                aim: way,
                ground: way * 3.,
                movement: way,
                sprint: t % 400 > 200,
                ..Default::default()
            };
            if t >= 1000 && t % 50 < 40 {
                pad.action = Some(Action::Cast(spells[t / 50 % spells.len()]));
                pad.power = 1 + (t / 50 % 3) as u8;
            }
            if t >= 2000 {
                for a in s.state.actors.iter_mut().take(6) {
                    a.hp = if t % 240 < 120 { 0. } else { 100. };
                }
            }
            let start = std::time::Instant::now();
            s.play_step([pad, pad]);
            took.push(start.elapsed().as_secs_f64() * 1e3);
        }
        took
    }
}

#[cfg(test)]
mod steady {
    use super::*;

    #[test]
    fn a_resting_tree_is_the_same_between_two_ticks() {
        let mut s = Server::world();
        s.play_step([Pad::default()]);
        let old = s.snapshot().clone();
        s.play_step([Pad::default()]);
        let new = s.snapshot();
        let (mut moved, mut changed) = (0, 0);
        let first = new.play.as_ref().unwrap().fighters.len();
        for k in 0..50 {
            let shown = new.since(&old, k as f32 / 50.).unwrap();
            for (a, b) in new.actors.iter().zip(&shown.actors).skip(first) {
                moved += u32::from(a.at != b.at);
                changed += u32::from(species(a.at) != species(b.at));
            }
        }
        assert_eq!(
            (moved, changed),
            (0, 0),
            "of {}",
            50 * (new.actors.len() - first)
        );
    }
}
