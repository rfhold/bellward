//! What can be made, from what and where: the shelf, the book of the scripts and a part of the
//! handbook. All of it comes from the balance. Nothing here says how often something goes wrong.
use crate::sim::items::ItemIndex;
use crate::{
    bots::spots::word,
    build::TOWN,
    sim::{
        BENCHES, Balance, Mishap, Numbers, Recipe, Skill, Station,
        items::{BELT, ITEMS, element},
        stations::SKY,
    },
};
use serde_json::{Value, json};
use std::fmt::Write;

const ELEMENTS: [&str; 7] = ["arcane", "fire", "storm", "ward", "life", "wind", "ice"];

fn id(item: ItemIndex) -> &'static str {
    ITEMS[usize::from(item)].id
}
fn name(item: ItemIndex) -> &'static str {
    ITEMS[usize::from(item)].name
}
/// By id or name. Big letters do not matter, and a hyphen is as good as a space.
pub fn find(text: &str) -> Option<ItemIndex> {
    let plain = |s: &str| s.trim().to_lowercase().replace(['-', '_'], " ");
    let text = plain(text);
    let hit = ITEMS
        .iter()
        .position(|i| plain(i.id) == text || plain(i.name) == text);
    hit.map(|i| i as ItemIndex)
}
fn lose(kind: Mishap) -> &'static str {
    match kind {
        Mishap::Spills => "the metal can spill",
        Mishap::BoilsOver => "the brew can boil over",
        Mishap::Shatters => "the stone can shatter",
        Mishap::Burns => "the meal can burn",
        Mishap::Snaps => "the bow can snap",
    }
}
/// What can go wrong, in words.
fn risk(r: &Recipe) -> Option<String> {
    let (kind, all) = r.risk.as_ref()?;
    let all: Vec<_> = all.iter().map(|i| name(*i)).collect();
    Some(format!(
        "{}, and 1 {} is gone",
        lose(*kind),
        all.join(" or ")
    ))
}
fn recipe(r: &Recipe, n: &Balance) -> Value {
    let needs = r.needs.iter();
    let needs: Vec<_> = needs
        .map(|(item, count)| json!({ "item": id(*item), "name": name(*item), "count": count }))
        .collect();
    let mut all = json!({
        "item": id(r.item), "name": name(r.item), "count": r.count,
        "station": r.station.slug(), "skill": word(r.skill), "level": r.level, "needs": needs,
        "seconds": n.seconds(r),
    });
    if let Some(health) = n.meals.get(&r.item) {
        all["health"] = (*health).into();
    }
    if let Some(tool) = n.trade(r.station, r.skill).and_then(|t| t.tool) {
        all["tool"] = BELT[tool].0.into();
    }
    if let Some(risk) = risk(r) {
        all["risk"] = risk.into();
    }
    all
}
/// The whole shelf, a line for each thing that can be made.
pub fn all() -> Value {
    let n = Numbers::default();
    let line = |r: &Recipe| {
        json!({ "name": name(r.item), "station": r.station.slug(), "skill": word(r.skill),
            "level": r.level })
    };
    n.recipes.iter().map(line).collect()
}
/// One thing: how it is made, and what is made from it.
pub fn tell(text: &str) -> Option<Value> {
    let (item, n) = (find(text)?, Numbers::default());
    let uses = |r: &&Recipe| r.needs.iter().any(|(i, _)| *i == item);
    let uses: Vec<_> = (n.recipes.iter().filter(uses))
        .map(|r| name(r.item))
        .collect();
    let made = n.recipe(item).map_or(Value::Null, |r| recipe(r, &n));
    Some(json!({ "id": id(item), "name": name(item), "recipe": made, "used_for": uses }))
}
/// What scripts look up: `recipe`, `count` and `make`.
pub fn book(text: &str) -> Option<Value> {
    let (item, n) = (find(text)?, Numbers::default());
    let mut all = json!({ "id": id(item), "name": name(item) });
    if let Some(r) = n.recipe(item) {
        all["recipe"] = recipe(r, &n);
    }
    if let Some(e) = element(item) {
        all["element"] = ELEMENTS[e].into();
    }
    Some(all)
}

/// Where a kind of station stands.
fn houses(station: Station) -> String {
    let all = BENCHES
        .iter()
        .filter(|b| b.station == station && b.house != SKY);
    let all: Vec<_> = all
        .map(|b| {
            let label = &TOWN[b.house].label;
            match b.level {
                0 => label.to_string(),
                up => format!("{label}, floor +{up}"),
            }
        })
        .collect();
    all.join("; ")
}
pub fn crafting(n: &Balance) -> String {
    let mut o = String::from(
        "# Crafting\n\nWhat you gather becomes tools, weapons, armor, clothes, runes, potions and meals at stations. `make(\"Iron bar\", 5)` in verbs walks to the nearest right one and works there. `view.stations` in senses shows where they are.\n\n## Stations\n| `kind` | Skill | Tool | Where |\n|---|---|---|---|\n",
    );
    for t in &n.trades {
        let tool = t.tool.map_or("none", |t| BELT[t].0);
        let (kind, skill) = (t.station.slug(), word(t.skill));
        let _ = writeln!(
            o,
            "| `{kind}` | `{skill}` | {tool} | {} |",
            houses(t.station)
        );
    }
    let _ = write!(
        o,
        "\nA tool works from your hand or from your belt, not from the pack: `hang(id)`. Better metal works faster. A furnace needs fire: 1 Log from your pack heats it for {} pieces, and a Fire spell cast into it does the same. The heat stays until it is used, whoever lit it. Several people can work at one station.\n\n\
         ## How it goes\n\
         - Material comes from your pack, and is taken only when a piece is done. A blow, a step or a spell of yours stops the work and nothing is lost.\n\
         - What you make goes into your pack, or on the ground beside you if there is no room.\n\
         - Every piece teaches its skill, harder and longer work teaches more. What goes wrong teaches nothing.\n\n\
         ## What can go wrong\n",
        n.fuel
    );
    if !n.meals.is_empty() {
        let _ = writeln!(
            o,
            "- At a stove fewer meals burn. A `log-fire` ({}) takes the same dishes and one Log per attempt. Use `make(\"Bread\", {{ fire = true }})` there.",
            houses(Station::LogFire)
        );
    }
    for kind in Mishap::ALL {
        let of = |r: &&Recipe| r.risk.as_ref().is_some_and(|r| r.0 == kind);
        let all: Vec<_> = (n.recipes.iter().filter(of))
            .map(|r| name(r.item))
            .collect();
        if !all.is_empty() {
            let what = lose(kind);
            let what = what[..1].to_uppercase() + &what[1..];
            let _ = writeln!(o, "- {what}: {}.", all.join(", "));
        }
    }
    o += "\nA burnt dish leaves a Burnt meal. Other failures make nothing. One piece of the named material is gone. Luck decides, and practice helps. With more practice than a thing needs it goes well more and more, in the end always. Everything else never fails.\n\n## First steps\n| Skill | What a beginner can make |\n|---|---|\n";
    for skill in Skill::ALL {
        let of = |r: &&Recipe| r.skill == skill && r.level <= 3;
        let all: Vec<_> = (n.recipes.iter().filter(of))
            .map(|r| {
                let needs = r.needs.iter();
                let needs: Vec<_> = needs.map(|(i, k)| format!("{k} {}", name(*i))).collect();
                format!(
                    "{} ({}, from {})",
                    name(r.item),
                    r.station.slug(),
                    needs.join(" + ")
                )
            })
            .collect();
        if !all.is_empty() {
            let _ = writeln!(o, "| `{}` | {} |", word(skill), all.join("; "));
        }
    }
    o += "\n`bellward://recipes` lists everything that can be made. `bellward://recipes/Iron bar` tells how one thing is made and what is made from it, and a material works there too. In a script `recipe(\"Iron bar\")` gives the same.\n";
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::items::RUNES;

    #[test]
    fn elements_are_named_like_their_runes() {
        for (word, rune) in ELEMENTS.iter().zip(RUNES) {
            let item = find(rune).unwrap();
            assert_eq!(name(item).to_lowercase(), format!("{word} rune"));
        }
    }
    #[test]
    fn a_recipe_is_found_by_thing_and_by_material() {
        let n = Numbers::default();
        for (text, item) in [("Iron bar", "V04"), ("iron-bar", "V04"), ("v04", "V04")] {
            assert_eq!(tell(text).unwrap()["id"], item);
        }
        assert!(tell("Iron beer").is_none());
        for r in &n.recipes {
            let made = tell(name(r.item)).unwrap();
            assert_eq!(made["recipe"]["level"], r.level);
            for (need, _) in &r.needs {
                let uses = tell(id(*need)).unwrap()["used_for"].to_string();
                assert!(uses.contains(name(r.item)), "{}", name(r.item));
            }
        }
    }
    #[test]
    fn nobody_reads_how_often_things_go_wrong() {
        let n = Numbers::default();
        let shelf: Vec<_> = n.recipes.iter().map(|r| tell(name(r.item))).collect();
        let all = crafting(&n) + &format!("{shelf:?}{:?}", book("Ruby"));
        for word in ["%", "percent", "chance", "probab", "one in "] {
            assert!(!all.to_lowercase().contains(word), "{word}");
        }
        for t in &n.trades {
            assert!(all.contains(&format!("| `{}` | `{}` |", t.station.slug(), word(t.skill))));
        }
        assert!(all.contains("can spill, and 1 "));
    }
}
