//! A world to try a real client on:
//! `cargo run --example yard -- FOLDER [PORT]`, then `quit` to end.

mod world;

use bellward_gate::*;
use std::{path::PathBuf, sync::Arc, sync::mpsc, time::Duration};
use world::{World, handbook, shelves, view};

const NAMES: [&str; 2] = ["Ash", "Wren"];
const IDEALS: [&str; 2] = [
    "Leave things better than you found them.",
    "Nobody tells you where to go.",
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let folder = PathBuf::from(args.next().ok_or("Usage: yard FOLDER [PORT]")?);
    let port = match args.next() {
        Some(p) => p.to_str().ok_or("Bad port")?.parse()?,
        None => 46260,
    };
    let tokens = Arc::new(Tokens::default());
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
        Arc::new(Memory::default()),
        Arc::new(Keepsakes::default()),
        handbook(),
    )?;
    for (name, ideal) in NAMES.into_iter().zip(IDEALS) {
        let token = tokens.make(name)?;
        let mind = Mind {
            name: name.into(),
            ideal: ideal.into(),
            ..Mind::default()
        };
        let path = write_client_config(&folder.join(name), &gate.url(), &token, &mind)?;
        println!("{name}: {}", path.display());
    }
    println!("Open at {}. Type quit to end.", gate.url());

    let (tx, quit) = mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            if line.trim() == "quit" {
                let _ = tx.send(());
            }
        }
    });
    let mut world = World::new(&NAMES);
    world.spar = Duration::from_secs(3);
    while quit.try_recv().is_err() {
        for asked in door.take(32) {
            println!("{}: {}", asked.who, name_of(&asked.ask));
            world.answer(asked, &gate);
        }
        world.tick(&gate);
        std::thread::sleep(Duration::from_millis(50));
    }
    gate.close();
    Ok(())
}

fn name_of(ask: &Ask) -> &'static str {
    match ask {
        Ask::Look(_) => "look",
        Ask::ReadScript(..) => "read script",
        Ask::Versions { .. } => "list versions",
        Ask::WriteScript { .. } => "write script",
        Ask::Say(..) => "say",
        Ask::Shelf { .. } => "read a shelf",
        Ask::Notes(_) => "read notes",
        Ask::WriteNotes { .. } => "write notes",
        Ask::Spar { .. } => "spar",
    }
}
