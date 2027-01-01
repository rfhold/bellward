//! What an author can read about the world: the handbook, the catalogs and the form of a look.
//! All numbers come from the tables of the simulation.
use super::{places, race::Standing, recipes, sheet::Met};
use crate::{
    bots::{Bonds, Element, reach},
    sim::{
        BOOK, Numbers, Spell,
        items::{ITEMS, Slot},
    },
};
use bellward_gate::{Handbook, Shelf, Topic};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

pub(super) fn word<T: serde::Serialize>(v: T) -> String {
    match serde_json::to_value(v) {
        Ok(Value::String(word)) => word,
        _ => String::new(),
    }
}
/// Ordinary spells and those that need a page.
pub fn spells() -> impl Iterator<Item = Spell> {
    BOOK.into_iter()
        .chain([Spell::Lance, Spell::Vortex, Spell::Breath])
}
pub(super) fn does(spell: Spell) -> &'static str {
    use Spell::*;
    match spell {
        Beam => {
            "A held ray that burns the first thing on its way. Two beams that meet stop each other."
        }
        Orb => "Quick small balls, one after the other while it is held.",
        Nova => "A ring around you that hits everybody near.",
        Fire => "A held stream of flames that sets a body on fire.",
        Breath => "A hotter stream of flames that spreads wider on impact.",
        Spark => "A ball of fire. More runes make it slower to cast and stronger.",
        Inferno => {
            "A great ball that bursts. It is gathered while you stand, flies slowly and pushes you back."
        }
        Chain => "Held lightning that jumps from one body to the next, whoever they are.",
        Burst => "A ring of lightning around you.",
        Strike => {
            "Lightning from the sky on a place. Its mark shows for a moment where it will fall: leave it, or meet it with a dome or a guard."
        }
        Shield => {
            "A held shield in front of you that throws back rays and balls. You stand while you hold it."
        }
        Wall => "A wall of light across the way that stops spells.",
        Dome => "A shell around you and whoever is inside with you. It stops spells from outside.",
        Mend => "A held circle around you that heals everybody in it, whoever they are.",
        Link => "A held ray that heals the first body on its way, whoever it is.",
        Revive => "Raises everybody fallen near you, whoever they are. It takes most of a second.",
        Push => "A gust forward that throws bodies back. Gathering makes it stronger.",
        Gust => "A ring of wind around you that throws everybody near back.",
        Ice => "A held stream of cold that slows and then freezes.",
        Flash => "A ring of cold around you.",
        Lance => "Splinters of ice that chill deeply.",
        Vortex => "A whirl on a place that pulls everybody in.",
    }
}
fn spell(s: Spell) -> Value {
    let n = Numbers::default();
    let page = s.page().map(|i| ITEMS[usize::from(i)]);
    let runes = [1, 2, 3].map(|power| n.rune_cost(power));
    json!({
        "name": word(s),
        "element": word(Element::ALL[s.element()]),
        "reach": tidy(json!(reach(s))),
        "runes": runes,
        "held": s.stream() || s.lasting(),
        "page": page.map(|p| p.id),
        "does": does(s),
    })
}
pub fn name_of(id: &str) -> &'static str {
    (ITEMS.iter().find(|i| i.id == id)).map_or("", |i| i.name)
}
/// In words that a script does not need, so they are only for reading.
fn item(i: usize) -> Value {
    let it = &ITEMS[i];
    let slot = match it.slot {
        Slot::Main => "main hand",
        Slot::Off => "off hand",
        Slot::Either => "either hand",
        Slot::Both => "both hands",
        Slot::Ammo => "arrows",
        Slot::Head => "head",
        Slot::Chest => "chest",
        Slot::Legs => "legs",
        Slot::Feet => "feet",
        Slot::Hands => "gloves",
        Slot::Cape => "cape",
        Slot::Ring => "ring",
        Slot::Necklace => "necklace",
        Slot::Pack => "pack",
    };
    let kind = format!("{:?}", it.kind).to_lowercase();
    let mut out =
        json!({ "id": it.id, "name": it.name, "worn": slot, "kind": kind, "tier": it.tier });
    if let Some(ability) = it.ability() {
        out["ability"] = json!(ability);
    }
    out
}
/// Whose shelf it is.
pub struct Eyes<'a> {
    pub me: &'a str,
    pub met: &'a BTreeMap<String, Met>,
    pub bonds: &'a Bonds,
    pub now: u64,
    pub race: Option<&'a Standing>,
}
fn person(name: &str, m: &Met, eyes: &Eyes) -> Value {
    json!({
        "name": name,
        "friend": eyes.bonds.friend(eyes.me, name),
        "party": eyes.bonds.parties.together(eyes.me, name),
        "first_met": m.first,
        "last_met": m.last,
        "seconds_ago": eyes.now.saturating_sub(m.last) / 1000,
        "fights": m.fights,
        "texts_heard": m.words,
    })
}
/// One thing, or all of them. `None`: there is no such thing.
pub fn look_up(shelf: &str, name: Option<&str>, eyes: &Eyes) -> Option<Value> {
    let met = eyes.met;
    let Some(name) = name else {
        return Some(match shelf {
            "spells" => spells().map(spell).collect(),
            "items" => (0..ITEMS.len()).map(item).collect(),
            "places" => places::all().iter().map(places::Spot::tell).collect(),
            "race" => (eyes.race.iter())
                .flat_map(|r| r.teams.iter().map(|t| r.tell(t)))
                .collect(),
            "people" => met.iter().map(|(n, m)| person(n, m, eyes)).collect(),
            "recipes" => recipes::all(),
            _ => return None,
        });
    };
    match shelf {
        "spells" => spells().find(|s| word(*s) == name).map(spell),
        "items" => (0..ITEMS.len()).find(|i| ITEMS[*i].id == name).map(item),
        "places" => places::find(name).map(places::Spot::tell),
        "race" => eyes.race.and_then(|r| Some(r.tell(r.score(name)?))),
        "people" => met.get(name).map(|m| person(name, m, eyes)),
        "recipes" => recipes::tell(name),
        _ => None,
    }
}

fn object(fields: Value) -> Value {
    json!({ "type": "object", "properties": fields })
}
fn list(of: Value) -> Value {
    json!({ "type": "array", "items": of })
}
fn or_null(mut of: Value) -> Value {
    of["type"] = json!([of["type"], "null"]);
    of
}
pub fn shelves() -> Vec<Shelf> {
    let (text, int) = (json!({ "type": "string" }), json!({ "type": "integer" }));
    let yes = json!({ "type": "boolean" });
    let shelf = |name: &str, about: &str, listed, schema| Shelf {
        name: name.into(),
        about: about.into(),
        listed,
        schema,
    };
    vec![
        shelf(
            "spells",
            "All spells: element, reach in metres, runes for level 1, 2 and 3, and the page it needs",
            true,
            object(json!({
                "name": text, "element": text, "reach": { "type": "number" },
                "runes": list(int.clone()), "held": { "type": "boolean" },
                "page": or_null(text.clone()), "does": text,
            })),
        ),
        shelf(
            "items",
            "All items by their id, as in me.pack and view.items",
            true,
            object(json!({
                "id": text, "name": text, "worn": text, "kind": text, "tier": int,
                "ability": { "type": "string", "description": "The power of a rare item" },
            })),
        ),
        shelf(
            "recipes",
            "Everything that can be made. /NAME of a thing or a material, by name or id, tells how it is made and what is made from it",
            true,
            object(json!({
                "name": text, "id": text, "station": text, "skill": text, "level": int,
                "recipe": { "type": ["object", "null"], "description": "Of one thing: station, skill, level, needs, tool, seconds and what can go wrong" },
                "used_for": list(text.clone()),
            })),
        ),
        shelf(
            "places",
            "The main places of the land: where one stands there, and what is there",
            true,
            object(json!({
                "name": text, "at": object(json!({ "x": { "type": "number" }, "y": { "type": "number" } })),
                "what": text,
            })),
        ),
        shelf(
            "race",
            "The teams of the race to the top level, if there is one: points, and the best level in each skill",
            true,
            object(json!({
                "name": text, "members": list(text.clone()), "points": int, "top": int, "place": int,
                "best": { "type": "object", "additionalProperties": object(json!({ "level": int, "by": or_null(text.clone()) })) },
                "won_at": or_null(int.clone()),
            })),
        ),
        shelf(
            "people",
            "Everybody this character has met: when last, and whether they are its friend or in its party",
            false,
            object(json!({
                "name": text, "friend": yes, "party": yes,
                "first_met": int, "last_met": int, "seconds_ago": int,
                "fights": int, "texts_heard": int,
            })),
        ),
    ]
}
/// The JSON Schema of `Ask::Look`.
pub fn look() -> Value {
    let (text, int) = (json!({ "type": "string" }), json!({ "type": "integer" }));
    let (num, yes) = (json!({ "type": "number" }), json!({ "type": "boolean" }));
    let place = object(json!({ "x": num, "y": num }));
    let weapons = object(json!({ "main": or_null(text.clone()), "off": or_null(text.clone()) }));
    let names = |about| json!({ "type": "array", "items": text, "description": about });
    let ghost = json!({
        "type": ["string", "null"],
        "description": "bound: dead, anybody can revive it. free: it walks back to its grave",
    });
    let doing = or_null(object(
        json!({ "action": text, "since": num, "gathered": num, "power": int }),
    ));
    let teleporting = json!({
        "type": "object",
        "properties": { "to": text, "party": yes, "mounts": yes, "share": num },
        "description": "Only during a teleport: to which circle, whether with the party, and how much of the cast is done, from 0 to 1",
    });
    let mut me = object(json!({
        "id": int, "name": text,
        "at": place, "speed": place, "facing": place,
        "height": { "type": "number", "description": "Metres of the feet above the ground outdoors. An upper floor is about 3 higher than the one below" },
        "indoors": { "type": "string", "description": "Whether you are in a house or outside, and who sees whom" },
        "health": num, "most_health": num, "stamina": num,
        "enduring": { "type": "number", "description": "Seconds left of an Endurance potion, 0 without one" },
        "poisoned": { "type": "number", "description": "Seconds of poison left, 0 when well" },
        "wasteland": { "type": "integer", "description": "Ring of the wasteland from 1 at its edge to 5 at the crater. 0 elsewhere" },
        "stakes": names("Ids of the things you drop for anyone to take if you die here, one per stack or piece"),
        "runes": { "type": "object", "additionalProperties": int },
        "costs": { "type": "array", "items": int, "description": "Runes that a cast with runes = 1, 2 and 3 takes" },
        "most_runes": { "type": "object", "additionalProperties": int, "description": "The highest runes = that your practice allows, by element" },
        "skills": {
            "type": "object",
            "additionalProperties": object(json!({ "level": int, "share": num })),
            "description": "Skills you have practised, with the way to the next level from 0 to 1. The others are at level 1",
        },
        "belt": { "type": "object", "additionalProperties": text, "description": "Tools at the belt, by kind of tool" },
        "worn": { "type": "array", "items": text, "description": "Ids of what is on the body" },
        "working": yes, "meal": int, "fortified": num,
        "making": or_null(object(json!({ "item": text, "count": int, "made": int, "lost": int, "share": num }))),
        "teleporting": teleporting,
        "circles": names("The teleport circles you have stood in. Their tablets work for you"),
        "talking": { "type": "string", "description": "Who talks with you near by. Your body stays for it" },
        "counts": { "type": "object", "additionalProperties": int, "description": "Pieces in the pack, by item id" },
        "pages": list(object(json!({ "spell": text, "uses": int }))),
        "doing": doing, "weapons": weapons, "pack": list(text.clone()),
        "can_roll": yes, "own_rest": num, "broken": yes, "rolling": yes,
        "wet": yes, "helpless": yes, "sliding": num,
        "ghost": ghost, "body": or_null(place.clone()),
    }));
    me["properties"]["trade"] = json!({"type":"object","description":"Private pack, chest, at_chest, revision, note and current deal. Use trade in a script."});
    me["properties"]["reputation"] = json!({"type":"integer","minimum":-3,"maximum":3});
    me["properties"]["to_learn"] = json!({"type":"array","items":{"type":"string"},"description":"What you still have to do on the island in the sky before you can ring its bell. Missing once you have rung it"});
    for (name, field) in [
        ("saddle", &int),
        ("rope", &int),
        ("mount_reply", &int),
        ("mount_error", &text),
    ] {
        me["properties"][name] = field.clone();
    }
    object(json!({
        "name": text,
        "time": num,
        "lag": { "type": "number", "description": "Everything but me is seen this many seconds late" },
        "me": me,
        "others": list(object(json!({
            "id": int, "life": int, "reputation": int, "pupil": yes, "to_learn": { "type": "array", "items": text, "description": "What a pupil still has to do" }, "name": text, "friend": yes, "party": yes,
            "at": place, "speed": place, "facing": place,
            "health": num, "down": yes, "doing": doing, "weapons": weapons,
            "rolling": yes, "chilled": yes, "frozen": yes, "ghost": ghost,
            "teleporting": teleporting,
        }))),
        "animals": {
            "type": "array",
            "items": object(json!({
                "id": int, "kind": text, "at": place, "speed": place, "facing": place,
                "distance": num,
                "wary": num,
                "mount": object(json!({
                    "mine": yes, "level": int, "metres": num, "capacity": int,
                    "stamina": num, "pack": list(text.clone()), "remaining": num,
                })),
                "health": { "type": "number", "description": "Share of its full health, 1 to 0" },
                "down": yes,
                "doing": { "type": "string", "description": "standing, eating, walking, watching, fleeing, fighting or down" },
            })),
            "description": "Animals in sight. They are no persons and never among the others",
        },
        "spells": list(object(json!({
            "what": text, "owner": int, "at": place, "speed": place,
            "size": num, "age": num, "meets": or_null(num.clone()),
        }))),
        "wards": list(object(json!({
            "spell": text, "owner": int, "at": place, "facing": place, "size": num,
        }))),
        "items": list(object(json!({ "id": text, "name": text, "at": place }))),
        "more_items": { "type": "integer", "description": "Things in sight that are farther than those in items" },
        "shoals": list(object(json!({"item": text,"at":place,"distance":num,"can":yes}))),
        "spots": {
            "type": "array",
            "items": object(json!({
                "kind": text, "at": place, "distance": num, "radius": num,
                "ripe": { "type": "boolean", "description": "false: empty, it only comes back while nobody is near it, not even you" },
                "skill": text, "level": int, "tool": or_null(text.clone()),
                "can": { "type": "boolean", "description": "You have the level and the tool" },
            })),
            "description": "Trees, rocks and plants to gather from, the nearest first and at most 3 of a kind",
        },
        "stations": {
            "type": "array",
            "items": object(json!({
                "kind": text, "at": place, "distance": num, "height": num,
                "heat": { "type": ["integer", "null"], "description": "Of a furnace in sight: pieces it is still hot for" },
            })),
            "description": "Where things are made, the nearest first, within 44 m. Topic crafting has all",
        },
        "more_spots": { "type": "integer", "description": "Spots in sight that are not in spots" },
        "same_place_for": { "type": "integer", "description": "Seconds that your body has kept within 10 m of one spot, pacing and circling included" },
        "land": object(json!({ "from": place, "to": place })),
        "places": {
            "type": "array",
            "items": object(json!({ "name": text, "at": place, "metres": int })),
            "description": "Named places within 44 m, the nearest first. bellward://places has all",
        },
        "race": {
            "type": "object",
            "properties": {
                "team": or_null(text.clone()), "points": or_null(int.clone()), "place": or_null(int.clone()), "top": int,
                "others": list(object(json!({ "team": text, "points": int }))),
                "won_by": or_null(text.clone()),
            },
            "description": "Your team in the race to the top level, if there is a race. bellward://race has more",
        },
        "solids": list(object(json!({ "at": place, "radius": num }))),
        "friends": names("Whom you call a friend. They are not told. The script does it with befriend and unfriend"),
        "party": names("The others in your party"),
        "duel": { "type": "object", "description": "The duel in the Oath Ring, if you are within 30 m of it: names, phase (called, begun, over), seconds, rules, stakes, winner" },
        "invited_by": names("Who has invited you into their party and waits for join. It lapses after 60 seconds"),
        "invited": names("Whom you have invited and who has not joined yet"),
        "script": object(json!({
            "version": { "type": "integer", "description": "0: there is no script yet" },
            "doing": { "type": "string", "enum": ["running", "guarding"] },
            "spent": {
                "type": "array",
                "items": object(json!({ "line": int, "seconds": int, "code": text })),
                "description": "Where this version waited longest in the last 10 minutes. `code` has the lines that ran just before, each with its number, and ends with the line that waited. A branch that is not here hardly ran",
            },
            "failures": list(object(json!({ "line": int, "message": text, "count": int }))),
            "printed": list(text.clone()),
        })),
    }))
}

pub fn handbook() -> Handbook {
    let about = |name: &str| match name {
        "basics" => {
            "How a script runs: the loop, wait, state, print, ask, handlers, errors and limits. Load it before you write your first script."
        }
        "senses" => {
            "What a script can see: me, persons, friends, party, animals, nearest, danger, places. Load it to look up a field or a helper."
        }
        "verbs" => {
            "Script verbs for movement, fights, gathering, cooking, fishing, mounts, travel, friends and parties. Look up a verb, its options or why it returned false."
        }
        "events" => {
            "Handlers with on, every and when, and the fields of each event. Load it to react to blows, spells or words."
        }
        "examples" => {
            "Whole scripts that work: look for people, go with a party, stand by a friend, defend yourself, choose whom you fight or help, dodge, raise the fallen, pick things up, gather with tools, make things."
        }
        "mistakes" => {
            "Common errors in scripts and what helps. Load it when a script failed or does not do what you want."
        }
        _ => "",
    };
    let topic = |&(name, text): &(&str, &str)| Topic {
        name: name.into(),
        about: about(name).into(),
        text: text.into(),
    };
    let mut all: Vec<_> = bellward_mind::TOPICS.iter().map(topic).collect();
    let n = Numbers::default();
    all.push(Topic {
        name: "gathering".into(),
        about: "Tools and metals, the level and the tool that every tree, rock and plant needs, what plants and animals give, and when all is back. Load it to plan what to gather.".into(),
        text: super::lore::gathering(&n),
    });
    all.push(Topic {
        name: "crafting".into(),
        about: "Making things at furnaces, anvils, workbenches, rune tables and cauldrons: which skill and tool, where they stand, what can go wrong, and what a beginner can make. Load it before you make something.".into(),
        text: recipes::crafting(&n),
    });
    all.extend(super::chapters::all(&n).map(|(name, about, text)| Topic {
        name: name.into(),
        about: about.into(),
        text,
    }));
    Handbook(all)
}

/// Numbers with two digits, because an author pays for every one.
pub fn tidy(v: Value) -> Value {
    match v {
        Value::Number(n) if n.is_f64() => {
            let n = (n.as_f64().unwrap_or(0.) * 100.).round() / 100.;
            json!(n)
        }
        Value::Array(all) => all.into_iter().map(tidy).collect(),
        Value::Object(all) => {
            let all: Map<_, _> = all.into_iter().map(|(k, v)| (k, tidy(v))).collect();
            Value::Object(all)
        }
        v => v,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn look_describes_the_reins_and_the_mount() {
        let schema = look();
        let me = &schema["properties"]["me"]["properties"];
        for name in ["saddle", "rope", "mount_reply"] {
            assert_eq!(me[name]["type"], "integer");
        }
        assert_eq!(me["teleporting"]["properties"]["mounts"]["type"], "boolean");
        let animal = &schema["properties"]["animals"]["items"]["properties"];
        assert_eq!(animal["wary"]["type"], "number");
        let mount = &animal["mount"]["properties"];
        for name in [
            "mine",
            "level",
            "metres",
            "capacity",
            "stamina",
            "pack",
            "remaining",
        ] {
            assert!(mount[name].is_object(), "{name}");
        }
        assert_eq!(mount["pack"]["items"]["type"], "string");
    }

    #[test]
    fn all_handbook_descriptions_fit_on_one_short_line() {
        for t in handbook().0 {
            assert!((1..=200).contains(&t.about.chars().count()), "{}", t.name);
            assert!(!t.about.chars().any(char::is_control), "{}", t.name);
        }
    }

    #[test]
    fn a_shelf_has_every_spell_and_item() {
        let (met, bonds) = (BTreeMap::new(), Bonds::default());
        let eyes = Eyes {
            met: &met,
            bonds: &bonds,
            me: "Ash",
            now: 0,
            race: None,
        };
        let all = |shelf| look_up(shelf, None, &eyes).unwrap();
        assert_eq!(all("spells").as_array().unwrap().len(), 22);
        let breath = look_up("spells", Some("breath"), &eyes).unwrap();
        assert_eq!(breath["element"], "fire");
        assert_eq!(breath["page"], crate::sim::items::BREATH_PAGE);
        let items = all("items");
        let rows = items.as_array().unwrap();
        assert_eq!(rows.len(), ITEMS.len());
        assert_eq!(rows.iter().filter(|v| v["ability"].is_string()).count(), 27);
        for (row, it) in rows.iter().zip(ITEMS) {
            assert_eq!(row["ability"].as_str(), it.ability());
            assert!(row.get("source").is_none() && row.get("chance").is_none());
        }
        let strike = look_up("spells", Some("strike"), &eyes).unwrap();
        assert_eq!(
            (&strike["element"], &strike["reach"]),
            (&json!("storm"), &json!(10.))
        );
        assert_eq!(strike["runes"], json!([1, 3, 7]));
        assert!(strike["page"].is_string());
        assert!(look_up("spells", Some("fireball"), &eyes).is_none());
    }
    #[test]
    fn scripts_know_the_reach_and_the_price_of_the_game() {
        let mut text = String::new();
        for s in spells() {
            let (name, metres) = (word(s), reach(s));
            text += &format!("assert(math.abs(reach(\"{name}\") - {metres}) < 0.06, \"{name}\")\n");
        }
        text += "print(\"fine\")\nwhile true do wait(1) end";
        let mut mind = bellward_mind::Mind::new(1);
        mind.change(bellward_mind::Draft::new(&text).unwrap(), "", 0.);
        let view = crate::bots::View::default();
        let thought = mind.think::<_, _, crate::bots::Change>(0.1, &view, &view.events);
        assert!(thought.failures.is_empty(), "{:?}", thought.failures);
        assert_eq!(mind.lines().next().unwrap().text, "fine");
    }
}
