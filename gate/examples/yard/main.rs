//! A world to try a real client on:
//! `cargo run --example yard -- FOLDER [PORT] [SECONDS]`. Every SECONDS
//! somebody is hurt and fails, with 0 only on `hurt NAME`; `quit` ends it.
//! Started again in the same folder it goes on with the same tokens. Files
//! `FOLDER/guide/NAME.md` replace its handbook; the first line of each says
//! when to load it.

mod world;

use bellward_gate::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    time::Duration,
};
use world::{Someone, World, handbook, shelves, view};

const NAMES: [&str; 3] = ["Ash", "Wren", "Tarn"];
const IDEALS: [&str; 3] = [
    "Leave things better than you found them.",
    "Nobody tells you where to go.",
    "Everything wants to be understood.",
];

/// What a game has to save.
#[derive(Default, Serialize, Deserialize)]
struct Saved {
    tokens: Vec<TokenRow>,
    diaries: BTreeMap<String, Diary>,
    kept: BTreeMap<String, Kept>,
    people: BTreeMap<String, Someone>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let folder = PathBuf::from(args.next().ok_or("Usage: yard FOLDER [PORT] [SECONDS]")?);
    let mut number = |usual: u64| match args.next() {
        Some(p) => p
            .to_str()
            .ok_or("Bad number")?
            .parse()
            .map_err(|_| "Bad number"),
        None => Ok(usual),
    };
    let port = u16::try_from(number(46260)?)?;
    let every = number(30)? * 20;

    let file = folder.join("yard.json");
    let saved: Saved = match fs::read(&file) {
        Ok(text) => serde_json::from_slice(&text)?,
        Err(_) => Saved::default(),
    };
    let tokens = Arc::new(Tokens::load(saved.tokens));
    let history = Arc::new(Memory::default());
    for (name, diary) in saved.diaries {
        history.import(&name, diary);
    }
    let kept = Arc::new(Keepsakes::default());
    for (name, one) in saved.kept {
        kept.import(&name, one);
    }
    let settings = Settings {
        port,
        yardsticks: vec!["duelist".into(), "bear".into()],
        look: view(),
        shelves: shelves(),
        ..Settings::default()
    };
    let (gate, mut door) = Gate::open(
        settings,
        tokens.clone(),
        history.clone(),
        kept.clone(),
        guide(&folder.join("guide"))?.unwrap_or_else(handbook),
    )?;
    let known = tokens.characters();
    for (name, ideal) in NAMES.into_iter().zip(IDEALS) {
        if known.iter().any(|k| k == name) {
            continue;
        }
        let token = tokens.make(name)?;
        let mind = Mind {
            name: name.into(),
            ideal: ideal.into(),
            ..Mind::default()
        };
        let path = write_client_config(&folder.join(name), &gate.url(), &token, &mind)?;
        private(&folder.join(name).join("token"), token.show())?;
        println!("{name}: {}", path.display());
    }
    println!("Open at {}. Type hurt NAME, or quit.", gate.url());

    let (tx, said) = mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            let _ = tx.send(line.trim().to_string());
        }
    });
    let mut world = World::new(&NAMES);
    world.spar = Duration::from_secs(3);
    // New characters have no script yet.
    world.people.values_mut().for_each(|p| p.scripts.clear());
    world.people.extend(saved.people);
    loop {
        match said.try_recv() {
            Ok(line) if line == "quit" => break,
            Ok(line) => {
                if let Some(who) = line.strip_prefix("hurt ") {
                    world.mishap(&gate, who);
                }
            }
            Err(_) => {}
        }
        for asked in door.take(32) {
            println!("{}: {}", asked.who, name_of(&asked.ask));
            world.answer(asked, &gate);
        }
        world.tick(&gate, every);
        std::thread::sleep(Duration::from_millis(50));
    }
    gate.close();
    let all = |n: &&str| n.to_string();
    let saved = Saved {
        tokens: tokens.rows(),
        diaries: NAMES
            .iter()
            .filter_map(|n| Some((all(n), history.export(n)?)))
            .collect(),
        kept: NAMES.iter().map(|n| (all(n), kept.export(n))).collect(),
        people: world.people,
    };
    private(&file, &serde_json::to_string(&saved)?)?;
    Ok(())
}

fn guide(folder: &Path) -> std::io::Result<Option<Handbook>> {
    if !folder.is_dir() {
        return Ok(None);
    }
    let mut files: Vec<PathBuf> = fs::read_dir(folder)?
        .map(|f| f.map(|f| f.path()))
        .collect::<Result<_, _>>()?;
    files.sort();
    let mut topics = Vec::new();
    for file in files {
        let all = fs::read_to_string(&file)?;
        let (about, text) = all.split_once('\n').unwrap_or((&all, ""));
        topics.push(Topic {
            name: file
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into(),
            about: about.into(),
            text: text.into(),
        });
    }
    Ok(Some(Handbook(topics)))
}

fn private(path: &Path, text: &str) -> std::io::Result<()> {
    let mut open = fs::OpenOptions::new();
    open.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut open, 0o600);
    open.open(path)?.write_all(text.as_bytes())
}

fn name_of(ask: &Ask) -> &'static str {
    match ask {
        Ask::Look(_) => "look",
        Ask::ReadScript(..) => "read script",
        Ask::Versions { .. } => "list versions",
        Ask::WriteScript { .. } => "write script",
        Ask::Say { .. } => "say",
        Ask::Shelf { .. } => "read a shelf",
        Ask::Notes(_) => "read notes",
        Ask::WriteNotes { .. } => "write notes",
        Ask::Spar { .. } => "spar",
    }
}
