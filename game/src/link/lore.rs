//! The part of the handbook on skills and gathering. It is made from the balance, so it never
//! says another number than the game.
use crate::{
    bots::spots::word,
    sim::{
        Balance, Beast, Skill, Sort,
        items::{BELT, ITEMS},
    },
};
use std::fmt::Write;

fn teaches(skill: Skill) -> &'static str {
    match skill {
        Skill::Health => "all fighting, a part of what the others learn",
        Skill::Strength => "damage with weapons in the hand",
        Skill::Defense => "damage that your shield and your armor stop",
        Skill::Archery => "damage with arrows",
        Skill::Arcana => "damage with arcane, fire, ice, storm and wind",
        Skill::Devotion => "healing others, and what your wards stop",
        Skill::Mining => "breaking rocks with a pickaxe",
        Skill::Forestry => "felling trees with an axe",
        Skill::Foraging => "picking plants, with a sickle or bare hands",
        Skill::Smithing => "making bars, tools, weapons and armor, see topic crafting",
        Skill::Fletching => "making bows, arrows, staffs and wands",
        Skill::Tailoring => "making leather, cloth, clothes and books",
        Skill::Goldsmithing => "cutting stones and making jewelry",
        Skill::Enchanting => "carving runes, tablets and pages",
        Skill::Alchemy => "brewing potions",
    }
}
fn item(i: u8) -> String {
    let it = &ITEMS[usize::from(i)];
    format!("{} `{}`", it.name, it.id)
}

pub fn gathering(n: &Balance) -> String {
    let mut o = String::from(
        "# Skills and gathering\n\nYou get better at what you do. `me.skills` has your levels, the event `level` tells a new one, and your diary keeps it.\n\n## Skills\n| Skill | What teaches it |\n|---|---|\n",
    );
    for skill in Skill::ALL {
        let _ = writeln!(o, "| `{}` | {} |", word(skill), teaches(skill));
    }
    let [_, two, three] = n.fighting.runes;
    let _ = write!(
        o,
        "\nAll begin at level 1, and {top} is the highest. A blow teaches by its damage, work by its time, and harder work teaches more. Bare fists and practice fights teach nothing. In a practice fight both sides have your levels.\n\n\
         ## What a level brings\n\
         - `arcana` and `devotion`: casts with `runes = 2` from level {two} and with `runes = 3` from level {three}. Below that they go out with fewer. See `me.most_runes`.\n\
         - `strength`, `archery`, `arcana`: more damage, up to {damage} percent at level {top}.\n\
         - `health`: more health, up to {health} percent. `defense`: less damage suffered, up to {defense} percent.\n\
         - `mining`, `forestry`, `foraging`: more kinds of rocks, trees and plants, and better finds in rocks.\n\n\
         ## Tools\n\
         A tool works from your hand or from your belt, not from the pack: `hang(id)`. Better metal works faster.\n\n\
         | Metal | {tools} | Speed |\n|---|{lines}---|\n",
        top = n.levels.top,
        damage = n.fighting.damage,
        health = n.fighting.health,
        defense = n.fighting.defense,
        tools = GATHER_WITH.map(|t| BELT[t].0).join(" | "),
        lines = "---|".repeat(GATHER_WITH.len()),
    );
    for (tier, metal) in (1..).zip(&n.metals) {
        let ids = GATHER_WITH.map(|t| {
            let it = ITEMS.iter().find(|i| i.kind == BELT[t].1 && i.tier == tier);
            it.map_or("-".into(), |i| format!("`{}`", i.id))
        });
        let name = ITEMS
            .iter()
            .find(|i| i.kind == BELT[GATHER_WITH[0]].1 && i.tier == tier);
        let name = name.and_then(|i| i.name.split(' ').next()).unwrap_or("-");
        let _ = writeln!(o, "| {name} | {} | {} |", ids.join(" | "), metal.speed);
    }
    o += "\n## Trees and plants\n| `kind` | Needs | Tool | Gives | Back after |\n|---|---|---|---|---|\n";
    let row = |sort: Sort| {
        let w = n.work(sort);
        let tool = w.tool.map_or("bare hands", |t| BELT[t].0);
        let back = w.back / 60;
        (
            w,
            format!(
                "| `{}` | {} {} | {tool} |",
                sort.slug(),
                word(w.skill),
                w.level
            ),
            back,
        )
    };
    for sort in Sort::ALL.into_iter().filter(|s| !s.rock()) {
        let (w, start, back) = row(sort);
        let gives = sort
            .gives()
            .and_then(crate::sim::items::index)
            .map_or(String::new(), item);
        let _ = writeln!(o, "{start} {} {gives} | {back} min |", w.pieces);
    }
    o += "\n## Rocks\nA rock breaks into pieces. Luck decides what is in each of them, and practice helps: a find needs the level behind it, and comes more often the further you are above it. A piece can also be empty. You learn from every piece.\n\n| `kind` | Needs | Tool | Pieces | Can hold, from which mining level | Else | Back after |\n|---|---|---|---|---|---|---|\n";
    for sort in Sort::ALL.into_iter().filter(|s| s.rock()) {
        let (w, start, back) = row(sort);
        let finds: Vec<_> = (w.finds().iter())
            .map(|f| format!("{} {}", item(f.item), f.level.max(w.level)))
            .collect();
        let miss = w.miss().map_or("nothing".into(), item);
        let _ = writeln!(
            o,
            "{start} {} | {} | {miss} | {back} min |",
            w.pieces,
            finds.join(", ")
        );
    }
    o += "\n## Animals\nA dead animal leaves this on the ground. No tool is needed.\n\n| `kind` | Health | Leaves | Another one after |\n|---|---|---|---|\n";
    for &kind in Beast::ALL {
        let a = n.animal(kind);
        let leaves: Vec<_> = (a.drops.iter())
            .map(|d| {
                let seldom = if d.percent < 100. { ", at times" } else { "" };
                format!("{} {}{seldom}", d.pieces, item(d.item))
            })
            .collect();
        let (name, back) = (kind.name(), a.back / 60);
        let leaves = leaves.join("; ");
        let _ = writeln!(o, "| `{name}` | {} | {leaves} | {back} min |", a.health);
    }
    o += "\nA spell can fell a tree or break a boulder, but it teaches no gathering and brings less. `gather()` in verbs does the work, Spots in senses shows what is around you.\n";
    o
}
/// Places on the belt of the tools that gather.
const GATHER_WITH: [usize; 3] = [0, 1, 2];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Numbers;

    #[test]
    fn it_names_every_spot_and_skill_but_no_luck() {
        let n = Numbers::default();
        let text = gathering(&n);
        for sort in Sort::ALL {
            assert!(text.contains(&format!("| `{}` |", sort.slug())), "{sort:?}");
            for f in n.work(sort).finds() {
                assert!(text.contains(ITEMS[usize::from(f.item)].name));
            }
        }
        for skill in Skill::ALL {
            assert!(text.contains(&format!("| `{}` |", word(skill))));
        }
        for &kind in Beast::ALL {
            assert!(text.contains(&format!("| `{}` |", kind.name())));
            for d in &n.animal(kind).drops {
                assert!(text.contains(&item(d.item)));
            }
        }
        let rocks = text.split("## Rocks").nth(1).unwrap();
        for word in ["%", "percent", "chance"] {
            assert!(!rocks.contains(word), "{word}");
        }
        assert!(!text.contains("| - |"), "{text}");
    }
}
