//! Chapters of the handbook that hold numbers of the game. The prose stands in `chapters/*.md`
//! with a `%name%` for each number, which is filled in from the balance and from the tables of
//! the simulation, so that a chapter never says another number than the game.
use super::{places, shelves};
use crate::{
    bots::{self, spots::word},
    build::TOWN,
    sim::{
        Action, Balance, Beast, DT, Skill, Sort, Spell, foot, ghost,
        items::{self, ALL_PAGES, BELT, ITEMS, Kind, PACK_SLOTS},
        start,
        teleport::{CIRCLES, Circle},
    },
    terrain::TERRAIN,
};
use glam::Vec2;
use std::collections::BTreeMap;

/// Name, when to load it, and the prose.
const CHAPTERS: [(&str, &str, &str); 10] = [
    (
        "race",
        "The task of the teams: how points count, what the game allows, stealing, deals, killing and what it costs, when things come back. Load it to decide what to do next for your team.",
        include_str!("chapters/race.md"),
    ),
    (
        "runes",
        "Every spell: reach, damage, price, two and three runes, pages and books, healing, reviving, wards, and what works together. Load it before you cast, or to choose a spell.",
        include_str!("chapters/runes.md"),
    ),
    (
        "fighting",
        "Weapons, bow, shield, armor, stamina, what a roll dodges, many opponents, running away, whole fights. Load it before you write how you fight or flee.",
        include_str!("chapters/fighting.md"),
    ),
    (
        "mobs",
        "Animals and monsters: where they live, health, attacks and how they return. Load it before you hunt or when one attacks you.",
        include_str!("chapters/mobs.md"),
    ),
    (
        "levels",
        "All eighteen skills: what teaches each, how much, how long a level takes, what it brings, and good ways to raise it alone or with a teammate. Load it to raise a skill.",
        include_str!("chapters/levels.md"),
    ),
    (
        "things",
        "Gear and metals, what goes where on the body, belt, pack and its room, meals, potions, picking up, dropping and giving, teleport tablets. Load it when you handle things.",
        include_str!("chapters/things.md"),
    ),
    (
        "dying",
        "The two kinds of ghost, the grave, how to live again, what is lost, how to raise others. Load it when you died, or to prepare for it.",
        include_str!("chapters/dying.md"),
    ),
    (
        "world",
        "The land: coordinates, towns, houses, storeys, water, and the gear that lies in houses. For rocks and plants, see spots. For animals and monsters, see mobs.",
        include_str!("chapters/world.md"),
    ),
    (
        "spots",
        "Where each kind of plant, tree and rock stands, with coordinates. Load it when you look for something to gather.",
        include_str!("chapters/spots.md"),
    ),
    (
        "talking",
        "Speaking near and to the party over any distance, who hears it, whom it wakes, and how to tell a place. Load it to talk to others or to work with a team.",
        include_str!("chapters/talking.md"),
    ),
];

/// Name, when to load it, and the text with the numbers of this balance.
pub fn all(n: &Balance) -> impl Iterator<Item = (&'static str, &'static str, String)> {
    let facts = facts(n);
    CHAPTERS
        .map(|(name, about, text)| (name, about, fill(text, &facts)))
        .into_iter()
}
type Facts = BTreeMap<&'static str, String>;

fn fill(text: &str, facts: &Facts) -> String {
    let mut out = String::new();
    for (i, part) in text.split('%').enumerate() {
        match i % 2 {
            0 => out += part,
            _ => {
                out += facts
                    .get(part)
                    .unwrap_or_else(|| panic!("no fact {part:?}"))
            }
        }
    }
    out
}
/// With two digits at most, and none that says nothing.
fn num(v: impl Into<f64>) -> String {
    format!("{}", (v.into() * 100.).round() / 100.)
}
fn seconds(ticks: u32) -> String {
    num(f64::from(ticks) * f64::from(DT))
}
fn list<T>(all: impl IntoIterator<Item = T>, between: &str, tell: impl Fn(T) -> String) -> String {
    all.into_iter().map(tell).collect::<Vec<_>>().join(between)
}
fn at(p: Vec2) -> String {
    format!("{},{}", p.x.round(), p.y.round())
}

fn facts(n: &Balance) -> Facts {
    let mut f = Facts::new();
    let l = &n.levels;
    let to_next = |level: u8| l.start(level + 1) - l.start(level);
    let work = |level: u8| to_next(level) / l.worth(level);
    f.insert("top", l.top.to_string());
    f.insert("low", l.of(0.).to_string());
    f.insert("count", Skill::RACE.len().to_string());
    f.insert("most", (Skill::RACE.len() * usize::from(l.top)).to_string());
    f.insert("first", num(work(1).round()));
    f.insert("last", num((work(l.top - 1) / 60.).round()));
    f.insert(
        "whole",
        num(((1..l.top).map(work).sum::<f64>() / 3600.).round()),
    );
    f.insert("pay", num(l.worth(1)));
    f.insert("richer", num((l.worth(2) / l.worth(1) - 1.) * 100.));
    f.insert("skills", skills(n));
    let rows = [1]
        .into_iter()
        .chain((5..l.top).step_by(5))
        .chain([l.top - 1]);
    f.insert(
        "levels",
        list(rows, "\n", |level| {
            let next = to_next(level);
            let time = work(level);
            let time = match time < 100. {
                true => format!("{} s", num(time.round())),
                false => format!("{} min", num((time / 6.).round() / 10.)),
            };
            let points = next / f64::from(n.lessons.strength);
            format!(
                "| {level} | {} | {time} | {} |",
                next.round(),
                points.round()
            )
        }),
    );
    f.insert("lesson", num(n.lessons.strength));
    f.insert("health", num((n.lessons.health * 100.).round()));

    let [_, two, three] = n.fighting.runes;
    f.insert("two", two.to_string());
    f.insert("three", three.to_string());
    f.insert(
        "powers",
        list(1..=3, "\n", |p: u8| {
            let i = usize::from(p) - 1;
            format!(
                "| {p} | {} | {}x | {} | {} s | {} |",
                n.rune_cost(p),
                num(n.strength(p)),
                n.fighting.runes[i],
                seconds(n.cast_ticks(Spell::Spark, p)),
                num(n.casting.own[i]),
            )
        }),
    );
    f.insert("one", n.rune_cost(1).to_string());
    f.insert("stream", seconds(n.holding.stream));
    f.insert("upkeep", seconds(n.holding.upkeep));
    f.insert("ward", num(n.holding.ward));
    f.insert("strike", seconds(n.holding.strike));
    f.insert("spells", spells(n));
    f.insert(
        "pages",
        list(ALL_PAGES.iter().zip(n.pages), "\n", |(id, casts)| {
            format!("| {} `{id}` | {casts} |", shelves::name_of(id))
        }),
    );
    f.insert(
        "books",
        list(&items::BOOKS, ", ", |(id, room)| {
            format!("{room} pages (`{id}`)")
        }),
    );
    f.insert("heal", num(n.healing.heal));
    f.insert("own", num(n.casting.own[0]));
    f.insert("risen", num(n.healing.risen));
    f.insert("revives", n.page_uses("X04").to_string());
    f.insert("water", num(n.healing.water));

    f.insert("metals", (1..=5).map(metal).collect::<Vec<_>>().join(" / "));
    f.insert("weapons", weapons(n));
    f.insert("armor", {
        let by = |tier: u8| num(n.armor.iter().sum::<f32>() * f32::from(tier));
        format!(
            "a whole set of {} {}, of {} {}",
            metal(1),
            by(1),
            metal(5),
            by(5)
        )
    });
    f.insert("shield", num(n.weapons.shield * 100.));
    let s = &n.stamina;
    for (name, v) in [
        ("stamina", s.all),
        ("roll", s.roll),
        ("dash", s.dash),
        ("sprint", s.sprint),
        ("wait", s.wait),
        ("back", s.back),
        ("again", s.again),
    ] {
        f.insert(name, num(v));
    }
    f.insert(
        "animals",
        list(here(), "\n", |kind| {
            let a = n.animal(kind);
            let blows: Vec<_> = (kind.row().moves.iter().zip(&a.moves))
                .filter(|(_, might)| might.damage > 0.)
                .map(|(m, might)| format!("{} {}", m.name, num(might.damage)))
                .collect();
            format!(
                "| `{}` | {} | {} |",
                kind.name(),
                num(a.health),
                blows.join(", ")
            )
        }),
    );
    f.insert("returns", returns(n));
    let [one, two, three, four, _] = crate::sim::stakes::PACK_COUNTS;
    f.insert(
        "stakes",
        format!(
            "| 0 | Nothing. You stand outside the wasteland or underground. |\n\
             | 1 to 3 | The best {one}, {two} or {three} stacks in your pack |\n\
             | 4 | The best {four} stacks and your best worn piece |\n\
             | 5 | Everything you carry, even your tools |"
        ),
    );

    f.insert("columns", list(1..=5, " | ", |tier| metal(tier).into()));
    f.insert("lines", "---|".repeat(5));
    f.insert("gear", gear());
    let kind = |kind: Kind| {
        let all = ITEMS.iter().filter(move |i| i.kind == kind);
        list(all, " ", |i| format!("`{}`", i.id))
    };
    f.insert("bows", kind(Kind::Bow));
    f.insert("staffs", kind(Kind::Staff));
    f.insert("wands", kind(Kind::Wand));
    f.insert("belt", list(BELT, ", ", |b| b.0.into()));
    f.insert("pack", PACK_SLOTS.to_string());
    f.insert("potion", num(n.potions.health));
    f.insert("haste", seconds(n.potions.haste));
    f.insert("endurance", seconds(n.potions.endurance));
    f.insert("effort", num(n.potions.effort * 100.));
    let tablet = |c: &Circle| format!("{} (`{}`)", c.name, ITEMS[usize::from(c.tablet)].id);
    f.insert("circles", list(CIRCLES.iter(), ", ", tablet));
    f.insert("cast", seconds(n.teleport.cast));
    f.insert("alone", n.teleport.alone.to_string());
    f.insert("party", n.teleport.party.to_string());
    f.insert("mounts", n.teleport.mounts.to_string());
    f.insert("saddle_reach", num(crate::sim::mounts::TRAVEL));
    f.insert("reach", num(n.teleport.reach));
    f.insert("vanish", (super::goods::VANISH / 60).to_string());
    f.insert("decay", (super::goods::DECAY / 60).to_string());

    f.insert("tether", num(ghost::TETHER));
    f.insert("grave", num(n.healing.grave));
    f.insert("letters", bots::TEXT_MOST.to_string());
    f.insert("stays", num(super::script::STAYS));

    f.insert("from", at(TERRAIN.low));
    f.insert("to", at(TERRAIN.high));
    f.insert("storey", num(crate::build::STOREY));
    land(&mut f, n);
    f
}

fn teaches(skill: Skill) -> &'static str {
    match skill {
        Skill::Health => "all fighting and healing, a part of what the others learn",
        Skill::Strength => "damage with weapons and tools in the hand",
        Skill::Defense => "damage that your raised shield and your armor stop",
        Skill::Archery => "damage with arrows",
        Skill::Arcana => "damage with arcane, fire, ice, storm and wind",
        Skill::Devotion => "healing others, and what your held wards stop",
        Skill::Mining => "breaking rocks with a pickaxe",
        Skill::Forestry => "felling trees with an axe",
        Skill::Foraging => "picking plants, with a sickle or bare hands",
        Skill::Smithing => "making bars, tools, weapons and armor",
        Skill::Fletching => "making bows, arrows, staffs and wands",
        Skill::Tailoring => "making leather, cloth, clothes and books",
        Skill::Goldsmithing => "cutting stones and making jewelry",
        Skill::Enchanting => "carving runes, tablets and pages",
        Skill::Alchemy => "brewing potions",
        Skill::Taming => "catching, riding and tending mounts",
        Skill::Cooking => "milling wheat and making meals",
        Skill::Fishing => "catching fish",
    }
}
fn skills(n: &Balance) -> String {
    let [_, two, three] = n.fighting.runes;
    let more = format!("up to {} percent more damage", num(n.fighting.damage));
    let runes = format!("casts with two runes from {two}, three from {three}");
    let kinds = |skill: Skill, all: &str| {
        let mut from: Vec<_> = (Sort::ALL.into_iter())
            .filter(|s| n.work(*s).skill == skill)
            .map(|s| n.work(s).level)
            .collect();
        from.sort_unstable();
        from.dedup();
        format!("more {all} at {}", list(from, ", ", |l| l.to_string()))
    };
    list(Skill::ALL, "\n", |skill| {
        let brings = match skill {
            Skill::Health => format!("up to {} percent more health", num(n.fighting.health)),
            Skill::Defense => format!("up to {} percent less suffered", num(n.fighting.defense)),
            Skill::Strength | Skill::Archery => more.clone(),
            Skill::Arcana => format!("{more}, {runes}"),
            Skill::Devotion => format!("more healing for others, {runes}"),
            Skill::Mining => format!("{}, better finds", kinds(skill, "rocks")),
            Skill::Forestry => kinds(skill, "trees"),
            Skill::Foraging => kinds(skill, "plants"),
            Skill::Taming => "camel at 10, horse at 20, ibex at 30".into(),
            Skill::Fishing => "fish bite sooner".into(),
            _ => "more things to make".into(),
        };
        format!("| `{}` | {} | {brings} |", word(skill), teaches(skill))
    })
}
/// The first word of the sword's bar: Bronze, Iron and so on.
fn metal(tier: u8) -> &'static str {
    let axe = ITEMS.iter().find(|i| i.kind == Kind::Axe && i.tier == tier);
    axe.and_then(|i| i.name.split(' ').next()).unwrap_or("-")
}
fn spells(n: &Balance) -> String {
    list(shelves::spells(), "\n", |s| {
        let hit = num(n.blow(s, 0.));
        let damage = match s {
            // Nobody is hurt by them.
            Spell::Push | Spell::Gust | Spell::Vortex | Spell::Ice | Spell::Flash => "-".into(),
            Spell::Inferno => format!("{hit} to {}", num(n.blow(s, 1.))),
            _ if n.blow(s, 0.) == 0. => "-".into(),
            _ if s.stream() => format!("{} a second", num(n.blow(s, 0.) / DT)),
            _ => hit,
        };
        let reach = match bots::reach(s) {
            0. => "you".into(),
            far => num((far * 10.).round() / 10.),
        };
        let page = if s.page().is_some() { " (page)" } else { "" };
        let name = shelves::word(s);
        format!(
            "| `{name}`{page} | {reach} | {damage} | {} |",
            shelves::does(s)
        )
    })
}
fn weapons(n: &Balance) -> String {
    let row = |name: &str, how: &str, damage: &dyn Fn(u8) -> f32| {
        let by = list(1..=5, " / ", |tier| num((damage(tier) * 10.).round() / 10.));
        format!("| {name} | {by} | {how} |")
    };
    let melee = |action| move |tier| n.strike(action).unwrap_or(0.) * n.tier_damage(tier);
    let fist = n.strike(Action::Punch).unwrap_or(0.);
    [
        row(
            "Sword",
            "all before you in a wide arc, fast",
            &melee(Action::Sword),
        ),
        row(
            "Knife",
            "the nearest one, very fast, a roll does not help against it",
            &melee(Action::Knife),
        ),
        row(
            "Staff",
            "all before you in a wide arc, slow, throws them back",
            &melee(Action::Staff),
        ),
        row("Wand", "the nearest one, fast", &melee(Action::Wand)),
        row(
            "Axe, pickaxe",
            "the nearest one, very slow",
            &melee(Action::Axe),
        ),
        row(
            "Bow, drawn fully, arrow of the same metal",
            "the first body on the way",
            &|tier| crate::sim::arrow::damage(tier, tier, n)[1],
        ),
        format!(
            "| Bare fist, other tools | {} | the nearest one, teaches nothing |",
            num(fist)
        ),
    ]
    .join("\n")
}
/// The kinds of mobs that live somewhere in the land.
fn here() -> impl Iterator<Item = Beast> {
    let lives = |kind: &Beast| TERRAIN.herds.iter().any(|h| h.0 == *kind);
    Beast::ALL.iter().copied().filter(lives)
}
fn returns(n: &Balance) -> String {
    let mut by: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    for sort in Sort::ALL {
        let minutes = n.work(sort).back / 60;
        by.entry(minutes)
            .or_default()
            .push(format!("`{}`", sort.slug()));
    }
    for kind in here() {
        let minutes = n.animal(kind).back / 60;
        by.entry(minutes)
            .or_default()
            .push(format!("`{}`", kind.name()));
    }
    list(by, "\n", |(minutes, all)| {
        format!("| {} | {minutes} |", all.join(" "))
    })
}
fn gear() -> String {
    const ROWS: [(&str, &str, Kind); 8] = [
        ("Sword", "main hand", Kind::Sword),
        ("Knife", "either hand", Kind::Knife),
        ("Shield", "off hand", Kind::Shield),
        ("Helm", "head", Kind::Helm),
        ("Cuirass", "chest", Kind::Cuirass),
        ("Greaves", "legs", Kind::Greaves),
        ("Arrows", "arrows", Kind::Arrow),
        ("Arrowheads", "pack", Kind::Fletching),
    ];
    let mut rows: Vec<_> = ROWS
        .map(|(name, goes, kind)| (name, goes.to_string(), kind))
        .into();
    for (tool, kind) in BELT {
        // The knife of the belt is the one of the hand.
        if kind != Kind::Knife {
            rows.push((tool, "belt".into(), kind));
        }
    }
    list(rows, "\n", |(name, goes, kind)| {
        let ids = list(1..=5, " | ", |tier| {
            let named = |i: &&items::Item| {
                i.kind == kind && i.tier == tier && (tier > 1 || i.name.starts_with(metal(1)))
            };
            let first = ITEMS
                .iter()
                .find(named)
                .or_else(|| ITEMS.iter().find(|i| i.kind == kind && i.tier == tier));
            first.map_or("-".into(), |i| format!("`{}`", i.id))
        });
        format!("| {name} | {goes} | {ids} |")
    })
}

/// Places, goods, spots and herds.
fn land(f: &mut Facts, n: &Balance) {
    // What lies in a building, by storey, and from where all of it is seen.
    let mut inside: BTreeMap<&str, BTreeMap<u8, Vec<(Vec2, Vec<&str>)>>> = BTreeMap::new();
    for good in start::goods(n) {
        let storey = crate::build::storey_at(good.lift);
        let home = (TOWN.iter())
            .filter(|p| p.is_building())
            .find(|p| p.inside(good.at, usize::from(storey)));
        let name = home.map_or("the start", |p| called(p.middle()));
        let id = ITEMS[usize::from(good.item)].id;
        let floors = inside.entry(name).or_default();
        let heaps = floors.entry(storey).or_default();
        match (heaps.iter_mut()).find(|h| h.0.distance(good.at) < SEEN) {
            Some(heap) => heap.1.push(id),
            None => heaps.push((good.at, vec![id])),
        }
    }
    let (full, bare): (Vec<_>, Vec<_>) =
        (places::all().iter()).partition(|p| inside.contains_key(p.name));
    let short = |name: &str| name.trim_start_matches("the ").to_string();
    f.insert(
        "places",
        list(full, "\n", |p| {
            let goods = list(&inside[p.name], "; ", |(storey, heaps)| {
                list(heaps, "; ", |(spot, ids)| match storey {
                    0 => format!("{}: {}", at(*spot), ids.join(" ")),
                    _ => format!("floor +{storey} at {}: {}", at(*spot), ids.join(" ")),
                })
            });
            format!("| {} | {} | {goods} |", short(p.name), at(p.at))
        }),
    );
    let lies = |id: &str| {
        inside.iter().find_map(|(name, floors)| {
            let (storey, spot) = floors.iter().find_map(|(storey, heaps)| {
                let heap = heaps.iter().find(|h| h.1.contains(&id))?;
                Some((storey, heap.0))
            })?;
            Some(match storey {
                0 => format!("{name} on the ground floor, {}", at(spot)),
                _ => format!("{name} on floor +{storey}, {}", at(spot)),
            })
        })
    };
    // The first things to look for, read out as an example of how to find the others.
    let tools = BELT.iter().filter_map(|(_, kind)| {
        let tool = ITEMS.iter().find(|i| i.kind == *kind && i.tier == 1)?;
        Some(format!("{} `{}`: {}.", tool.name, tool.id, lies(tool.id)?))
    });
    f.insert("tools", tools.collect::<Vec<_>>().join(" "));
    let back = || n.goods.iter().map(|g| g.minutes);
    f.insert("soon", num(back().reduce(f32::min).unwrap_or(0.)));
    f.insert("late", num(back().reduce(f32::max).unwrap_or(0.)));
    f.insert(
        "bare",
        list(bare, "; ", |p| format!("{} {}", short(p.name), at(p.at))),
    );
    let mut spots: BTreeMap<&str, Vec<Vec2>> = BTreeMap::new();
    // Only pupils reach what grows in First Bell, and their lessons name the places.
    let open = |p: &Vec2| !crate::sim::bell::inside(*p);
    for (sort, p) in TERRAIN.spots.iter().filter(|(_, p)| open(p)) {
        // One place for all that stand close together.
        let all = spots.entry(sort.slug()).or_default();
        if all.iter().all(|q| q.distance(*p) > GROUP) {
            all.push(*p);
        }
    }
    f.insert(
        "spots",
        list(&spots, "\n", |(kind, all)| {
            format!("| `{kind}` | {} |", list(all, "; ", |p| at(*p)))
        }),
    );
    let stops = |all: &[Vec2]| {
        list(all, ", ", |p| {
            format!("place({}, {})", p.x.round(), p.y.round())
        })
    };
    f.insert("slate", stops(&spots[Sort::Slate.slug()]));
    let [from, to] = TERRAIN.grove;
    let mut round: Vec<_> = TERRAIN
        .herds
        .iter()
        .filter(|h| h.4 == 0. && !h.0.door())
        .map(|h| h.2)
        .filter(|at| at.cmpge(from).all() && at.cmple(to).all())
        .collect();
    round.extend(
        spots[Sort::Heartleaf.slug()]
            .iter()
            .filter(|at| at.cmpge(from).all() && at.cmple(to).all()),
    );
    f.insert("round", stops(&round));
    let mut herds: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (kind, count, p, _, lift) in &TERRAIN.herds {
        let floor = if *lift < 0. { " underground" } else { "" };
        herds
            .entry(kind.name())
            .or_default()
            .push(format!("{}{floor} ({count})", at(*p)));
    }
    f.insert(
        "herds",
        list(herds, "\n", |(kind, all)| {
            format!("| `{kind}` | {} |", all.join("; "))
        }),
    );
}
/// The name of the place whose middle this is, found as `places` finds where it is.
fn called(middle: Vec2) -> &'static str {
    let at = foot::nearest(middle, |_| true).map_or(middle, |p| p.0);
    let place = places::all().iter().find(|s| s.at == at);
    place.map_or("the start", |s| s.name)
}
/// Metres within which one sees all of a group of spots.
const GROUP: f32 = 12.;
/// The same for what lies in a house.
const SEEN: f32 = 6.;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Numbers;

    fn code_out(text: &str) -> String {
        let prose: String = text.split("```").step_by(2).collect();
        prose.split('`').step_by(2).collect()
    }
    #[test]
    fn the_prose_holds_no_number_and_every_fact_is_used() {
        let facts = facts(&Numbers::default());
        let mut unused: Vec<_> = facts.keys().copied().collect();
        for (name, about, text) in CHAPTERS {
            assert!(text.split('%').count() % 2 == 1, "{name}");
            let own: String = text.split('%').step_by(2).collect();
            for line in code_out(&own).lines() {
                let line = line
                    .trim_start()
                    .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
                assert!(
                    !line.contains(|c: char| c.is_ascii_digit()),
                    "{name}: {line}"
                );
            }
            assert!(about.len() <= 200, "{name}: {}", about.len());
            for used in text.split('%').skip(1).step_by(2) {
                unused.retain(|u| *u != used);
            }
        }
        assert!(unused.is_empty(), "{unused:?}");
    }
    #[test]
    fn chapters_are_short_and_tell_no_luck() {
        for (name, _, text) in all(&Numbers::default()) {
            println!("{name}: {} bytes", text.len());
            if std::env::var_os("SHOW").is_some() {
                println!("{text}");
            }
            assert!(text.len() <= 7168, "{name}: {}", text.len());
            assert!(
                !text.contains("chance") && !text.contains("| - | - | -"),
                "{name}"
            );
        }
    }
    #[test]
    fn everything_that_lies_or_stands_somewhere_is_in_the_world() {
        let n = Numbers::default();
        let text = |name| all(&n).find(|c| c.0 == name).unwrap().2;
        let (world, gathering) = (text("world"), text("spots"));
        for good in start::goods(&n) {
            let id = ITEMS[usize::from(good.item)].id;
            assert!(world.contains(id), "{id}");
        }
        for (sort, _) in &TERRAIN.spots {
            assert!(gathering.contains(&format!("| `{}` |", sort.slug())));
        }
        // Whoever rang the bell would stand before the gate for ever.
        for (_, p) in (TERRAIN.spots.iter()).filter(|(_, p)| crate::sim::bell::inside(*p)) {
            assert!(!gathering.contains(&at(*p)), "{p}");
        }
        for p in places::all() {
            assert!(
                world.contains(p.name.trim_start_matches("the ")),
                "{}",
                p.name
            );
        }
    }
    #[test]
    fn another_balance_gives_other_numbers() {
        let text = include_str!("../../assets/balance.txt");
        let tell = |text: &str| {
            let n = Balance::read(text).unwrap();
            all(&n).map(|c| c.2).collect::<String>()
        };
        let was = tell(text);
        for (line, new, says) in [
            (
                "Strike  | 35",
                "Strike  | 41",
                "| `strike` (page) | 10 | 41 |",
            ),
            ("Sword | 24", "Sword | 30", "| Sword | 30 / "),
            (
                "Revive page  | 3",
                "Revive page  | 7",
                "| Revive page `X04` | 7 |",
            ),
            (
                "level for two runes                  | 10",
                "level for two runes | 12",
                "two runes from 12",
            ),
            (
                "health after rising at a grave           | 40",
                "health after rising at a grave | 33",
                "| 33 |",
            ),
        ] {
            assert!(text.contains(line) && !was.contains(says), "{line}");
            assert!(tell(&text.replace(line, new)).contains(says), "{says}");
        }
    }
}
