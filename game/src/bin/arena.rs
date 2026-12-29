//! Lets two sides of bots and mobs fight without a window and prints how it went.
//!
//! `cargo run --release --bin arena -- fighter,healer quiet_fighter,quiet_fighter 200`
//! `cargo run --release --bin arena -- swordsman@30 wolf,wolf,wolf`
//!
//! `BELLWARD_BALANCE=FILE` before it tries other numbers than those of the game, and `RUNES=200` gives
//! everybody more runes than a duel takes.
use bellward_effects::{
    bots::{
        arena::{Entrant, Outcome, RUNES, fight},
        brains::NAMES,
    },
    sim::{Balance, Numbers, beasts::Beast},
};
use std::{collections::BTreeMap, time::Instant};

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    #[cfg(feature = "minds")]
    if matches!(args.first().map(String::as_str), Some("trial" | "replay")) {
        if let Err(e) = trials::main(&args) {
            eprintln!("arena: {e}");
            std::process::exit(2);
        }
        return;
    }
    let [left, right, rest @ ..] = &args[..] else {
        eprintln!(
            "arena SIDE SIDE [FIGHTS] [FIRST SEED] [MOST SECONDS]\nWith minds: arena trial PLAN.json | arena replay RESULTS.jsonl\nA side is a list such as \
             fighter,healer or swordsman@30,healer@30 for people of level 30."
        );
        eprintln!("Brains: {}", NAMES.join(", "));
        let mobs: Vec<_> = Beast::ALL.iter().map(|b| b.name()).collect();
        eprintln!("Mobs: {}", mobs.join(", "));
        std::process::exit(2);
    };
    let number = |i: usize, usual: u32| rest.get(i).map_or(usual, |v| v.parse().expect("a number"));
    let (fights, first, most) = (number(0, 100), number(1, 1), number(2, 120));
    let runes = std::env::var("RUNES").map_or(RUNES, |v| v.parse().expect("a number of runes"));
    let side = |names: &str, side: u8| -> Vec<_> {
        (names.split(','))
            .map(|n| Entrant::named(n, side).unwrap_or_else(|| panic!("no brain called {n}")))
            .map(|e| Entrant { runes, ..e })
            .collect()
    };
    if let Ok(path) = std::env::var("BELLWARD_BALANCE") {
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let balance = Balance::read(&text).unwrap_or_else(|e| panic!("{path} is wrong:\n{e}"));
        Numbers::from(balance).play_by();
    }
    let begun = Instant::now();
    let all: Vec<_> = (first..first + fights)
        .map(|seed| {
            // Every second fight they change seats.
            let sides = [side(left, 1), side(right, 2)];
            let turn = if seed % 2 == 1 { sides[1].len() } else { 0 };
            let mut both: Vec<_> = sides.into_iter().flatten().collect();
            both.rotate_right(turn);
            let mut o = fight(seed, most as f32, both);
            let count = o.people.len();
            o.people.rotate_left(turn);
            for d in &mut o.deaths {
                d.who = (d.who + count - turn) % count;
            }
            o
        })
        .collect();
    let spent = begun.elapsed().as_secs_f32();
    let wins = |side| all.iter().filter(|o| o.winner == Some(side)).count();
    let mean = |f: &dyn Fn(&Outcome) -> f32| all.iter().map(f).sum::<f32>() / fights.max(1) as f32;
    let length = mean(&|o| o.seconds);
    println!("{left} against {right}, {fights} fights");
    println!(
        "wins {} to {}, undecided {}, {length:.1} s a fight, {:.1} fights a second",
        wins(1),
        wins(2),
        fights as usize - wins(1) - wins(2),
        fights as f32 / spent
    );
    let open: Vec<_> = (first..)
        .zip(&all)
        .filter(|(_, o)| o.winner.is_none())
        .collect();
    if !open.is_empty() {
        let seeds: Vec<_> = open.iter().map(|(seed, _)| seed.to_string()).collect();
        println!("undecided seeds: {}", seeds.join(", "));
    }
    let names = left.split(',').chain(right.split(','));
    for (i, name) in names.enumerate() {
        println!(
            "{i} {name}: damage {:.0}, to its own side {:.1}, healed {:.0}, itself {:.0}, falls {:.2}, wasted {:.2}",
            mean(&|o| o.people[i].damage),
            mean(&|o| o.people[i].friendly),
            mean(&|o| o.people[i].healed),
            mean(&|o| o.people[i].own),
            mean(&|o| o.deaths.iter().filter(|d| d.who == i).count() as f32),
            mean(&|o| o.people[i].wasted as f32),
        );
        let mut casts = BTreeMap::new();
        for (what, n) in all.iter().flat_map(|o| &o.people[i].casts) {
            *casts.entry(what).or_insert(0) += n;
        }
        let casts = casts.iter().map(|(what, n)| {
            let what = format!("{what:?}");
            let what = what.trim_start_matches("Cast(").trim_end_matches(')');
            format!("{what} {:.1}", *n as f32 / fights as f32)
        });
        println!("  {}", casts.collect::<Vec<_>>().join(", "));
    }
    let mut causes = BTreeMap::new();
    for d in all.iter().flat_map(|o| &o.deaths) {
        let what = d.with.map_or("the pond".into(), |w| format!("{w:?}"));
        *causes.entry(what).or_insert(0) += 1;
    }
    println!("falls by {causes:?}");
}

#[cfg(feature = "minds")]
mod trials {
    use bellward_effects::{
        bots::arena::trial::{
            Match, Policy, Scene, Tape, divergence, fingerprint, record, replay, starts,
        },
        sim::{DT, Numbers},
    };
    use serde::{Deserialize, Serialize};
    use std::{
        collections::BTreeSet,
        error::Error,
        fs,
        io::{BufRead, BufReader, Write},
        path::Path,
    };

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields, rename_all = "snake_case")]
    enum Controller {
        Rust(String),
        Variant {
            brain: String,
            tactics: bellward_effects::bots::Tactics,
        },
        Luau {
            file: String,
            version: u32,
        },
    }
    impl Controller {
        fn load(self, dir: &Path) -> std::io::Result<Policy> {
            Ok(match self {
                Self::Rust(name) => Policy::Rust(name),
                Self::Variant { brain, tactics } => Policy::Variant { brain, tactics },
                Self::Luau { file, version } => Policy::Luau {
                    source: fs::read_to_string(dir.join(file))?,
                    version,
                },
            })
        }
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Plan {
        scene: Scene,
        sides: Vec<Vec<String>>,
        seeds: Vec<u32>,
        ticks: u32,
        starts: String,
        old: Controller,
        new: Controller,
    }

    #[derive(Serialize, Deserialize, PartialEq)]
    #[serde(deny_unknown_fields)]
    struct Build {
        schema: u32,
        binary: String,
        balance: String,
        tick_hz: u32,
    }

    #[derive(Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Row {
        build: Build,
        seeds: Vec<u32>,
        branch: String,
        tape: Tape,
    }

    pub fn main(args: &[String]) -> Result<(), Box<dyn Error>> {
        let [mode, path] = args else {
            return Err("expected trial PLAN.json or replay RESULTS.jsonl".into());
        };
        let binary = fingerprint(fs::read(std::env::current_exe()?)?);
        let balance = fingerprint(format!("{:?}", *Numbers::default()));
        let build = || Build {
            schema: 1,
            binary: binary.clone(),
            balance: balance.clone(),
            tick_hz: DT.recip().round() as u32,
        };
        if mode == "replay" {
            let mut count = 0;
            for line in BufReader::new(fs::File::open(path)?).lines() {
                let row: Row = serde_json::from_str(&line?)?;
                if row.build != build() {
                    return Err("incompatible build, balance or schema".into());
                }
                replay(&row.tape).map_err(|e| format!("row {}: {e}", count + 1))?;
                count += 1;
            }
            if count == 0 {
                return Err("empty replay".into());
            }
            println!("verified {count} input tapes");
            return Ok(());
        }
        let plan: Plan = serde_json::from_slice(&fs::read(path)?)?;
        if plan.starts != "all"
            || plan.seeds.is_empty()
            || plan.seeds.iter().collect::<BTreeSet<_>>().len() != plan.seeds.len()
        {
            return Err("require all starts and a nonempty list of distinct seeds".into());
        }
        let dir = Path::new(path).parent().unwrap();
        let old = plan.old.load(dir)?;
        let new = plan.new.load(dir)?;
        if old.id() == new.id() {
            return Err("identical policy identifiers".into());
        }
        let mut out = std::io::stdout().lock();
        for &seed in &plan.seeds {
            for start in starts(plan.sides.len())? {
                let fixture = Match {
                    scene: plan.scene,
                    sides: plan.sides.clone(),
                    seed,
                    start,
                    ticks: plan.ticks,
                };
                for (branch, policy) in [("old", &old), ("new", &new)] {
                    let tape = record(&fixture, policy, 1)?;
                    let again = bellward_effects::bots::arena::trial::repeat(&fixture, policy, 2)?;
                    if let Some(tick) = divergence(&tape, &again) {
                        return Err(
                            format!("repeat divergence: {fixture:?} {branch} tick {tick}").into(),
                        );
                    }
                    let row = Row {
                        build: build(),
                        seeds: plan.seeds.clone(),
                        branch: branch.into(),
                        tape,
                    };
                    let bytes = serde_json::to_vec(&row)?;
                    replay(&serde_json::from_slice::<Row>(&bytes)?.tape)?;
                    out.write_all(&bytes)?;
                    out.write_all(b"\n")?;
                }
            }
        }
        Ok(())
    }
}
