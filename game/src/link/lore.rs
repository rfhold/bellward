//! The chapter on gathering. It is made from the balance, so it never
//! says another number than the game.
use crate::sim::items::ItemIndex;
use crate::{
    bots::spots::word,
    sim::{
        Balance, Beast, Sort,
        items::{BELT, ITEMS},
        spots::FAR,
    },
};
use std::fmt::Write;

pub(super) fn item(i: ItemIndex) -> String {
    let it = &ITEMS[usize::from(i)];
    format!("{} `{}`", it.name, it.id)
}

pub fn gathering(n: &Balance) -> String {
    let mut o = format!(
        "# Gathering\n\nEvery piece teaches its skill, and harder things teach more: see `bellward:levels`. Where each kind stands: `bellward:world`.\n\n\
         **An empty spot only comes back while nobody is within {FAR} m of it**, neither you nor a ghost. Who waits beside it waits for ever: go to another one and come back later.\n\n\
         ## Tools\n\
         A tool works from your hand or from your belt, not from the pack: `hang(id)`. Better metal works faster.\n\n\
         | Metal | {tools} | Speed |\n|---|{lines}---|\n",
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
    o += "\n## Rocks\nA rock breaks into pieces. **Nobody has written down what the kinds hold.** Break them, look at what you get, keep it in your notes, and ask others. Luck decides what is in each piece, and practice helps: some finds need more practice than the rock itself. A piece can also be empty. You learn from every piece.\n\n| `kind` | Needs | Tool | Pieces | Back after |\n|---|---|---|---|---|\n";
    for sort in Sort::ALL.into_iter().filter(|s| s.rock()) {
        let (w, start, back) = row(sort);
        let _ = writeln!(o, "{start} {} | {back} min |", w.pieces);
    }
    o += "\n## Animals and monsters\nLook on the ground after a fight. No tool is needed.\n";
    let mut kinds = Beast::ALL.to_vec();
    kinds.sort_by_key(|k| k.name());
    let mut section = "";
    for kind in kinds {
        let heading = if kind.name() < "m" {
            "A to L"
        } else if kind.name() < "s" {
            "M to R"
        } else {
            "S to Z"
        };
        if heading != section {
            section = heading;
            let _ = writeln!(
                o,
                "\n### {section}\n\n| `kind` | Health | May leave | Another one after |\n|---|---|---|---|"
            );
        }
        let a = n.animal(kind);
        let leaves: Vec<_> = a
            .drops
            .iter()
            .filter(|d| !ITEMS[usize::from(d.item)].rare())
            .map(|d| format!("{} {}", d.pieces, item(d.item)))
            .collect();
        let (name, back) = (kind.name(), a.back / 60);
        let leaves = leaves.join("; ");
        let _ = writeln!(o, "| `{name}` | {} | {leaves} | {back} min |", a.health);
    }
    o += "\nA spell can fell a tree or break a boulder, but it teaches no gathering and brings less. `gather()` in `bellward:verbs` does the work, Spots in `bellward:senses` shows what is around you.\n";
    o
}
/// Places on the belt of the tools that gather.
const GATHER_WITH: [usize; 3] = [0, 1, 2];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_names_every_spot_but_no_luck() {
        let n = Balance::read(include_str!("../../assets/balance.txt")).unwrap();
        let text = gathering(&n);
        for sort in Sort::ALL {
            assert!(text.contains(&format!("| `{}` |", sort.slug())), "{sort:?}");
        }
        for &kind in Beast::ALL {
            assert!(text.contains(&format!("| `{}` |", kind.name())));
            for d in &n.animal(kind).drops {
                assert_eq!(
                    text.contains(&item(d.item)),
                    !ITEMS[usize::from(d.item)].rare()
                );
            }
        }
        let rocks = text.split("## Rocks").nth(1).unwrap();
        for word in ["%", "percent", "chance"] {
            assert!(!rocks.contains(word), "{word}");
        }
        assert!(!text.contains("| - |"), "{text}");
        assert!(text.contains("nobody is within 15 m of it"));
    }
    /// No paragraph and no table of any text names a rock and something that rocks hold.
    #[test]
    fn no_text_tells_what_a_rock_holds() {
        let n = Balance::read(include_str!("../../assets/balance.txt")).unwrap();
        let rocks = || Sort::ALL.into_iter().filter(|s| s.rock());
        let small = |s: &str| s.to_lowercase();
        let mut finds: Vec<_> = rocks()
            .flat_map(|s| n.work(s).finds())
            .map(|f| ITEMS[usize::from(f.item)].name)
            .map(|name| small(name.trim_start_matches("Rough ").trim_end_matches(" ore")))
            .collect();
        finds.sort_unstable();
        finds.dedup();
        assert!(finds.len() > 9, "{finds:?}");
        let mut texts = vec![("gathering", gathering(&n))];
        texts.push(("crafting", crate::link::recipes::crafting(&n)));
        texts.extend(crate::link::chapters::all(&n).map(|c| (c.0, c.2)));
        texts.extend(bellward_mind::TOPICS.map(|(name, text)| (name, text.into())));
        for (name, text) in texts {
            for part in small(&text).split("\n\n") {
                let words: Vec<_> = part.split(|c: char| !c.is_alphabetic()).collect();
                let has = |what: &str| words.iter().any(|w| w.trim_end_matches('s') == what);
                for rock in rocks().map(|s| small(s.name())).filter(|r| has(r)) {
                    let told = finds.iter().find(|f| has(f));
                    assert!(told.is_none(), "{name}: {rock}, {told:?} in\n{part}");
                }
            }
        }
    }
}
