//! The Skills tab: levels, the way to the next one, and what they open.
use super::{
    atlas::Icon,
    layout::{Spot, TEAM, TEAMS, TITLE, race, skills},
    page::*,
    panel::Note,
};
use crate::grounds::Session;
use bellward_effects::{
    Range,
    sim::{Balance, Fighter, Skill, Sort, items::ITEMS},
};
use bevy::math::Vec2;
use std::collections::BTreeMap;

/// The longest name has to fit beside its level.
const LINE: Type = Type(12., false);

fn picture(skill: Skill) -> &'static str {
    match skill {
        Skill::Health => "T01",
        Skill::Strength => "A03",
        Skill::Defense => "H03",
        Skill::Archery => "C01",
        Skill::Arcana => "R01",
        Skill::Devotion => "R04",
        Skill::Mining => "I02",
        Skill::Forestry => "I01",
        Skill::Foraging => "I11",
        Skill::Smithing => "I16",
        Skill::Fletching => "D02",
        Skill::Tailoring => "I21",
        Skill::Goldsmithing => "P08",
        Skill::Enchanting => "X01",
        Skill::Alchemy => "T02",
        Skill::Taming => "I32",
        Skill::Cooking => "T30",
        Skill::Fishing => "I31",
    }
}

/// The sign of the tab: three rising bars.
pub fn bars(o: &mut Page, at: Vec2, a: f32) {
    for i in 0..3 {
        let h = 5. + 4.5 * i as f32;
        let bar = Rect::new(at.x - 8. + 6. * i as f32, at.y + 7. - h, 4.5, h);
        o.fill(bar, 0., BRASS, a);
    }
}
pub fn paint(o: &mut Page, p: &Session, g: &Range, b: Rect) {
    let s = super::state(g);
    let (n, f) = (s.balance(), &s.controlled());
    let total = format!("Total {}", f.skills.total(&n));
    o.right(b.x + b.w - 7., b.y + 15.5, &total, SMALL, MUTED);
    let (heads, all) = skills(b);
    debug_assert_eq!(b.y + TITLE + 14., heads[0].1);
    for (name, y) in heads {
        o.text(b.x + 7., y, name, TINY, MUTED);
    }
    for (skill, r) in all {
        let over = p.hover == Some(Spot::Skill(skill));
        o.fill(r, 0., if over { LIFT } else { CELL_TONE }, 1.);
        let at = Vec2::new(r.x + 13., r.y + 11.);
        o.icon(Icon::named(picture(skill)), at, 20., 1.);
        o.text(r.x + 25., r.y + 15.5, skill.name(), LINE, CREAM);
        let level = f.level(skill, &n).to_string();
        o.right(r.x + r.w - 4., r.y + 15.5, &level, LINE, CREAM);
        let line = Rect::new(r.x, r.y + r.h - 2., r.w, 2.);
        o.fill(line, 0., INK, 1.);
        let way = n.levels.share(f.skills.experience(skill));
        o.fill(
            Rect {
                w: r.w * way,
                ..line
            },
            0.,
            BRASS,
            1.,
        );
    }
}
/// One slim line for each team, with the way to all points under it.
pub fn teams(o: &mut Page, p: &Session, g: &Range) {
    let Some(standing) = p.standing().filter(|s| !s.teams.is_empty()) else {
        return;
    };
    let b = race(Vec2::new(o.w, o.h), standing.teams.len());
    o.panel(b);
    o.title(b, "Race");
    let end = match &standing.won {
        Some(won) => format!("Won by {}", won.team),
        None => format!("To {} points", standing.top),
    };
    o.right(b.x + b.w - 7., b.y + 15.5, &end, SMALL, MUTED);
    let me = &super::state(g).controlled().name;
    for (i, t) in standing.teams.iter().take(TEAMS).enumerate() {
        let r = Rect::new(
            b.x + 4.,
            b.y + TITLE + 1. + i as f32 * TEAM,
            b.w - 8.,
            TEAM - 1.,
        );
        o.fill(r, 0., CELL_TONE, 1.);
        let mine = t.team.members.contains(me);
        if mine {
            o.fill(Rect { w: 2., ..r }, 0., BRASS, 1.);
        }
        let tone = if mine { CREAM } else { MUTED };
        o.text(r.x + 8., r.y + 13., &t.place.to_string(), LINE, MUTED);
        o.text(r.x + 24., r.y + 13., &t.team.name, LINE, tone);
        o.right(r.x + r.w - 4., r.y + 13., &t.points.to_string(), LINE, tone);
        let line = Rect::new(r.x, r.y + r.h - 2., r.w, 2.);
        o.meter(line, t.points as f32 / standing.top as f32, BRASS);
    }
}

/// What the levels of a skill open, by level.
fn opens(skill: Skill, n: &Balance) -> BTreeMap<u8, Vec<&'static str>> {
    let mut all = BTreeMap::<u8, Vec<_>>::new();
    if matches!(skill, Skill::Arcana | Skill::Devotion) {
        all.entry(n.fighting.runes[1])
            .or_default()
            .push("Two runes");
        all.entry(n.fighting.runes[2])
            .or_default()
            .push("Three runes");
    }
    // What a rock holds stays a mystery.
    for sort in Sort::ALL {
        let work = n.work(sort);
        if work.skill == skill {
            all.entry(work.level).or_default().push(sort.name());
        }
    }
    for r in n.recipes.iter().filter(|r| r.skill == skill) {
        let name = ITEMS[usize::from(r.item)].name;
        all.entry(r.level).or_default().push(name);
    }
    all
}
/// What practice has brought so far.
fn gain(f: &Fighter, skill: Skill, n: &Balance) -> Option<String> {
    let level = f.level(skill, n);
    let more = (n.sharper(level) - 1.) * 100.;
    Some(match skill {
        Skill::Health => format!("You have up to {:.0} health", f.most_health(n)),
        Skill::Strength => format!("Weapons do {more:.0}% more damage"),
        Skill::Archery => format!("Arrows do {more:.0}% more damage"),
        Skill::Arcana => format!("Spells do {more:.0}% more damage"),
        Skill::Devotion => format!("Wards and healing do {more:.0}% more"),
        Skill::Defense => {
            let less = (1. - n.suffered(level)) * 100.;
            format!("You suffer {less:.0}% less damage")
        }
        _ => return None,
    })
}
pub fn note(f: &Fighter, skill: Skill, n: &Balance) -> Note {
    let level = f.level(skill, n);
    let mut note = Note::new(format!("{} {level}", skill.name()));
    if let Some(line) = gain(f, skill, n) {
        note = note.say(line);
    }
    let opens = opens(skill, n);
    let line = |(at, what): (&u8, &Vec<&str>)| format!("{}: level {at}", what.join(", "));
    if let Some(had) = opens.range(..=level).next_back() {
        note = note.say(line(had));
    }
    if let Some(next) = opens.range(level + 1..).next() {
        let left = next.0 - level;
        let s = if left == 1 { "" } else { "s" };
        note = note.act(line(next)).say(format!("{left} level{s} to go"));
    }
    if level < n.levels.top {
        let left = n.levels.start(level + 1) - f.skills.experience(skill);
        note = note.say(format!(
            "{:.0} experience to level {}",
            left.max(1.).ceil(),
            level + 1
        ));
    }
    note
}

#[test]
fn the_tab_shows_every_skill_and_every_line_fits() {
    use super::layout::{GROUPS, Screen, panel};
    let count: usize = GROUPS.iter().map(|g| g.1).sum();
    assert_eq!(count, Skill::ALL.len());
    let b = panel(Page::size(16. / 9.), Screen::Skills);
    for (skill, r) in skills(b).1 {
        assert!(r.y + r.h <= b.y + b.h, "{skill:?}");
        let free = r.w - 25. - 4. - Page::width("50", LINE) - 6.;
        assert!(Page::width(skill.name(), LINE) < free, "{skill:?}");
        Icon::named(picture(skill));
    }
}
#[test]
fn a_tooltip_names_what_the_next_level_opens() {
    let file = include_str!("../../../tests/data/balance.txt")
        .replacen("runes                  | 1", "runes | 10", 1)
        .replacen("runes                | 1", "runes | 30", 1);
    let n = Balance::read(&file).unwrap();
    let mut f = Fighter::default();
    f.skills.set(Skill::Arcana, n.levels.start(27));
    let note = note(&f, Skill::Arcana, &n);
    let lines: Vec<_> = note.lines.iter().map(|l| l.0.as_str()).collect();
    assert_eq!(note.title, "Arcana 27");
    let [two, three] = [n.fighting.runes[1], n.fighting.runes[2]];
    let all = [
        format!("Two runes: level {two}"),
        format!("Three runes: level {three}"),
        format!("{} levels to go", three - 27),
    ];
    assert_eq!(lines[1..4], all);
}
#[test]
fn no_tooltip_tells_what_a_rock_holds() {
    let n = Balance::read(include_str!("../../../assets/balance.txt")).unwrap();
    let rocks = || Sort::ALL.into_iter().filter(|s| s.rock());
    let mut f = Fighter::default();
    let mut all = String::new();
    for level in 1..=n.levels.top {
        f.skills.set(Skill::Mining, n.levels.start(level));
        for (line, ..) in note(&f, Skill::Mining, &n).lines {
            all += &(line + "\n");
        }
    }
    for sort in rocks() {
        assert!(all.contains(sort.name()), "{sort:?}");
        for find in n.work(sort).finds() {
            let name = ITEMS[usize::from(find.item)].name;
            assert!(!all.contains(name), "{name}");
        }
    }
}
