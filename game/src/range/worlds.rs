//! A saved world in the window. `--world NAME` puts the player among its characters.
//! The capture scenes `script-1v1/7` and `talk` show scripts without a world on disk.
use super::*;
use crate::grounds::Session;
use bellward_effects::{
    bots::Bonds,
    bots::arena::{Entrant, stage},
    link::{
        World, listen,
        script::{Script, Shared},
        world::PORT,
    },
    net::Remote,
    sim::Server,
};
use bellward_mind::{Draft, Mind};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

/// The end that the system asked for, as Ctrl+C or at the end of a session.
#[derive(Resource, Clone, Default)]
pub struct Over(Arc<AtomicBool>);

/// A demonstration can replace the whole cast. Never save it over a world.
pub fn check_scene() {
    let has = |name: &str| std::env::args_os().any(|a| a == name);
    if has("--connect") {
        for flag in ["--world", "--as", "--bots", "--port"] {
            if has(flag) {
                stop(&format!("Choose either --connect or {flag}"));
            }
        }
    } else if has("--cert") || has("--token") {
        stop("--cert and --token require --connect");
    }
    if has("--launcher") {
        for flag in ["--connect", "--world", "--as", "--bots", "--port"] {
            if has(flag) {
                stop(&format!("Choose either --launcher or {flag}"));
            }
        }
    } else if has("--island") {
        stop("--island requires --launcher");
    }
    if let Some(flag) = ["--world", "--connect"].into_iter().find(|flag| has(flag)) {
        for key in [
            "RANGE_BENCH",
            "GROUNDS_POSE",
            "GROUNDS_SEQUENCE",
            "RANGE_CAPTURE",
        ] {
            if std::env::var_os(key).is_some() {
                stop(&format!(
                    "Unset {key} before opening a saved world with {flag}"
                ));
            }
        }
    }
}

pub fn remote(g: &mut Range, bonds: &mut Bonds, over: &Over) -> Option<Remote> {
    use bellward_gate::Token;
    let args: Vec<_> = std::env::args_os().collect();
    if !args.iter().any(|v| v == "--connect") {
        return None;
    }
    let value = |key: &str| {
        args.windows(2)
            .find(|v| v[0] == key)
            .map(|v| &v[1])
            .unwrap_or_else(|| stop(&format!("Joining a world requires {key} and its value")))
    };
    let address = value("--connect")
        .to_str()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| stop("--connect needs an IP address and port"));
    let cert = std::fs::read(value("--cert"))
        .unwrap_or_else(|e| stop(&format!("Cannot read the world certificate: {e}")));
    let key = std::fs::read_to_string(value("--token"))
        .unwrap_or_else(|e| stop(&format!("Cannot read the character token: {e}")));
    let token = Token::read(&key).unwrap_or_else(|| stop("Invalid character token"));
    let opened = listen(over.0.clone())
        .and_then(|()| Remote::connect(address, &cert, token, &mut g.server, bonds));
    let remote = opened.unwrap_or_else(|e| stop(&format!("Cannot join {address}: {e}")));
    info!(
        "Joined {address} as {}",
        g.server.snapshot().controlled().name
    );
    Some(remote)
}

/// The world after `--world`, or nothing. Ends the program if it cannot be opened.
pub fn wish(g: &mut Range, over: &Over) -> Option<World> {
    let args: Vec<_> = std::env::args().collect();
    let after = |name| {
        let i = args.iter().position(|a| a == name)?;
        Some(args.get(i + 1).cloned().unwrap_or_default())
    };
    let name = after("--world")?;
    let port = match after("--port").map(|p| p.parse()) {
        None => PORT,
        Some(Ok(port)) => port,
        Some(Err(_)) => stop("--port needs a number"),
    };
    if after("--bots").is_some() {
        stop("--bots and --world do not go together");
    }
    let (world, server) = open(&name, port, over).unwrap_or_else(|e| stop(&e));
    g.server = server;
    Some(world)
}
pub fn open(name: &str, port: u16, over: &Over) -> Result<(World, Server), String> {
    let opened = listen(over.0.clone()).and_then(|()| World::open(name, "range", port, true));
    let (world, server) = opened.map_err(|e| e.to_string())?;
    for line in &world.news {
        warn!("{line}");
    }
    info!("{name} is open at {}", world.url());
    Ok((world, server))
}
fn stop(why: &str) -> ! {
    eprintln!("{why}");
    std::process::exit(2);
}
/// Ctrl+C and the end of a session close the window as its button does.
pub fn end(over: Res<Over>, mut exit: MessageWriter<AppExit>) {
    if over.0.load(Ordering::Relaxed) {
        exit.write(AppExit::Success);
    }
}
/// The world is written down before the window is gone.
pub fn leave(
    mut exits: MessageReader<AppExit>,
    mut session: ResMut<Session>,
    mut game: ResMut<Game>,
) {
    if exits.read().next().is_some() {
        session.remote.take();
        if let Some(world) = session.world.take() {
            world.close(&game.0.server);
        }
        game.0.playing = false;
    }
}

/// The handbook's program that chooses whom it fights, here a yardstick.
fn handbook() -> String {
    let text = bellward_mind::guide("examples").unwrap_or_default();
    let mut all = text.split("```lua\n");
    let text = all.find(|t| t.contains("state.fight")).unwrap_or_default();
    let text = text.split("```").next().unwrap_or_default();
    text.replace("THEIR NAME", "fighter")
}
fn led(name: &str, side: u8, text: &str) -> Entrant {
    let mut mind = Mind::new(u64::from(side));
    mind.change(Draft::new(text).unwrap(), "", 0.);
    let mut entrant = Entrant::named("fighter", side).unwrap();
    entrant.name = name.into();
    entrant.brain = Some(Box::new(Script::new(Shared::new(mind, 0.))));
    entrant
}
pub fn scene(session: &mut Session, g: &mut Range, name: &str, t: u32) -> bool {
    let (name, seed) = name.split_once('/').unwrap_or((name, ""));
    let mut entrants = match name {
        "script-1v1" => vec![
            led("script", 1, &handbook()),
            Entrant::named("fighter", 2).unwrap(),
        ],
        "talk" => vec![
            led(
                "Ash",
                1,
                "wait(0.5)\nsay(\"Good day, Wren. I have seen three wolves behind the pond, and one of them \
                 limps. Shall we go together?\")\nkeep_distance(person(\"Wren\"), 3)\nwait(99)",
            ),
            led(
                "Wren",
                1,
                "on(\"said\", function(e) wait(1) say(\"After you.\") end)\nwait(99)",
            ),
            Entrant::named("beam_holder", 2).unwrap(),
        ],
        _ => return false,
    };
    if t == 0 {
        session.seed = seed.parse().unwrap_or(session.seed);
        if name == "talk" {
            entrants[2].brain = None;
        }
        (g.server, session.bots) = stage(session.seed, entrants);
    }
    let pads = session.bots.pads(g.server.snapshot());
    g.server.play_step(pads);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use bellward_effects::link::sheet::{Folder, Sheet, peek};

    #[test]
    fn a_world_goes_on_in_the_window_and_is_kept_at_its_end() {
        // The data folder belongs to a process, so this test runs again in one of its own.
        const NAME: &str = "worlds::tests::a_world_goes_on_in_the_window_and_is_kept_at_its_end";
        if std::env::var_os("LINK_APART").is_none() {
            let data = format!("/tmp/opencode/bellward-window-{}", std::process::id());
            std::fs::create_dir_all(&data).unwrap();
            let out = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", NAME])
                .env("LINK_APART", "1")
                .env("XDG_DATA_HOME", &data)
                .output()
                .unwrap();
            std::fs::remove_dir_all(&data).unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stdout)
            );
            return;
        }
        let mut mind = Mind::new(1);
        let text = "state.n = 0 while true do state.n += 1 walk(place(0, 1)) wait(0.1) end";
        mind.change(Draft::new(text).unwrap(), "", 0.);
        let mut sheet = Sheet::new("Ash", 2, vec!["A03".into()]);
        sheet.script = Some(mind.save(0.));
        Folder::open("yard", "test", true)
            .unwrap()
            .save(&sheet)
            .unwrap();

        let mut game = Game::default();
        let g = &mut game.0;
        let mut session = Session::default();
        let (world, server) = World::open("yard", "test", 0, true).unwrap();
        (session.world, g.server) = (Some(world), server);
        session.reset(g);
        g.playing = true;
        let began = [0, 1].map(|i| g.server.snapshot().actors[i].at);
        for _ in 0..120 {
            session.draw(g, 1. / 60., 1.6);
        }
        let tick = g.server.snapshot().tick;
        assert!(tick > 100);
        let s = g.server.snapshot();
        assert_eq!(s.play.as_ref().unwrap().fighters[1].name, "Ash");
        let moved = |i: usize| s.actors[i].at.distance(began[i]);
        assert!(
            moved(1) > 1. && moved(0) < 0.1,
            "{} {} {:?}",
            moved(0),
            moved(1),
            s.actors[1]
        );
        // R only lets go of the keys, and a pause stops the ticks.
        session.reset(g);
        g.playing = false;
        session.draw(g, 1. / 60., 1.6);
        assert_eq!(g.server.snapshot().tick, tick);
        session.world.take().unwrap().close(&g.server);
        let saved = peek("yard").unwrap().remove(0);
        assert!(saved.script.unwrap().state["n"].as_u64() > Some(5));
    }
}
