use super::*;
use crate::{bots::arena::Score, sim::Pad};

/// Everything that changes who stands where: kinds, creatures, numbers and places.
fn offers() -> Vec<Setup> {
    let mut all: Vec<Setup> = Kind::ALL.map(Setup::usual).into();
    for ask in [Ask::Foe, Ask::Count, Ask::Mine, Ask::Theirs, Ask::Place] {
        all = all
            .into_iter()
            .flat_map(|s| {
                let rows = s.rows();
                let Some(row) = rows.iter().find(|r| r.ask == ask) else {
                    return vec![s];
                };
                (0..row.cells.len())
                    .map(|cell| {
                        let mut s = s.clone();
                        s.choose(ask, cell);
                        s
                    })
                    .collect()
            })
            .collect();
    }
    all
}
fn told(s: &Setup) -> String {
    format!("{}: {} at {}", s.kind.name(), s.title(), s.place())
}
/// What is wrong with the places of a fight that has just begun.
fn faults(setup: &Setup, f: &Fight) -> Vec<String> {
    let s = f.server.snapshot();
    let play = s.play.as_ref().unwrap();
    let mut all = vec![];
    // Trees and rocks follow the characters.
    let count = play.fighters.len();
    if f.sides.len() != count {
        all.push(format!("{} sides for {count}", f.sides.len()));
    }
    for (i, a) in s.actors[..count].iter().enumerate() {
        let name = &play.fighters[i].name;
        // A boss stands where the world has it.
        let home = play.fighters[i].beast.is_some() && setup.kind == Kind::Bosses;
        let others: Vec<_> = (s.actors.iter().enumerate())
            .filter(|(j, _)| *j != i)
            .map(|(_, a)| *a)
            .collect();
        if !home && !stay::clear_at(a.at, a.lift, &play.land, &others) {
            all.push(format!("{name} has no free ground at {}", a.at));
        }
        if play.fighters[i].depth > 0. {
            all.push(format!("{name} swims"));
        }
        if a.hp <= 0. {
            all.push(format!("{name} is dead"));
        }
    }
    let solid = play.land.solid.as_deref();
    let me = s.actors[0];
    let mut hidden = vec![];
    for side in 1..=8 {
        let Some(j) = f
            .sides
            .iter()
            .position(|x| *x == side && side != f.sides[0])
        else {
            continue;
        };
        let a = s.actors[j];
        let eyes = Eyes::new(solid.is_some(), me.at, me.lift);
        if !solid::reaches(solid, me.at, me.lift, a.at, a.lift) || !eyes.uncovered(a.at, a.lift) {
            hidden.push(format!("{} is out of sight", play.fighters[j].name));
        }
        let far = me.at.distance(a.at);
        if !(2.5..19.).contains(&far) {
            all.push(format!("{} is {far:.1} m away", play.fighters[j].name));
        }
    }
    // In a circle of many a corner may hide one or two, and the next ones are in sight.
    let many = f.sides.iter().max().map_or(0, |n| usize::from(*n));
    if hidden.len() > if many > 4 { many / 3 } else { 0 } {
        all.extend(hidden);
    }
    all
}
fn seconds(setup: &Setup, seed: u32, most: f32) -> (Fight, Score, f32) {
    let mut f = stage(setup, seed, false);
    let mut score = Score::new(&f.sides);
    let start = f.server.snapshot().tick;
    let mut ticks = 0;
    while (ticks as f32) < most * 60. && (setup.practice() || score.standing(&f.server).len() > 1) {
        let mut pads = f.bots.pads(f.server.snapshot());
        pads.resize_with(1.max(pads.len()), Pad::default);
        f.server.play_step(pads);
        score.count(&f.server, start);
        ticks += 1;
    }
    (f, score, ticks as f32 / 60.)
}
/// Whether two sides have touched each other.
fn met(f: &Fight, score: &Score) -> bool {
    score.people().iter().any(|t| t.damage > 0.) || score.standing(&f.server).len() < 2
}

#[test]
fn every_offer_begins_on_free_ground_in_sight() {
    let all = offers();
    let clock = std::time::Instant::now();
    let mut bad = vec![];
    for s in &all {
        let f = stage(s, 35, true);
        bad.extend((faults(s, &f).into_iter()).map(|fault| format!("{}: {fault}", told(s))));
        assert!(!f.bots.plays(0) && f.server.snapshot().you() == 0);
    }
    println!("{} offers in {:.1?}", all.len(), clock.elapsed());
    assert!(bad.is_empty(), "{} faults:\n{}", bad.len(), bad.join("\n"));
}

/// The same fight with every other gear, level, skill of the bots, number of runes and role.
fn variants(s: &Setup) -> Vec<Setup> {
    let mut all = vec![s.clone()];
    for row in s.rows() {
        let others = [Ask::Gear, Ask::Level, Ask::Temper, Ask::Runes];
        let seats = [Ask::MyRoles, Ask::TheirRoles].contains(&row.ask);
        if others.contains(&row.ask) {
            all.extend(
                (0..row.cells.len())
                    .filter(|c| row.chosen != Some(*c))
                    .map(|cell| {
                        let mut s = s.clone();
                        s.choose(row.ask, cell);
                        s
                    }),
            );
        } else if seats {
            // Everybody of a side turned once, twice and three times.
            for turns in 1..4 {
                let mut s = s.clone();
                (0..turns).for_each(|_| (0..row.cells.len()).for_each(|c| s.choose(row.ask, c)));
                all.push(s);
            }
        }
    }
    all
}
/// Plays them on two threads and tells in which ones nobody touches anybody.
fn idle(all: &[Setup], most: f32) -> Vec<String> {
    let half = |part: usize| {
        let mine = all.iter().enumerate().filter(move |(i, _)| i % 2 == part);
        let bad = mine.filter_map(move |(i, s)| {
            let (f, score, took) = seconds(s, 35 + i as u32, most);
            let play = f.server.snapshot().play.as_ref().unwrap();
            let lost = (f.server.snapshot().actors[..play.fighters.len()].iter())
                .any(|a| !a.at.is_finite());
            let quiet = !s.practice() && !met(&f, &score);
            (lost || quiet).then(|| format!("{} {:?} after {took:.0} s", told(s), s.write()))
        });
        bad.collect::<Vec<_>>()
    };
    std::thread::scope(|t| {
        let other = t.spawn(|| half(1));
        let mut bad = half(0);
        bad.extend(other.join().expect("a fight broke"));
        bad
    })
}
#[test]
#[ignore = "plays every offer, for minutes"]
fn in_every_offer_the_sides_fight() {
    let all = offers();
    let clock = std::time::Instant::now();
    let bad = idle(&all, 12.);
    println!("{} offers in {:.1?}", all.len(), clock.elapsed());
    assert!(bad.is_empty(), "{} idle:\n{}", bad.len(), bad.join("\n"));
}
#[test]
#[ignore = "plays every variant, for minutes"]
fn in_every_variant_the_sides_fight() {
    let mut all: Vec<Setup> = vec![];
    for kind in Kind::ALL {
        let usual = Setup::usual(kind);
        for foe in 0..usual.foes().len().max(1) {
            for place in 0..usual.grounds().len() {
                let mut s = usual.clone();
                s.choose(Ask::Foe, foe);
                s.choose(Ask::Place, place);
                all.extend(variants(&s));
            }
        }
    }
    let clock = std::time::Instant::now();
    let bad = idle(&all, 15.);
    println!("{} variants in {:.1?}", all.len(), clock.elapsed());
    assert!(bad.is_empty(), "{} idle:\n{}", bad.len(), bad.join("\n"));
}
#[test]
fn what_is_written_is_read_again_and_nonsense_changes_nothing() {
    for s in offers() {
        for s in variants(&s) {
            assert_eq!(Setup::read(s.kind, &s.write()), s);
        }
    }
    for kind in Kind::ALL {
        let usual = Setup::usual(kind);
        for text in [
            "null",
            "[]",
            "7",
            r#"{"against": "Kraken", "count": -3, "with": 9, "people": ["King"], "level": 1e40}"#,
            r#"{"place": 4, "gear": "Guard", "bots": null, "plenty": "yes", "count": 99}"#,
            r#"{"people": [], "with": ["Healer","Healer","Healer","Healer","Healer","Healer","Healer"]}"#,
        ] {
            let read = Setup::read(kind, &serde_json::from_str(text).unwrap());
            if kind != Kind::Solo {
                assert_eq!(read, usual, "{kind:?} {text}");
            }
            read.rows();
        }
    }
}
#[test]
fn the_same_seed_is_the_same_fight() {
    for kind in Kind::ALL {
        let s = Setup::usual(kind);
        let end = |seed| {
            let (f, _, took) = seconds(&s, seed, 8.);
            let s = f.server.snapshot();
            let at = s.actors[..f.sides.len()].iter().map(|a| (a.at, a.hp));
            (took, at.collect::<Vec<_>>())
        };
        assert_eq!(end(4), end(4), "{kind:?}");
        assert_ne!(end(4), end(5), "{kind:?}");
    }
}
/// People cannot hurt each other in the ring without an oath, unless the fight opens it.
#[test]
fn only_a_chosen_fight_opens_the_ring() {
    let hurt = |open: bool| {
        let mut f = stage(&Setup::usual(Kind::Teams), 7, false);
        f.server.field().1.open_ring = open;
        let mut score = Score::new(&f.sides);
        let start = f.server.snapshot().tick;
        for _ in 0..900 {
            let pads = f.bots.pads(f.server.snapshot());
            f.server.play_step(pads);
            score.count(&f.server, start);
        }
        score.people().iter().map(|t| t.damage).sum::<f32>()
    };
    assert!(hurt(true) > 20.);
    assert_eq!(hurt(false), 0.);
    assert!(!Play::default().open_ring);
    assert!(!Server::world().field().1.open_ring);
}
#[test]
fn whatever_dies_stays_dead() {
    let mut f = stage(&Setup::usual(Kind::Mobs), 3, true);
    let (actors, _) = f.server.field();
    actors[1..4].iter_mut().for_each(|a| a.hp = 0.);
    for _ in 0..60 * 60 * 4 {
        f.server.play_step(vec![Pad::default()]);
    }
    let s = f.server.snapshot();
    assert!(s.actors[1..4].iter().all(|a| a.hp <= 0.));
}
