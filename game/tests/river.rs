//! Saved worlds in the River road: heights, a full house, parties that begin apart, and those who
//! come over from the small field.
#![cfg(feature = "minds")]
use bellward_effects::{
    build::{STOREY, TOWN},
    link::{
        World,
        moment::{Country, Moment},
        places,
        sheet::{Folder, NEWCOMER, Sheet, home, peek},
        world::{PEOPLE, ROOM},
    },
    sim::{
        Body, Numbers, Pad, Server, WORLD, foot,
        start::{START, goods},
        teleport::CIRCLES,
    },
};
use glam::Vec2;
use serde_json::{Value, json};
use std::{collections::BTreeMap, process::Command, time::Instant};

/// The data folder belongs to a process, so a test runs again in one of its own.
fn apart(name: &str) -> bool {
    if std::env::var_os("RIVER_APART").is_some() {
        return true;
    }
    let data = format!("/tmp/opencode/bellward-river-{}-{name}", std::process::id());
    std::fs::create_dir_all(&data).unwrap();
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("RIVER_APART", "1")
        .env("XDG_DATA_HOME", &data)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&data).unwrap();
    print!("{}", String::from_utf8_lossy(&out.stdout));
    let wrong = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{wrong}");
    false
}
/// Whether it went well, and all that it said.
fn world(args: &str) -> (bool, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_world"));
    let out = c.args(args.split(' ')).output().unwrap();
    let said = [out.stdout, out.stderr].concat();
    (out.status.success(), String::from_utf8(said).unwrap())
}
fn good(args: &str) {
    let (went, said) = world(args);
    assert!(went, "{args}: {said}");
}
fn open(player: bool) -> (World, Server) {
    World::open("yard", "test", 0, player).unwrap()
}

#[test]
fn close_keeps_unchanged_files_and_reports_a_failed_flush() {
    if !apart("close_keeps_unchanged_files_and_reports_a_failed_flush") {
        return;
    }
    good("add yard world");
    let dir = home().unwrap().join("yard");
    let stamps = || {
        ["character", "diary", "script"].map(|part| {
            let path = dir.join(format!("world.{part}.json"));
            path.metadata().unwrap().modified().unwrap()
        })
    };
    let (w, s) = open(false);
    w.try_close(&s).unwrap();
    let first = stamps();
    let (w, s) = open(false);
    w.try_close(&s).unwrap();
    assert_eq!(stamps(), first);
    let (mut w, mut s) = open(false);
    play(&mut w, &mut s, 3, |_| {});
    std::fs::create_dir(dir.join("world.json.new")).unwrap();
    assert!(w.try_close(&s).is_err());
    assert!(Folder::open("yard", "test", false).is_ok());
}

fn play(w: &mut World, s: &mut Server, ticks: u32, mut turn: impl FnMut(&mut [Pad])) {
    for _ in 0..ticks {
        let mut pads = w.before(s);
        turn(&mut pads);
        s.play_step(pads);
        w.after(s);
    }
}
fn moment(s: &Server) -> Value {
    let m = Moment::of(s.snapshot(), &Default::default(), &Default::default());
    serde_json::to_value(m).unwrap()
}
/// The same but for the last digit of a number.
fn same(path: &str, a: &Value, b: &Value) {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            assert!(x.keys().eq(y.keys()), "{path}: {a} and {b}");
            (x.iter()).for_each(|(k, v)| same(&format!("{path}/{k}"), v, &y[k]));
        }
        (Value::Array(x), Value::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{path}");
            let all = x.iter().zip(y).enumerate();
            all.for_each(|(i, (v, w))| same(&format!("{path}/{i}"), v, w));
        }
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            assert!((x - y).abs() < 1e-3, "{path}: {x} and {y}");
        }
        _ => assert_eq!(a, b, "{path}"),
    }
}
/// A place on the upper floor of the inn.
fn upstairs(n: usize) -> Vec2 {
    let inn = TOWN.iter().find(|p| p.label == "inn").unwrap();
    let grid = (0..40_000).map(|i| Vec2::new((i % 200) as f32, (i / 200) as f32) * 0.2 - 20.);
    let free = |p: &Vec2| {
        inn.inside(*p, 1)
            && WORLD.room(*p, STOREY)
            && (WORLD.stand(*p, STOREY) - STOREY).abs() < 0.1
    };
    let mut free = grid.map(|p| inn.middle() + p).filter(free);
    let first = free.next().unwrap();
    if n == 0 {
        first
    } else {
        free.find(|p| p.distance(first) > 2.).unwrap()
    }
}

#[test]
fn a_full_house_is_found_again_as_it_was_left() {
    if !apart("a_full_house_is_found_again_as_it_was_left") {
        return;
    }
    let names = "Ash Birk Cole Dorn Esk Finn Gale Holt Ives Jory Kell Lark Moss Nim Orla";
    names
        .split(' ')
        .for_each(|n| good(&format!("add yard {n}")));

    let (mut w, mut s) = open(true);
    let people = |s: &Server| {
        let all = &s.snapshot().play.as_ref().unwrap().fighters;
        all.iter().filter(|f| f.beast.is_none()).count()
    };
    assert_eq!(people(&s), 16);
    let all = &s.snapshot().actors[..16];
    assert_eq!(all[0].at, START);
    for (i, a) in all.iter().enumerate() {
        assert!(a.at.distance(START) < 12., "{}", a.at);
        assert!(all[..i].iter().all(|b| a.at.distance(b.at) > 1.), "{i}");
    }
    let (up, lies) = (upstairs(0), upstairs(1));
    let tree = (16..s.snapshot().actors.len())
        .find(|&i| s.snapshot().actors[i].kind == Body::Post)
        .unwrap();
    {
        let (actors, play) = s.stage();
        (actors[3].at, actors[3].lift) = (up, STOREY);
        actors[tree].hp = 0.;
        let mut thing = play.items[0].clone();
        (thing.at, thing.lift) = (lies, STOREY);
        play.items.push(thing);
        // One stays with a body upstairs, one gives up.
        (actors[4].at, actors[4].lift) = (lies, STOREY);
        (actors[4].hp, actors[5].hp) = (0., 0.);
    }
    play(&mut w, &mut s, 20, |_| {});
    play(&mut w, &mut s, 130, |pads| pads[5].hold = true);
    play(&mut w, &mut s, 400, |pads| pads[5].movement = Vec2::Y);
    let before = moment(&s);
    let mut opened = 0.;
    for _ in 0..2 {
        w.close(&s);
        let began = Instant::now();
        (w, s) = open(true);
        opened = began.elapsed().as_secs_f32();
        assert!(w.news.is_empty(), "{:?}", w.news);
        assert_eq!(people(&s), 16);
        same("moment", &before, &moment(&s));
    }
    let p = s.snapshot().play.as_ref().unwrap();
    let actors = &s.snapshot().actors;
    assert!((actors[3].lift - STOREY).abs() < 0.1 && actors[tree].hp == 0.);
    assert!(actors[3].at.distance(up) < 0.3);
    assert!(p.items.iter().any(|l| l.at == lies && l.lift == STOREY));
    let ghost = |id: usize| p.fighters[id].ghost.as_ref().unwrap();
    assert!(ghost(4).bound && ghost(4).me.lift > STOREY - 0.1);
    assert!(actors[4].lift > STOREY - 0.1);
    assert!(!ghost(5).bound && ghost(5).me.at.distance(START) > 3.);
    assert_eq!((p.graves.len(), p.graves[0].owner), (1, 5));
    // Only what was touched is written.
    assert_eq!(before["rooted"].as_array().unwrap().len(), 1);
    let size = before.to_string().len();
    let began = Instant::now();
    for _ in 0..200 {
        std::hint::black_box(Moment::of(
            s.snapshot(),
            &Default::default(),
            &Default::default(),
        ));
    }
    let took = began.elapsed().as_secs_f64() * 1e6 / 200.;
    println!("{size} bytes, copied in {took:.0} us, opened in {opened:.2} s");
    assert!(took < 2000.);
    play(&mut w, &mut s, 60, |_| {});
}

/// The player takes one place. Whoever has no room is named and finds everything again on return.
#[test]
fn whoever_has_no_room_in_the_window_loses_nothing() {
    if !apart("whoever_has_no_room_in_the_window_loses_nothing") {
        return;
    }
    let names: Vec<_> = (0..=PEOPLE).map(|i| format!("P{i:03}")).collect();
    let folder = Folder::open("yard", "test", true).unwrap();
    for name in &names {
        folder.save(&Sheet::new(name, 0, vec![])).unwrap();
    }
    drop(folder);
    let last = names.last().unwrap();
    let run = || World::open_to("yard", "test", 0, false, Some(ROOM)).unwrap();
    let body = |s: &Server| moment(s)["people"][last].clone();
    let path = home().unwrap().join(format!("yard/{last}.character.json"));

    let (mut w, mut s) = run();
    assert!(w.news.is_empty(), "{:?}", w.news);
    s.stage().0[PEOPLE].hp = 41.;
    play(&mut w, &mut s, 60, |_| {});
    let before = body(&s);
    assert!(before["health"].as_f64().unwrap() < 60., "{before}");
    w.close(&s);
    let sheet = std::fs::read(&path).unwrap();

    let (mut w, mut s) = open(true);
    let told = format!("{last} has no room: a world holds {PEOPLE}");
    assert_eq!(w.characters().count(), 999);
    assert_eq!(w.news, [told]);
    assert!(body(&s).is_null());
    // Long enough for the world file to be written while it runs.
    play(&mut w, &mut s, 700, |_| {});
    w.close(&s);
    assert!(std::fs::read(&path).unwrap() == sheet);

    let (w, s) = run();
    assert!(w.news.is_empty(), "{:?}", w.news);
    same("body", &before, &body(&s));
}

#[test]
fn three_parties_begin_at_three_places() {
    if !apart("three_parties_begin_at_three_places") {
        return;
    }
    let parties = [
        ("Ash Birk Cole Dorn", "the inn"),
        ("Esk Finn Gale Holt", "the first dock"),
        ("Ives Jory Kell Lark", "the mine"),
    ];
    for (who, at) in parties {
        let at = places::find(at).unwrap().at;
        for n in who.split(' ') {
            good(&format!("add yard {n} --at {:.1},{:.1}", at.x, at.y));
        }
        good(&format!("party yard {who}"));
    }
    for bad in [
        "add yard Moss --at 500,0",
        "add yard Moss --at here",
        "add yard Moss --at NaN,1",
        "party yard Ash Esk",
        "party yard Nobody Ash",
        "party yard Ash",
        "party yard Ash Ash",
        "party nowhere Ash Birk",
    ] {
        let (went, said) = world(bad);
        assert!(!went && said.lines().count() == 1, "{bad}: {said}");
    }
    assert_eq!(peek("yard").unwrap().len(), 12);
    let (w, s) = open(true);
    let play = s.snapshot().play.as_ref().unwrap();
    let at = |n: &str| {
        let id = play.fighters.iter().position(|f| f.name == n).unwrap();
        s.snapshot().actors[id].at
    };
    assert_eq!(at(NEWCOMER), START);
    for (who, place) in parties {
        let place = places::find(place).unwrap().at;
        for n in who.split(' ') {
            assert!(at(n).distance(place) < 8., "{n} {}", at(n));
        }
    }
    let (went, said) = world("party yard Ash Esk");
    assert!(!went && said.contains("held by process"), "{said}");
    w.close(&s);
    let ground = Folder::open("yard", "test", false).unwrap().load().unwrap();
    let ground = ground.0.unwrap();
    for (who, _) in parties {
        let who: Vec<_> = who.split(' ').collect();
        assert_eq!(ground.parties.with(who[0]).collect::<Vec<_>>(), who[1..]);
    }
}

#[test]
fn a_file_of_the_third_form_comes_over_to_the_river_road() {
    if !apart("a_file_of_the_third_form_comes_over_to_the_river_road") {
        return;
    }
    // Made by the game of the small field: Birk lies in a grave, Cole is a ghost beside its body,
    // a tree is down and a cap lies about.
    let files: BTreeMap<String, Value> =
        serde_json::from_str(include_str!("data/form-3.json")).unwrap();
    let folder = home().unwrap().join("yard");
    std::fs::create_dir_all(&folder).unwrap();
    for (name, text) in &files {
        assert_eq!(text["form"], 3);
        std::fs::write(folder.join(name), text.to_string()).unwrap();
    }
    let old = &files["world.json"]["moment"]["people"];
    let news = |name: &str| {
        let sheet = peek("yard").unwrap().into_iter().find(|s| s.name == name);
        let diary = serde_json::to_value(sheet.unwrap().diary).unwrap();
        diary
            .to_string()
            .matches("You are in another land now")
            .count()
    };
    for round in 0..3 {
        // The player comes later.
        let (mut w, mut s) = open(round == 2);
        assert!(w.news.is_empty(), "{:?}", w.news);
        let now = moment(&s);
        if round == 0 {
            for n in ["Ash", "Birk", "Cole"] {
                let (was, is) = (&old[n], &now["people"][n]);
                same(n, &was["worn"], &is["worn"]);
                same(n, &was["pack"], &is["pack"]);
                assert_eq!((&is["health"], &is["ghost"]), (&100.0.into(), &Value::Null));
            }
            assert!(now["rooted"].as_array().unwrap().is_empty());
            assert_eq!(
                now["things"].as_array().unwrap().len(),
                goods(&Numbers::default()).len()
            );
            let play = s.snapshot().play.as_ref().unwrap();
            assert!(play.graves.is_empty());
            let all = &s.snapshot().actors[..3];
            assert!(all.iter().all(|a| a.at.distance(START) < 5.));
        }
        play(&mut w, &mut s, 90, |_| {});
        w.close(&s);
        for n in ["Ash", "Birk", "Cole"] {
            assert_eq!(news(n), 1, "{n} after {round}");
        }
    }
    let ash = peek("yard").unwrap().into_iter().find(|s| s.name == "Ash");
    let ash: Sheet = ash.unwrap();
    assert_eq!((ash.form, ash.country), (5, Country::RiverRoad));
    assert_eq!(ash.notes.text, "Birk is kind. The pond is north.");
    assert_eq!(ash.friends.all(), ["Birk", "player"]);
    let script = ash.script.unwrap();
    assert_eq!(script.state["days"], 7);
    let ground = Folder::open("yard", "test", false).unwrap().load().unwrap();
    assert!(ground.0.unwrap().parties.together("Ash", "Cole"));
    assert!(foot::walkable(START));
}

/// Made by the game before there were teleport circles. By hand it got a felled tree and a cap where
/// the circle of the Castle stands now, and another hurt tree. Birk stood in one of the stones.
#[test]
fn a_file_of_the_fourth_form_opens_without_loss_and_learns_circles() {
    if !apart("a_file_of_the_fourth_form_opens_without_loss_and_learns_circles") {
        return;
    }
    let files: BTreeMap<String, Value> =
        serde_json::from_str(include_str!("data/form-4.json")).unwrap();
    let folder = home().unwrap().join("yard");
    std::fs::create_dir_all(&folder).unwrap();
    for (name, text) in &files {
        assert_eq!(text["form"], 4);
        std::fs::write(folder.join(name), text.to_string()).unwrap();
    }
    let old = &files["world.json"]["moment"];
    let castle = CIRCLES[0].at;
    let (mut w, mut s) = open(false);
    assert!(w.news.is_empty(), "{:?}", w.news);
    let now = moment(&s);
    for n in ["Ash", "Birk", "Cole"] {
        let (was, is) = (&old["people"][n], &now["people"][n]);
        assert!(is.get("circles").is_none(), "{n} knows a circle");
        for part in ["worn", "pack", "belt", "health", "stamina"] {
            same(&format!("{n}/{part}"), &was[part], &is[part]);
        }
        if n != "Birk" {
            same(n, &was["at"], &is["at"]);
        }
    }
    let things = |m: &Value| m["things"].as_array().unwrap().clone();
    assert_eq!(things(old).len(), things(&now).len());
    for (was, is) in things(old).iter().zip(things(&now)) {
        for part in ["id", "at", "height"] {
            same(part, &was[part], &is[part]);
        }
    }
    // The tree in the circle is forgotten, the other one is as it was.
    let trees = now["rooted"].as_array().unwrap();
    assert_eq!(trees.len(), 1);
    same("tree", &old["rooted"][1]["at"], &trees[0]["at"]);
    assert_eq!(trees[0]["health"], 50.);
    // Birk is beside the stone.
    let id = |s: &Server, name: &str| {
        let fighters = &s.snapshot().play.as_ref().unwrap().fighters;
        fighters.iter().position(|f| f.name == name).unwrap()
    };
    let birk = s.snapshot().actors[id(&s, "Birk")];
    assert!(WORLD.room(birk.at, birk.lift) && birk.at.distance(castle) < 4.5);

    // Ash goes into the circle of the Castle, then of the Abbey.
    let ash = id(&s, "Ash");
    for c in [castle, CIRCLES[4].at] {
        s.stage().0[ash].at = c;
        play(&mut w, &mut s, 5, |_| {});
    }
    // A later game knows more circles. This one keeps their names.
    w.close(&s);
    let file = folder.join("world.json");
    let text = std::fs::read_to_string(&file).unwrap();
    let mut world: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(world["form"], 5);
    let known = world["moment"]["people"]["Ash"]["circles"]
        .as_array_mut()
        .unwrap();
    assert_eq!(*known, ["Castle", "Abbey"]);
    known.insert(1, "Swamp".into());
    known.push("Far harbour".into());
    std::fs::write(&file, world.to_string()).unwrap();
    // It goes on knowing them, whoever plays, and beyond its death.
    for round in 0..3 {
        let (mut w, mut s) = open(round == 1);
        assert_eq!(
            w.notices
                .iter()
                .filter(|t| t.contains("A raven brings word"))
                .count(),
            usize::from(round == 1)
        );
        let ash = id(&s, "Ash");
        if round == 2 {
            s.stage().0[ash].hp = 0.;
        }
        play(&mut w, &mut s, 30, |_| {});
        let f = &s.snapshot().play.as_ref().unwrap().fighters[ash];
        let swamp = CIRCLES.iter().position(|c| c.name == "Swamp").unwrap();
        assert_eq!(f.circles, 0b10001 | (1 << swamp));
        assert_eq!(f.ghost.is_some(), round == 2);
        let now = moment(&s);
        assert_eq!(
            now["people"]["Ash"]["circles"],
            json!(["Castle", "Abbey", "Swamp"])
        );
        assert!(now["people"]["Cole"].get("circles").is_none());
        w.close(&s);
        let text = std::fs::read_to_string(&file).unwrap();
        let world: Value = serde_json::from_str(&text).unwrap();
        let known = &world["moment"]["people"]["Ash"]["circles"];
        assert_eq!(*known, json!(["Castle", "Abbey", "Swamp", "Far harbour"]));
    }
    for sheet in peek("yard").unwrap() {
        let diary = serde_json::to_string(&sheet.diary).unwrap();
        assert_eq!(
            diary.matches("A raven brings word").count(),
            1,
            "{}",
            sheet.name
        );
    }
    let (w, s) = open(true);
    assert!(w.notices.is_empty());
    w.close(&s);
}
