//! Saved worlds from the command line: run one without a window, or say who lives in it.
use bellward_effects::{
    bots::arena,
    link::{
        World,
        facts::Facts,
        folk, give, listen,
        race::{Race, Standing},
        rename::rename,
        sheet::{self, Folder, Ground, School, Sheet},
        world::{PORT, ROOM},
    },
    net::Host,
    sim::{
        DT, HUMANS, Numbers, Skill, WORLD, bell, foot,
        items::{ITEMS, Kind, RELICS, SEAL},
        start::GROWN,
    },
};
use glam::Vec2;
use std::{
    io::{self, Write},
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

/// Nobody has to listen: a closed pipe must not end a world.
macro_rules! tell {
    ($($t:tt)*) => {{ let _ = writeln!(io::stdout(), $($t)*); }};
}
macro_rules! complain {
    ($($t:tt)*) => {{ let _ = writeln!(io::stderr(), $($t)*); }};
}

const USAGE: &str = "\
world run NAME [--port N] [--facts PATH] [--listen IP:PORT]
world add NAME CHARACTER [--human N] [--kit fighter|healer|guard] [--at X,Z] [--soul first|later]
world add-player NAME CHARACTER [--human N] [--kit fighter|healer|guard] [--at X,Z] [--soul first|later]
world plant NAME
world party NAME CHARACTER CHARACTER...
world race NAME [TEAM CHARACTER...]
world give NAME CHARACTER ITEM
world admin NAME [CHARACTER [off]]
world player NAME [NEW_NAME]
world list NAME
world remove NAME CHARACTER";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match act(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            complain!("{e}");
            ExitCode::from(2)
        }
    }
}
fn wrong(why: impl Into<String>) -> io::Error {
    io::Error::other(why.into())
}
fn act(args: &[String]) -> io::Result<()> {
    let mut plain = vec![];
    let mut options = vec![];
    let mut rest = args.iter().map(String::as_str);
    while let Some(arg) = rest.next() {
        match arg.strip_prefix("--") {
            Some(name) => {
                let value = rest
                    .next()
                    .ok_or(wrong(format!("--{name} needs a value")))?;
                options.push((name, value));
            }
            None => plain.push(arg),
        }
    }
    let known: &[&str] = match plain.first() {
        Some(&"run") => &["port", "facts", "listen"],
        Some(&"add" | &"add-player") => &["human", "kit", "at", "soul"],
        _ => &[],
    };
    if let Some((name, _)) = options.iter().find(|o| !known.contains(&o.0)) {
        return Err(wrong(format!("There is no option --{name} here.\n{USAGE}")));
    }
    let option = |name: &str| options.iter().rfind(|o| o.0 == name).map(|o| o.1);
    let number = |name: &str, least: u16, most: u16| match option(name) {
        None => Ok(None),
        Some(v) => (v.parse().ok())
            .filter(|n| (least..=most).contains(n))
            .map(Some)
            .ok_or(wrong(format!(
                "--{name} is a number from {least} to {most}"
            ))),
    };
    match plain[..] {
        ["run", name] => run(
            name,
            number("port", 0, u16::MAX)?.unwrap_or(PORT),
            option("facts"),
            option("listen").map(str::parse).transpose().map_err(|_| {
                wrong("--listen needs an IP address and port, such as 127.0.0.1:4433")
            })?,
        ),
        [command @ ("add" | "add-player"), name, who] => {
            let human = number("human", 1, HUMANS as u16)?;
            add(
                name,
                who,
                human,
                option("kit").unwrap_or("fighter"),
                option("at"),
                option("soul"),
                command == "add-player",
            )
        }
        ["plant", name] => plant(name),
        ["party", name, ref who @ ..] => party(name, who),
        ["race", name] => standing(name),
        ["race", name, team, ref who @ ..] => race(name, team, who),
        ["give", name, who, ref item @ ..] if !item.is_empty() => hand(name, who, &item.join(" ")),
        ["admin", name] => admins(name),
        ["admin", name, who] => admin(name, who, true),
        ["admin", name, who, "off"] => admin(name, who, false),
        ["player", name] => player(name),
        ["player", name, new] => call(name, new),
        ["list", name] => list(name),
        ["remove", name, who] => remove(name, who),
        _ => Err(wrong(USAGE)),
    }
}

fn run(
    name: &str,
    port: u16,
    path: Option<&str>,
    address: Option<std::net::SocketAddr>,
) -> io::Result<()> {
    let over = Arc::new(AtomicBool::new(false));
    listen(over.clone())?;
    let (mut world, mut server) = World::open_to(name, "world run", port, false, Some(ROOM))?;
    let mut host = address.map(|addr| Host::listen(&world, addr)).transpose()?;
    if let Some(h) = &host {
        tell!(
            "Windows can join at {} with the certificate {}",
            h.address(),
            h.certificate.display()
        );
    }
    let mut facts = path
        .map(|path| Facts::create(path, &mut server))
        .transpose()?;
    for line in &world.news {
        complain!("{line}");
    }
    let who: Vec<_> = world.characters().collect();
    tell!("{name} runs with {} at {}", who.join(", "), world.url());
    let tick = Duration::from_secs_f32(DT);
    let mut next = Instant::now();
    let mut recorded = Ok(());
    while !over.load(Ordering::Relaxed) {
        let pads = match &mut host {
            Some(host) => host.before(&mut world, &mut server),
            None => world.before(&server),
        };
        if let Some(log) = &mut facts {
            recorded = log.step(&mut server, &pads);
        } else {
            server.play_step(pads);
        }
        world.after(&mut server);
        if let Some(h) = &mut host {
            h.after(&world, &server);
        }
        if recorded.is_err() {
            break;
        }
        next += tick;
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        } else if now - next > tick * 15 {
            // After a pause of the computer the world goes on, it does not catch up.
            next = now;
        }
    }
    drop(host);
    world.try_close(&server)?;
    tell!("{name} is saved");
    recorded?;
    if let Some(log) = facts {
        log.finish(&mut server)?;
    }
    Ok(())
}
fn add(
    name: &str,
    who: &str,
    human: Option<u16>,
    kit: &str,
    at: Option<&str>,
    soul: Option<&str>,
    window: bool,
) -> io::Result<()> {
    if !sheet::good_name(who) {
        return Err(wrong(
            "A name is a letter, then letters, digits or -, at most 24",
        ));
    }
    if !["fighter", "healer", "guard"].contains(&kit) {
        return Err(wrong("--kit is fighter, healer or guard"));
    }
    let asked = match soul {
        Some(_) if at.is_some() => {
            return Err(wrong(
                "Whoever begins at a place of their own does not learn on the island in the sky",
            ));
        }
        None if at.is_some() => None,
        None | Some("first") => Some(School::First),
        Some("later") => Some(School::Later),
        Some(_) => return Err(wrong("--soul is first or later")),
    };
    let folder = Folder::open(name, "world add", true)?;
    let (ground, sheets, news) = folder.load()?;
    news.iter().for_each(|line| complain!("{line}"));
    // Nobody could finish without the teachers, and nobody leaves before that.
    let school = asked.filter(|_| folk::teach(&sheets));
    if soul.is_some() && school.is_none() {
        return Err(wrong(format!(
            "The island in the sky has no teachers in {name}. `world plant {name}` brings them"
        )));
    }
    let start = match at {
        Some(at) => Some(place(at)?),
        None if school.is_some() => Some(nearby(bell::WAKE)?),
        None => None,
    };
    let new = ground.is_none();
    let ground = ground.unwrap_or_else(|| Ground {
        seed: sheet::seed(name),
        ..Ground::default()
    });
    if ground.names(&sheets).any(|n| n.eq_ignore_ascii_case(who)) {
        return Err(wrong(format!("{who} already lives in {name}")));
    }
    if sheets.len() >= ROOM {
        return Err(wrong(format!("{name} is full: it holds {ROOM}")));
    }
    if new {
        folder.save_ground(&ground)?;
    }
    let human = human.map_or(sheets.len() + 1, |n| usize::from(n) - 1);
    let kit = arena::kit(kit).into_iter().map(String::from).collect();
    let mut sheet = Sheet::new(who, human % HUMANS, kit);
    sheet.start = start;
    sheet.school = school;
    sheet.window = window;
    let tokens = bellward_gate::Tokens::default();
    let token = tokens.make(who)?;
    sheet.token = tokens.rows().pop();
    // The token first: a character without one could never be led.
    let path = folder.save_token(who, token.show())?;
    folder.save(&sheet)?;
    if school.is_some() {
        tell!("{who} begins as a pupil on the island in the sky");
    } else if let Some(at) = start {
        tell!("{who} begins at {:.1},{:.1}", at.x, at.y);
    } else {
        tell!(
            "{who} begins in the village. The island in the sky has no teachers before `world plant {name}`"
        );
    }
    tell!("{who} lives in {name}. Its token is in {}", path.display());
    Ok(())
}
/// Shopkeepers and guards of the game. Whoever is there already stays as they are.
fn plant(name: &str) -> io::Result<()> {
    let folder = Folder::open(name, "world plant", true)?;
    let (came, news) = folk::plant(&folder, ROOM)?;
    news.iter().for_each(|line| complain!("{line}"));
    if came.is_empty() {
        tell!("Nobody new came to {name}");
    } else {
        tell!("{} live in {name} now", came.join(", "));
    }
    Ok(())
}
/// The nearest place to `X,Z` where a newcomer can stand.
fn place(text: &str) -> io::Result<Vec2> {
    let (low, high) = (WORLD.low, WORLD.high);
    let at = text.split_once(',').and_then(|(x, z)| {
        let at = Vec2::new(x.trim().parse().ok()?, z.trim().parse().ok()?);
        (at.cmpge(low).all() && at.cmple(high).all()).then_some(at)
    });
    let at = at.ok_or(wrong(format!(
        "--at is X,Z with X from {} to {} and Z from {} to {}",
        low.x, high.x, low.y, high.y
    )))?;
    nearby(at)
}
fn nearby(at: Vec2) -> io::Result<Vec2> {
    let free = foot::nearest(at, |p| GROWN.iter().all(|(t, _)| t.distance(p) > 1.2));
    Ok(free.ok_or(wrong("Nobody can stand near there"))?.0)
}
fn party(name: &str, who: &[&str]) -> io::Result<()> {
    if who.len() < 2 {
        return Err(wrong("A party has two or more"));
    }
    if let Some(twice) = (who.iter().enumerate()).find(|(i, w)| who[..*i].contains(w)) {
        return Err(wrong(format!("{} is named twice", twice.1)));
    }
    let folder = Folder::open(name, "world party", false)?;
    let (ground, sheets, news) = folder.load()?;
    news.iter().for_each(|line| complain!("{line}"));
    let mut ground = ground.unwrap_or_else(|| Ground {
        seed: sheet::seed(name),
        ..Ground::default()
    });
    for w in who {
        if !sheets.iter().any(|s| s.name == *w) {
            return Err(wrong(format!("Nobody called {w} lives in {name}")));
        }
        if ground.parties.with(w).next().is_some() {
            return Err(wrong(format!("{w} is in a party already")));
        }
    }
    ground
        .parties
        .gather(who.iter().map(|w| w.to_string()).collect());
    folder.save_ground(&ground)?;
    tell!("{} are a party in {name}", who.join(", "));
    Ok(())
}
/// Give a race a team. Teams stay as they are whatever happens to parties.
fn race(name: &str, team: &str, who: &[&str]) -> io::Result<()> {
    let folder = Folder::open(name, "world race", false)?;
    let (ground, sheets, news) = folder.load()?;
    news.iter().for_each(|line| complain!("{line}"));
    let mut ground = ground.unwrap_or_else(|| Ground {
        seed: sheet::seed(name),
        ..Ground::default()
    });
    let lives = |w: &str| w == ground.player || sheets.iter().any(|s| s.name == w);
    if let Some(w) = who.iter().find(|w| !lives(w)) {
        return Err(wrong(format!("Nobody called {w} lives in {name}")));
    }
    let began = ground.clock;
    let race = ground.race.get_or_insert_with(|| Race {
        began,
        ..Race::default()
    });
    race.set(team, who).map_err(wrong)?;
    folder.save_ground(&ground)?;
    tell!("{} are team {team} in {name}", who.join(", "));
    Ok(())
}
/// How the race stands, as the world was saved last.
fn standing(name: &str) -> io::Result<()> {
    let ground = sheet::peek_ground(name)?.unwrap_or_default();
    let race = ground.race.ok_or(wrong(format!("{name} has no race")))?;
    let people = ground.moment.map(|m| m.people).unwrap_or_default();
    let n = Numbers::default();
    let s = race.standing(&n, |who| Some(people.get(who)?.skills()));
    let Standing { top, began, .. } = s;
    tell!(
        "The race in {name} has run for {}. The first team with {top} points wins",
        hours(ground.clock - began)
    );
    if let Some(won) = &s.won {
        tell!("Team {} won it after {}", won.team, hours(won.at - began));
    }
    for t in &s.teams {
        let who = t.team.members.join(", ");
        tell!("{}. {}  {} points  {who}", t.place, t.team.name, t.points);
        for (skill, (level, by)) in Skill::RACE.iter().zip(&t.best) {
            tell!("   {:<13}{level:>3}  {by}", skill.name());
        }
    }
    Ok(())
}
fn hours(seconds: f64) -> String {
    let minutes = (seconds.max(0.) / 60.) as u64;
    format!("{} h {} min", minutes / 60, minutes % 60)
}
/// Puts one item on somebody, or into the pack if something is worn there already.
fn hand(name: &str, who: &str, item: &str) -> io::Result<()> {
    let item = give::item(item).ok_or(wrong(format!(
        "There is no item {item}. assets/items/CATALOG.md lists all of them"
    )))?;
    if ITEMS[usize::from(item)].kind == Kind::Relic {
        let what = ITEMS[usize::from(item)].name;
        if ITEMS[usize::from(item)].id == SEAL {
            return Err(wrong(format!("Only guards have the {what}")));
        }
        return Err(wrong(format!(
            "The {what} comes with the mark of the world: world admin {name} {who}"
        )));
    }
    let folder = Folder::open(name, "world give", false)?;
    let (mut ground, sheets, news) = folder.load()?;
    news.iter().for_each(|line| complain!("{line}"));
    let player = ground.as_ref().is_some_and(|g| g.player == who);
    if !player && !sheets.iter().any(|s| s.name == who) {
        return Err(wrong(format!("Nobody called {who} lives in {name}")));
    }
    let body = (ground.as_mut())
        .and_then(|g| g.moment.as_mut())
        .and_then(|m| m.people.get_mut(who));
    let body = body.ok_or(wrong(format!(
        "{who} has not been in {name} yet. Open that world once, then close it"
    )))?;
    let worn = (body.give(who, item)).ok_or(wrong(format!("The pack of {who} is full")))?;
    if let Some(ground) = &ground {
        folder.save_ground(ground)?;
    }
    let what = ITEMS[usize::from(item)].name;
    let place = if worn {
        "wears it"
    } else {
        "has it in the pack"
    };
    tell!("{what} for {who} in {name}: {who} {place}");
    Ok(())
}
/// Who has the mark of the world.
fn admins(name: &str) -> io::Result<()> {
    let ground = sheet::peek_ground(name)?.unwrap_or_default();
    if ground.admins.is_empty() {
        tell!("Nobody has the mark of {name}");
    }
    for who in &ground.admins {
        tell!("{who} has the mark of {name}");
    }
    Ok(())
}
/// Gives somebody the mark of the world or takes it away. The things that ask for it come and go
/// with it when the world opens.
fn admin(name: &str, who: &str, on: bool) -> io::Result<()> {
    let folder = Folder::open(name, "world admin", false)?;
    let (ground, sheets, news) = folder.load()?;
    news.iter().for_each(|line| complain!("{line}"));
    let mut ground = ground.unwrap_or_else(|| Ground {
        seed: sheet::seed(name),
        ..Ground::default()
    });
    if on && !ground.names(&sheets).any(|n| n == who) {
        return Err(wrong(format!("Nobody called {who} lives in {name}")));
    }
    let changed = if on {
        ground.admins.insert(who.into())
    } else {
        ground.admins.remove(who)
    };
    folder.save_ground(&ground)?;
    let things = RELICS.iter().filter_map(|id| give::item(id));
    let things: Vec<_> = things.map(|i| ITEMS[usize::from(i)].name).collect();
    let things = things.join(" and a ");
    match (on, changed) {
        (true, _) => tell!("{who} has the mark of {name}, and a {things} from the next start on"),
        (false, true) => tell!("{who} has lost the mark of {name}, and with it a {things}"),
        (false, false) => tell!("{who} never had the mark of {name}"),
    }
    Ok(())
}
/// The name of whoever plays at the window.
fn player(name: &str) -> io::Result<()> {
    let ground = sheet::peek_ground(name)?.unwrap_or_default();
    tell!("You are {} in {name}", ground.player);
    Ok(())
}
/// Gives them another one, also in all that the characters remember.
fn call(name: &str, new: &str) -> io::Result<()> {
    let folder = Folder::open(name, "world player", false)?;
    let (ground, mut sheets, news) = folder.load()?;
    news.iter().for_each(|line| complain!("{line}"));
    let mut ground = ground.unwrap_or_else(|| Ground {
        seed: sheet::seed(name),
        ..Ground::default()
    });
    let characters = rename(&mut ground, &mut sheets, new).map_err(wrong)?;
    // The world last: after a crash in between, the same command does the rest.
    sheets.iter().try_for_each(|s| folder.save(s))?;
    folder.save_ground(&ground)?;
    tell!("You are {new} in {name} now. Characters changed: {characters}");
    Ok(())
}
fn list(name: &str) -> io::Result<()> {
    for s in sheet::peek(name)? {
        if s.window {
            tell!("{}  human {}  window", s.name, s.human + 1);
            continue;
        }
        if s.planted {
            tell!("{}  human {}  of the game", s.name, s.human + 1);
            continue;
        }
        let version = (s.script.as_ref())
            .and_then(|s| s.versions.last())
            .map_or("no script".into(), |v| format!("script {}", v.number));
        tell!("{}  human {}  {version}", s.name, s.human + 1);
    }
    Ok(())
}
fn remove(name: &str, who: &str) -> io::Result<()> {
    let folder = Folder::open(name, "world remove", false)?;
    let (ground, sheets, news) = folder.load()?;
    news.iter().for_each(|line| complain!("{line}"));
    // Whoever only came to play has a body here and no file.
    let guest = || {
        let ground = ground.as_ref().filter(|g| g.player != who)?;
        let body = ground.moment.as_ref()?.people.contains_key(who);
        body.then(|| Sheet::new(who, 0, vec![]))
    };
    let sheet = (sheets.into_iter().find(|s| s.name == who))
        .or_else(guest)
        .ok_or(wrong(format!("Nobody called {who} lives in {name}")))?;
    let ground = ground.map(|mut g| {
        g.admins.remove(who);
        g
    });
    let path = folder.remove(sheet, ground)?;
    tell!(
        "{who} left {name}. What it was is kept in {}",
        path.display()
    );
    Ok(())
}
