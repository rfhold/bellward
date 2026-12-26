//! Speech, giving things and the race in a saved world.
#![cfg(feature = "minds")]
use bellward_effects::{
    bots::{To, meets},
    link::{
        World,
        race::Race,
        sheet::{Folder, Ground, NEWCOMER, PLAYER, Sheet},
    },
    sim::{Numbers, Pad, Play, Server, Skill, items, play::Action},
};
use bellward_gate::{Entry, Kind};
use bellward_mind::{Draft, Mind};
use glam::{Vec2, vec2};
use serde_json::json;
use std::{process::Command, sync::Arc};

/// The data folder belongs to a process, so a test runs again in one of its own.
fn apart(name: &str) -> bool {
    if std::env::var_os("TALK_APART").is_some() {
        return true;
    }
    let data = format!("/tmp/opencode/bellward-talk-{}-{name}", std::process::id());
    std::fs::create_dir_all(&data).unwrap();
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env("TALK_APART", "1")
        .env("XDG_DATA_HOME", &data)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&data).unwrap();
    print!("{}", String::from_utf8_lossy(&out.stdout));
    let wrong = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{wrong}");
    false
}
const IDLE: &str = "while true do wait(1) end";
fn found(people: &[(&str, &str, Vec2)], party: &[&str]) {
    let folder = Folder::open("yard", "test", true).unwrap();
    for (i, (name, text, at)) in people.iter().enumerate() {
        let kit = ["A03", "G02", "X04"].map(String::from);
        let mut sheet = Sheet::new(name, 0, kit.to_vec());
        let mut mind = Mind::new(i as u64);
        mind.change(Draft::new(text).unwrap(), "", 0.);
        sheet.script = Some(mind.save(0.));
        sheet.start = Some(*at);
        folder.save(&sheet).unwrap();
    }
    let mut ground = Ground::default();
    let party = party.iter().map(|n| n.to_string()).collect();
    ground.parties.gather(party);
    folder.save_ground(&ground).unwrap();
}
fn open(player: bool) -> (World, Server) {
    World::open("yard", "test", 0, player).unwrap()
}
fn run(w: &mut World, s: &mut Server, seconds: f32) {
    for _ in 0..(seconds * 60.) as u32 {
        let mut pads = w.before(s);
        pads.resize(
            s.snapshot().play.as_ref().unwrap().fighters.len(),
            Pad::default(),
        );
        s.play_step(pads);
        w.after(s);
    }
}
fn load() -> (Ground, Vec<Sheet>) {
    let folder = Folder::open("yard", "test", false).unwrap();
    let (ground, sheets, news) = folder.load().unwrap();
    assert!(news.is_empty(), "{news:?}");
    (ground.unwrap(), sheets)
}
fn told(sheets: &[Sheet], who: &str) -> Vec<Arc<Entry>> {
    let sheet = sheets.iter().find(|s| s.name == who).unwrap();
    let diary = sheet.diary.as_ref();
    diary.map_or(vec![], |d| d.entries.iter().cloned().collect())
}
fn play(s: &Server) -> &Play {
    s.snapshot().play.as_ref().unwrap()
}

#[test]
fn the_owner_remembers_no_words_spoken_or_heard_while_led() {
    if !apart("the_owner_remembers_no_words_spoken_or_heard_while_led") {
        return;
    }
    let village = vec2(37.4, -5.6);
    let mine = vec2(-123., 8.);
    found(
        &[
            ("Ash", IDLE, village),
            ("Birk", IDLE, village + Vec2::X * 2.),
            ("Cole", IDLE, mine),
        ],
        &["Ash", "Birk"],
    );
    let (mut w, mut s) = open(true);
    run(&mut w, &mut s, 1.);
    let id = |name: &str| 1 + w.characters().position(|c| c == name).unwrap();
    let (ash, birk, cole) = (id("Ash"), id("Birk"), id("Cole"));
    s.stage().0[0].at = s.snapshot().actors[cole].at + Vec2::X * 2.;
    assert!(s.stage().1.mark(0, true));
    let press = |w: &mut World, s: &mut Server| {
        let mut pads = w.before(s);
        pads[0].pick = Some(items::Pick::Possess(Some(ash)));
        s.play_step(pads);
        w.after(s);
    };
    press(&mut w, &mut s);
    assert_eq!(s.snapshot().leads(0), ash);
    assert!(w.bots.view(ash, s.snapshot()).is_none());
    let near =
        |w: &mut World, who, words| w.bots.speak(s.snapshot(), who, words, To::Near).unwrap();
    assert!(near(&mut w, cole, "far away").is_empty());
    assert_eq!(near(&mut w, ash, "Birk, listen"), [birk]);
    assert!(w.bots.spoken.back().unwrap().includes(0));
    assert_eq!(near(&mut w, birk, "Ash, what happened?"), [ash]);
    assert_eq!(w.bots.spoken.back().unwrap().heard, [0]);
    assert_eq!(
        w.bots
            .speak(s.snapshot(), birk, "to the party", To::Party(None))
            .unwrap(),
        [ash]
    );
    assert_eq!(w.bots.spoken.back().unwrap().heard, [0]);
    run(&mut w, &mut s, 1.);
    press(&mut w, &mut s);
    assert_eq!(s.snapshot().leads(0), 0);
    run(&mut w, &mut s, 1.);
    assert!(w.bots.view(ash, s.snapshot()).is_some());
    w.bots
        .speak(s.snapshot(), birk, "Ash, welcome back", To::Near)
        .unwrap();
    run(&mut w, &mut s, 1.);
    w.close(&s);
    let (_, sheets) = load();
    let diary = told(&sheets, "Ash");
    assert!(
        diary
            .iter()
            .any(|e| e.what.text.contains("remember nothing"))
    );
    let words: Vec<_> = diary
        .iter()
        .filter(|e| matches!(e.what.kind, Kind::Said | Kind::Heard | Kind::SpokenTo))
        .map(|e| e.what.text.as_str())
        .collect();
    assert_eq!(words, ["Ash, welcome back"]);
    assert!(
        told(&sheets, "Birk")
            .iter()
            .any(|e| e.what.text == "Birk, listen")
    );
}

#[test]
fn even_the_blow_that_ends_a_trance_is_forgotten() {
    if !apart("even_the_blow_that_ends_a_trance_is_forgotten") {
        return;
    }
    let at = vec2(37.4, -5.6);
    found(&[("Ash", IDLE, at), ("Birk", IDLE, at + Vec2::X * 2.)], &[]);
    let (mut w, mut s) = open(true);
    run(&mut w, &mut s, 1.);
    let ash = 1 + w.characters().position(|c| c == "Ash").unwrap();
    let birk = 1 + w.characters().position(|c| c == "Birk").unwrap();
    assert!(s.stage().1.mark(0, true));
    let mut pads = w.before(&s);
    pads[0].pick = Some(items::Pick::Possess(Some(ash)));
    s.play_step(pads);
    w.after(&mut s);
    assert_eq!(s.snapshot().leads(0), ash);
    let pads = w.before(&s);
    s.stage().0[ash].hp = 0.;
    s.play_step(pads);
    assert_eq!(s.snapshot().leads(0), 0);
    let play = s.stage().1;
    play.fighters[ash]
        .events
        .push(bellward_effects::sim::Event::Level(Skill::Mining, 17));
    play.touches.push(bellward_effects::sim::Touch {
        id: ash,
        by: birk,
        with: Action::Sword,
        amount: 50.,
    });
    w.after(&mut s);
    assert!(w.bots.view(ash, s.snapshot()).is_none());
    run(&mut w, &mut s, 2.);
    w.close(&s);
    let diary = told(&load().1, "Ash");
    assert_eq!(
        diary
            .iter()
            .filter(|e| e.what.text.contains("remember nothing"))
            .count(),
        1
    );
    for e in diary {
        assert!(
            !matches!(e.what.kind, Kind::Died | Kind::Hurt | Kind::Learned),
            "{e:?}"
        );
    }
}

#[test]
fn whom_a_text_wakes() {
    if !apart("whom_a_text_wakes") {
        return;
    }
    let start = vec2(37.4, -5.6);
    found(
        &[
            ("Ash", IDLE, start),
            ("Birk", IDLE, start + Vec2::X * 2.),
            ("Cole", IDLE, vec2(-123., 8.)),
            ("Tarn", IDLE, start + Vec2::Y * 2.),
        ],
        &[NEWCOMER, "Ash", "Cole"],
    );
    let (mut w, mut s) = open(true);
    run(&mut w, &mut s, 1.);
    let id = |w: &World, n: &str| 1 + w.characters().position(|c| c == n).unwrap();
    // Birk stands nearest to the player.
    let place = s.snapshot().actors[id(&w, "Birk")].at;
    s.stage().0[0].at = place + Vec2::X * 0.9;
    let say = |w: &mut World, s: &mut Server, by: usize, text: &str, party: bool| {
        let to = if party { To::Party(None) } else { To::Near };
        w.bots.speak(s.snapshot(), by, text, to).unwrap();
        run(w, s, 2.2);
    };
    let (ash, cole) = (id(&w, "Ash"), id(&w, "Cole"));
    say(&mut w, &mut s, ash, "nobody in particular", false);
    say(&mut w, &mut s, ash, "you there, tarn", false);
    say(&mut w, &mut s, ash, "to all of us", true);
    say(&mut w, &mut s, ash, "Cole, help", true);
    say(&mut w, &mut s, 0, "is somebody here", false);
    say(&mut w, &mut s, 0, "where are you all", true);
    say(&mut w, &mut s, 0, "Cole, come home", true);
    say(&mut w, &mut s, cole, "alone in the mine", false);
    w.close(&s);
    let (_, sheets) = load();
    let words = |who: &str| -> Vec<(String, Kind, bool)> {
        (told(&sheets, who).iter())
            .filter(|e| e.what.by.is_some() && e.what.party.is_some())
            .map(|e| {
                assert_eq!(e.what.wakes, e.what.kind == Kind::SpokenTo);
                (e.what.text.clone(), e.what.kind, e.what.party.unwrap())
            })
            .collect()
    };
    let (yes, no) = (Kind::SpokenTo, Kind::Heard);
    let line = |text: &str, kind, party| (text.to_string(), kind, party);
    assert_eq!(
        words("Ash"),
        [
            line("is somebody here", no, false),
            line("where are you all", yes, true),
            line("Cole, come home", no, true),
        ]
    );
    assert_eq!(
        words("Birk"),
        [
            line("nobody in particular", no, false),
            line("you there, tarn", no, false),
            line("is somebody here", yes, false),
        ]
    );
    assert_eq!(
        words("Cole"),
        [
            line("to all of us", no, true),
            line("Cole, help", yes, true),
            line("where are you all", no, true),
            line("Cole, come home", yes, true),
        ]
    );
    assert_eq!(
        words("Tarn"),
        [
            line("nobody in particular", no, false),
            line("you there, tarn", yes, false),
            line("is somebody here", no, false),
        ]
    );
    let mine = told(&sheets, "Ash")
        .iter()
        .filter(|e| e.what.kind == Kind::Said)
        .count();
    assert_eq!(mine, 4);
}

/// Without the name of whoever asked, but only once for each question.
#[test]
fn an_answer_wakes_whoever_asked() {
    if !apart("an_answer_wakes_whoever_asked") {
        return;
    }
    let start = vec2(37.4, -5.6);
    found(
        &[
            ("Ash", IDLE, start),
            ("Birk", IDLE, start + Vec2::X * 2.),
            ("Cole", IDLE, vec2(-123., 8.)),
            ("Tarn", IDLE, start + Vec2::Y * 2.),
        ],
        &["Ash", "Birk", "Cole"],
    );
    let (mut w, mut s) = open(false);
    run(&mut w, &mut s, 1.);
    let id = |w: &World, n: &str| {
        let all = &s.snapshot().play.as_ref().unwrap().fighters;
        assert!(w.characters().any(|c| c == n));
        all.iter().position(|f| f.name == n).unwrap()
    };
    let (ash, birk, cole, tarn) = (
        id(&w, "Ash"),
        id(&w, "Birk"),
        id(&w, "Cole"),
        id(&w, "Tarn"),
    );
    let mut say = |by: usize, text: &str, party: bool| {
        let to = if party { To::Party(None) } else { To::Near };
        w.bots.speak(s.snapshot(), by, text, to).unwrap();
        run(&mut w, &mut s, 2.2);
    };
    say(ash, "Cole, Birk, shall we go?", true);
    say(cole, "sounds good to me", true);
    say(cole, "it rains here", true);
    say(cole, "and it is cold", true);
    say(birk, "fine by me", true);
    say(ash, "thanks, Cole", true);
    say(cole, "any time", true);
    say(ash, "tarn, got any rope?", false);
    say(tarn, "two of them", false);
    say(tarn, "and a hat", false);
    say(tarn, "a green one", false);
    w.close(&s);
    let (_, sheets) = load();
    let words = |who: &str| -> Vec<(String, bool)> {
        (told(&sheets, who).iter())
            .filter(|e| matches!(e.what.kind, Kind::SpokenTo | Kind::Heard))
            .map(|e| (e.what.text.clone(), e.what.kind == Kind::SpokenTo))
            .collect()
    };
    let line = |text: &str, wakes| (text.to_string(), wakes);
    assert_eq!(
        words("Ash"),
        [
            line("sounds good to me", true),
            // The first word is often only that they will have a look.
            line("it rains here", true),
            line("and it is cold", false),
            line("fine by me", true),
            line("any time", false),
            line("two of them", true),
            line("and a hat", true),
            line("a green one", false),
        ]
    );
    // Whoever did not ask is not woken by an answer.
    assert_eq!(
        words("Birk"),
        [
            line("Cole, Birk, shall we go?", true),
            line("sounds good to me", false),
            line("it rains here", false),
            line("and it is cold", false),
            line("thanks, Cole", false),
            line("any time", false),
            line("tarn, got any rope?", false),
            line("two of them", false),
            line("and a hat", false),
            line("a green one", false),
        ]
    );
}

/// Without a name in it. A question back wakes only whoever asked, so that no two wake all for ever.
#[test]
fn a_question_to_the_party_wakes_all_of_it() {
    if !apart("a_question_to_the_party_wakes_all_of_it") {
        return;
    }
    let start = vec2(37.4, -5.6);
    found(
        &[
            ("Ash", IDLE, start),
            ("Birk", IDLE, start + Vec2::X * 2.),
            ("Cole", IDLE, vec2(-123., 8.)),
            ("Tarn", IDLE, start + Vec2::Y * 2.),
        ],
        &["Ash", "Birk", "Cole"],
    );
    let (mut w, mut s) = open(false);
    run(&mut w, &mut s, 1.);
    let mut say = |by: &str, text: &str| {
        let by = (play(&s).fighters.iter().position(|f| f.name == by)).unwrap();
        w.bots
            .speak(s.snapshot(), by, text, To::Party(None))
            .unwrap();
        run(&mut w, &mut s, 2.2);
    };
    say("Ash", "the road is clear");
    say("Ash", "shall we go?");
    say("Cole", "sure, right now?");
    say("Birk", "fine by me");
    say("Ash", "yes, now");
    say("Birk", "has anybody seen Tarn?");
    w.close(&s);
    let (_, sheets) = load();
    let woken = |who: &str| -> Vec<String> {
        (told(&sheets, who).iter())
            .filter(|e| e.what.kind == Kind::SpokenTo)
            .map(|e| e.what.text.clone())
            .collect()
    };
    let seen = "has anybody seen Tarn?";
    assert_eq!(woken("Ash"), ["sure, right now?", "fine by me", seen]);
    assert_eq!(woken("Birk"), ["shall we go?"]);
    assert_eq!(woken("Cole"), ["shall we go?", "yes, now", seen]);
    assert!(woken("Tarn").is_empty());
}
#[test]
fn whoever_is_spoken_to_stays_for_the_talk() {
    if !apart("whoever_is_spoken_to_stays_for_the_talk") {
        return;
    }
    let start = vec2(37.4, -5.6);
    let roams = "local x, y = me.at.x, me.at.y\nwhile true do\n  \
        go_to(place(x, y - 4), { within = 6 })\n  go_to(place(x, y), { within = 6 })\nend";
    found(
        &[("Ash", roams, start), ("Birk", IDLE, start + Vec2::X * 2.)],
        &[],
    );
    let (mut w, mut s) = open(true);
    run(&mut w, &mut s, 1.);
    let id = |w: &World, n: &str| 1 + w.characters().position(|c| c == n).unwrap();
    let (ash, birk) = (id(&w, "Ash"), id(&w, "Birk"));
    let place = s.snapshot().actors[birk].at;
    s.stage().0[0].at = place + Vec2::X * 0.9;
    // Metres that Ash gets away from where it is now.
    let far = |w: &mut World, s: &mut Server, seconds: f32| {
        let from = s.snapshot().actors[ash].at;
        let mut far = 0_f32;
        for _ in 0..(seconds * 4.) as u32 {
            run(w, s, 0.25);
            far = far.max(s.snapshot().actors[ash].at.distance(from));
        }
        far
    };
    let say = |w: &mut World, s: &mut Server, by: usize, text: &str| {
        w.bots.speak(s.snapshot(), by, text, To::Near).unwrap();
    };
    assert!(far(&mut w, &mut s, 4.) > 1.);
    say(&mut w, &mut s, 0, "Ash, what are you up to");
    run(&mut w, &mut s, 1.5);
    assert!(far(&mut w, &mut s, 10.) < 0.1);
    // Birk stands nearer, but the talk is with Ash.
    say(&mut w, &mut s, 0, "and then");
    assert!(far(&mut w, &mut s, 15.) < 0.1);
    say(&mut w, &mut s, ash, "I walk to and fro");
    assert!(far(&mut w, &mut s, 18.) < 0.1);
    assert!(far(&mut w, &mut s, 8.) > 1.);
    w.close(&s);
    let (_, sheets) = load();
    let words = |who: &str, kind: Kind| -> Vec<String> {
        let all = told(&sheets, who);
        let all = all.iter().filter(|e| e.what.kind == kind);
        all.map(|e| e.what.text.clone()).collect()
    };
    let both = ["Ash, what are you up to", "and then"];
    assert_eq!(words("Ash", Kind::SpokenTo), both);
    assert!(words("Birk", Kind::SpokenTo).is_empty());
}
/// Also with those who are not in its party.
#[test]
fn a_ghost_talks_with_the_living() {
    if !apart("a_ghost_talks_with_the_living") {
        return;
    }
    let start = vec2(37.4, -5.6);
    let roams = "local x, y = me.at.x, me.at.y\nwhile true do\n  \
        go_to(place(x, y - 4), { within = 6 })\n  go_to(place(x, y), { within = 6 })\nend";
    found(&[("Ash", roams, start)], &[]);
    let (mut w, mut s) = open(true);
    run(&mut w, &mut s, 1.);
    let ash = 1;
    s.stage().0[0].at = s.snapshot().actors[ash].at + Vec2::X * 2.;
    s.stage().0[0].hp = 0.;
    let far = |w: &mut World, s: &mut Server, seconds: f32| {
        let from = s.snapshot().actors[ash].at;
        let mut far = 0_f32;
        for _ in 0..(seconds * 4.) as u32 {
            run(w, s, 0.25);
            far = far.max(s.snapshot().actors[ash].at.distance(from));
        }
        far
    };
    assert!(far(&mut w, &mut s, 4.) > 1.);
    assert!(play(&s).fighters[0].ghost.is_some());
    let heard = w.bots.speak(s.snapshot(), 0, "what was that for", To::Near);
    assert_eq!(heard, Ok(vec![ash]));
    run(&mut w, &mut s, 1.5);
    // Ash stays for the talk, though the body beside it is dead.
    assert!(far(&mut w, &mut s, 10.) < 0.1);
    let heard = w
        .bots
        .speak(s.snapshot(), ash, "you hit me first", To::Near);
    assert_eq!(heard, Ok(vec![0]));
    run(&mut w, &mut s, 1.);
    w.close(&s);
    let (_, sheets) = load();
    let woken = told(&sheets, "Ash");
    let woken = woken.iter().find(|e| e.what.kind == Kind::SpokenTo);
    assert_eq!(woken.unwrap().what.text, "what was that for");
}
/// Whoever is in the lighthouse sees those outside, and they do not see who is in there.
#[test]
fn who_is_out_of_sight_in_a_house_is_heard_outside() {
    if !apart("who_is_out_of_sight_in_a_house_is_heard_outside") {
        return;
    }
    let roams = "on('said', function(e) print(e.by.name, e.text, me.talking) end)\nwhile true do\n  \
        go_to(place(88, 58), { within = 6 })\n  go_to(place(86, 58), { within = 6 })\nend";
    found(&[("Ash", roams, vec2(87., 58.))], &[]);
    let (mut w, mut s) = open(true);
    let ash = 1;
    s.stage().0[0].at = vec2(94.6, 59.2);
    run(&mut w, &mut s, 1.);
    let far = |w: &mut World, s: &mut Server, seconds: f32| {
        let from = s.snapshot().actors[ash].at;
        let mut far = 0_f32;
        for _ in 0..(seconds * 4.) as u32 {
            run(w, s, 0.25);
            far = far.max(s.snapshot().actors[ash].at.distance(from));
        }
        far
    };
    assert!(far(&mut w, &mut s, 4.) > 1.);
    assert!(meets(s.snapshot(), 0, ash) && !meets(s.snapshot(), ash, 0));
    let heard = w.bots.speak(s.snapshot(), 0, "in here", To::Near);
    assert_eq!(heard, Ok(vec![ash]));
    run(&mut w, &mut s, 1.5);
    assert!(
        far(&mut w, &mut s, 10.) < 0.1,
        "Ash walked away from the talk"
    );
    let heard = w.bots.speak(s.snapshot(), ash, "who is there", To::Near);
    assert_eq!(heard, Ok(vec![0]));
    // The way goes on when nobody has spoken for a while.
    assert!(far(&mut w, &mut s, 30.) > 1.);
    let player = play(&s).fighters[0].name.clone();
    w.close(&s);
    let (_, sheets) = load();
    let all = told(&sheets, "Ash");
    let of = |kind| all.iter().find(|e| e.what.kind == kind).map(|e| &e.what);
    assert_eq!(of(Kind::SpokenTo).unwrap().text, "in here");
    assert_eq!(of(Kind::Failed).map(|e| &e.text), None);
    let printed = &of(Kind::Printed).unwrap().text;
    assert!(
        printed.starts_with(&format!("{player} in here")),
        "{printed}"
    );
}
#[test]
fn a_blow_ends_the_talk_at_once() {
    if !apart("a_blow_ends_the_talk_at_once") {
        return;
    }
    let start = vec2(37.4, -5.6);
    let roams = "local x, y = me.at.x, me.at.y\nwhile true do\n  \
        go_to(place(x, y - 4), { within = 6 })\n  go_to(place(x, y), { within = 6 })\nend";
    found(&[("Ash", roams, start)], &[]);
    let (mut w, mut s) = open(true);
    run(&mut w, &mut s, 1.);
    let ash = 1;
    s.stage().0[0].at = s.snapshot().actors[ash].at + Vec2::X * 2.;
    let far = |w: &mut World, s: &mut Server, seconds: f32| {
        let from = s.snapshot().actors[ash].at;
        let mut far = 0_f32;
        for _ in 0..(seconds * 4.) as u32 {
            run(w, s, 0.25);
            far = far.max(s.snapshot().actors[ash].at.distance(from));
        }
        far
    };
    w.bots
        .speak(s.snapshot(), 0, "Ash, wait", To::Near)
        .unwrap();
    run(&mut w, &mut s, 1.5);
    assert!(far(&mut w, &mut s, 3.) < 0.1);
    // One stroke of the sword, from arm's length.
    let me = s.snapshot().actors[ash].at + Vec2::X * 0.9;
    s.stage().0[0].at = me;
    s.stage().1.fighters[0]
        .gear
        .equip(items::index("A03").unwrap());
    let before = s.snapshot().actors[ash].hp;
    let mut pads = w.before(&s);
    pads.resize(play(&s).fighters.len(), Pad::default());
    pads[0].aim = s.snapshot().actors[ash].at;
    pads[0].action = Some(Action::Sword);
    s.play_step(pads);
    w.after(&mut s);
    run(&mut w, &mut s, 1.);
    assert!(s.snapshot().actors[ash].hp < before);
    assert!(far(&mut w, &mut s, 5.) > 1.);
    w.close(&s);
}

#[test]
fn a_script_sends_signals_and_its_author_talks() {
    if !apart("a_script_sends_signals_and_its_author_talks") {
        return;
    }
    let start = vec2(37.4, -5.6);
    let text = "wait(1) tell_party('Birk, DOWN') say('hi Birk') while true do wait(1) end";
    found(
        &[("Ash", text, start), ("Birk", IDLE, start + Vec2::X * 2.)],
        &["Ash", "Birk"],
    );
    let (mut w, mut s) = open(false);
    run(&mut w, &mut s, 4.);
    w.close(&s);
    let (_, sheets) = load();
    let words = |who: &str| -> Vec<(String, Kind)> {
        let all = told(&sheets, who);
        let kinds = [Kind::SpokenTo, Kind::Heard, Kind::Asked];
        let all = all.iter().filter(|e| kinds.contains(&e.what.kind));
        all.map(|e| (e.what.text.clone(), e.what.kind)).collect()
    };
    assert_eq!(words("Birk"), [("Birk, DOWN".to_string(), Kind::Heard)]);
    let asked = "your script wants to say: hi Birk".to_string();
    assert_eq!(words("Ash"), [(asked, Kind::Asked)]);
}

/// The verbs for the own things against the real rules, not the world made for tests.
#[test]
fn a_script_knows_whether_it_drank_changed_and_took() {
    if !apart("a_script_knows_whether_it_drank_changed_and_took") {
        return;
    }
    let at = vec2(37.4, -5.6);
    let ash = "wait(1)\n\
        print(drink(\"T01\"), me.counts.T01) print(drink(\"T02\"))\n\
        print(take_off(\"A03\"), me.counts.A03) print(take_off(\"A03\"))\n\
        print(put_on(\"A03\"), me.counts.A03) print(put_on(\"H01\"))\n\
        print(put_page(\"X05\"), #me.pages)\n\
        local ok, left = pick_up(\"A05\") print(ok, left and table.concat(left, \" \"))\n\
        print(pick_up(\"A05\"))\n\
        while true do wait(1) end";
    found(&[("Ash", ash, at)], &[]);
    let (mut w, mut s) = open(false);
    let item = |id: &str| items::index(id).unwrap();
    {
        let (actors, play) = s.stage();
        actors[0].hp = 30.;
        let gear = &mut play.fighters[0].gear;
        for id in ["T01", "X05"] {
            gear.pack.push(items::Thing::new(item(id)));
        }
        gear.pack.last_mut().unwrap().uses = 3;
        play.items.truncate(1);
        play.items[0].thing = items::Thing::new(item("A05"));
        (play.items[0].at, play.items[0].lift) = (at + Vec2::Y * 3., actors[0].lift);
    }
    let pages = play(&s).fighters[0].gear.book.len();
    run(&mut w, &mut s, 14.);
    w.close(&s);
    let (_, sheets) = load();
    let printed: Vec<_> = (told(&sheets, "Ash").iter())
        .filter(|e| e.what.kind == Kind::Printed)
        .flat_map(|e| e.what.text.lines().map(String::from).collect::<Vec<_>>())
        .collect();
    let hope = [
        "true nil".to_string(),
        "false you have none".into(),
        "true 1".into(),
        "false you do not wear that".into(),
        "true nil".into(),
        "false not in the pack".into(),
        format!("true {}", pages + 1),
        "true A03".into(),
        "false not in view".into(),
    ];
    assert_eq!(printed, hope);
}

#[test]
fn what_is_given_belongs_to_whoever_takes_it() {
    if !apart("what_is_given_belongs_to_whoever_takes_it") {
        return;
    }
    let at = vec2(37.4, -5.6);
    // Ash gives to Birk. Cole of the same party and Tarn, a stranger, take it.
    let ash = "wait(1)\n\
        print(me.counts.T01, me.counts.H01, me.counts.B09)\n\
        local function tell(ok, what) print(ok, ok and what.item or what, ok and what.count) end\n\
        tell(give(person(\"Birk\"), \"H01\"))\n\
        tell(give(person(\"Birk\"), \"T01\", 2))\n\
        tell(drop(\"fire\", 30))\n\
        tell(drop(\"fire\", 9999))\n\
        tell(drop(\"fire\"))\n\
        tell(drop(\"H01\"))\n\
        tell(give(person(\"Birk\"), \"B09\"))\n\
        print(me.counts.T01, me.counts.H01)\n\
        while true do wait(1) end";
    found(
        &[
            ("Ash", ash, at),
            ("Birk", IDLE, at + Vec2::X * 4.),
            ("Cole", IDLE, at + Vec2::Y * 3.),
            ("Tarn", IDLE, at + vec2(4., 3.)),
        ],
        &["Ash", "Birk", "Cole"],
    );
    let (mut w, mut s) = open(false);
    let item = |id: &str| items::index(id).unwrap();
    {
        let f = &mut s.stage().1.fighters[0];
        let mut potions = items::Thing::new(item("T01"));
        potions.count = 5;
        f.gear.pack.push(potions);
        f.gear.pack.push(items::Thing::new(item("H01")));
        s.stage().1.items.clear();
    }
    let runes = play(&s).fighters[0].gear.runes()[1];
    run(&mut w, &mut s, 12.);
    let lying = |s: &Server, id: &str| -> Vec<(u16, Vec2)> {
        let all = play(s).items.iter().filter(|l| l.item == item(id));
        all.map(|l| (l.count, l.at)).collect()
    };
    let birk = s.snapshot().actors[1].at;
    let (sword, potion, fire) = (lying(&s, "H01"), lying(&s, "T01"), lying(&s, "R02"));
    assert_eq!((sword.len(), potion.len()), (1, 1), "each is one heap");
    assert_eq!(potion[0].0, 2, "part of a stack");
    assert!(sword[0].1.distance(birk) < 1.6 && potion[0].1.distance(birk) < 1.6);
    let mut heaps: Vec<_> = fire.iter().map(|f| f.0).collect();
    heaps.sort();
    assert_eq!(heaps, [30, runes - 30]);
    assert_eq!(play(&s).fighters[0].gear.count(item("T01")), 3);
    // Whoever comes first has it.
    for (thief, id) in [(2, "H01"), (3, "T01")] {
        let place = lying(&s, id)[0].1;
        s.stage().0[thief].at = place;
        let mut pads = vec![Pad::default(); 4];
        pads[thief].pickup = true;
        s.play_step(pads);
        assert!(play(&s).fighters[thief].gear.owned(item(id)) > 0, "{id}");
        assert!(lying(&s, id).is_empty(), "{id}");
    }
    run(&mut w, &mut s, 1.);
    w.close(&s);
    let (_, sheets) = load();
    let printed: Vec<_> = (told(&sheets, "Ash").iter())
        .filter(|e| e.what.kind == Kind::Printed)
        .flat_map(|e| e.what.text.lines().map(String::from).collect::<Vec<_>>())
        .collect();
    assert_eq!(
        printed,
        [
            "5 1 nil".to_string(),
            "true H01 1".into(),
            "true T01 2".into(),
            "true R02 30".into(),
            format!("true R02 {}", runes - 30),
            "false you have none false".into(),
            "false you have none false".into(),
            "false you have none false".into(),
            "3 nil".into(),
        ]
    );
}

fn world(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_world"))
        .args(args)
        .output()
        .unwrap();
    let text = [out.stdout, out.stderr].concat();
    (out.status.success(), String::from_utf8(text).unwrap())
}
#[test]
fn a_race_is_kept_counted_and_won_one_time() {
    if !apart("a_race_is_kept_counted_and_won_one_time") {
        return;
    }
    let at = vec2(37.4, -5.6);
    let people = ["Ash", "Birk", "Cole", "Tarn"].map(|n| (n, IDLE, at));
    found(&people, &["Ash", "Birk"]);
    // A world without a race says nothing of it.
    let (w, s) = open(false);
    assert!(w.standing().is_none());
    w.close(&s);
    assert!(load().0.race.is_none());
    assert!(!world(&["race", "yard"]).0);

    assert!(world(&["race", "yard", "Red", "Ash", "Birk"]).0);
    assert!(world(&["race", "yard", "Blue", "Cole", NEWCOMER]).0);
    for bad in [
        &["race", "yard", "Green", "Nobody"][..],
        &["race", "yard", "Green", "Ash"],
        &["race", "yard", "Green"],
        &["race", "nowhere"],
    ] {
        let (ok, text) = world(bad);
        assert!(!ok && text.trim().lines().count() == 1, "{text}");
    }
    let n = Numbers::default();
    let (mut w, mut s) = open(false);
    run(&mut w, &mut s, 0.5);
    assert_eq!(w.standing().unwrap().of("Ash").unwrap().points, 15);
    let set = |s: &mut Server, id: usize, skill, level| {
        let f = &mut s.stage().1.fighters[id];
        f.skills.set(skill, n.levels.start(level));
    };
    set(&mut s, 0, Skill::Mining, 9);
    set(&mut s, 1, Skill::Arcana, 5);
    // Leaving the party changes no team.
    w.bots.bonds.parties.leave("Birk");
    run(&mut w, &mut s, 11.);
    let points = |w: &World, who: &str| w.standing().unwrap().of(who).unwrap().points;
    assert_eq!((points(&w, "Birk"), points(&w, "Cole")), (15 + 8 + 4, 15));
    // The standing can be read while the world is open, as it was saved last.
    let mut text = String::new();
    for _ in 0..50 {
        text = world(&["race", "yard"]).1;
        if text.contains("1. Red  27 points") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(text.contains("1. Red  27 points"), "{text}");
    assert!(
        text.contains("2. Blue  15 points") && text.contains("9  Ash"),
        "{text}"
    );
    // But not changed.
    assert!(!world(&["race", "yard", "Red", "Ash"]).0);
    w.close(&s);

    let (mut w, mut s) = open(false);
    assert_eq!(points(&w, "Birk"), 27);
    for skill in Skill::ALL {
        set(&mut s, 2, skill, n.levels.top);
        set(&mut s, 0, skill, n.levels.top);
    }
    // One step short of everything, and then the lesson that is missing.
    let short = n.levels.start(n.levels.top) - 1.;
    for id in [0, 2] {
        s.stage().1.fighters[id].skills.set(Skill::Devotion, short);
    }
    run(&mut w, &mut s, 11.);
    assert!(w.standing().unwrap().won.is_none());
    set(&mut s, 2, Skill::Devotion, n.levels.top);
    run(&mut w, &mut s, 11.);
    set(&mut s, 0, Skill::Devotion, n.levels.top);
    run(&mut w, &mut s, 11.);
    assert_eq!(w.standing().unwrap().won.as_ref().unwrap().team, "Blue");
    assert_eq!(w.notices.len(), 1, "{:?}", w.notices);
    w.close(&s);
    let (w, s) = open(false);
    assert!(w.notices.is_empty());
    w.close(&s);
    let (ground, sheets) = load();
    let won = ground.race.unwrap().won.unwrap();
    assert!(won.team == "Blue" && won.at > 11. && won.at < ground.clock - 10.);
    for who in ["Ash", "Birk", "Cole", "Tarn"] {
        let told = told(&sheets, who);
        let told: Vec<_> = told.iter().filter(|e| e.what.kind == Kind::Won).collect();
        assert_eq!(told.len(), 1, "{who}");
        assert!(told[0].what.wakes && told[0].what.text.contains("Team Blue has won"));
    }
    assert!(
        world(&["race", "yard"])
            .1
            .contains("Team Blue won it after")
    );
}
#[test]
fn a_world_file_from_before_the_race_opens() {
    let old = r#"{"form":4,"seed":3,"clock":7.5,"parties":[["Ash","Birk"]],"friends":[]}"#;
    let ground: Ground = serde_json::from_str(old).unwrap();
    assert!(ground.race.is_none() && ground.parties.together("Ash", "Birk"));
    let text = serde_json::to_string(&ground).unwrap();
    assert!(!text.contains("race"));
    let mut race = Race::default();
    race.set("Red", &["Ash"]).unwrap();
    let ground = Ground {
        race: Some(race.clone()),
        ..ground
    };
    let back: Ground = serde_json::from_str(&serde_json::to_string(&ground).unwrap()).unwrap();
    assert_eq!(back.race, Some(race));
}

/// In worlds from before, whoever played at the window was called `player`.
#[test]
fn a_new_name_goes_into_all_that_is_remembered() {
    if !apart("a_new_name_goes_into_all_that_is_remembered") {
        return;
    }
    let at = vec2(37.4, -5.6);
    let text = "befriend(\"player\") -- the player is kind\n\
        state.met = { player = 1 }\nwhile true do wait(1) end";
    found(&[("Ash", text, at), ("Birk", IDLE, at)], &["player", "Ash"]);
    let (mut ground, _) = load();
    ground.player = PLAYER.into();
    let race = ground.race.get_or_insert_with(Race::default);
    race.set("Red", &["player", "Ash"]).unwrap();
    let folder = Folder::open("yard", "test", false).unwrap();
    folder.save_ground(&ground).unwrap();
    drop(folder);
    assert!(world(&["player", "yard"]).1.contains("You are player"));

    let (mut w, mut s) = open(true);
    run(&mut w, &mut s, 1.);
    let words = "Ash, the player speaks";
    w.bots.speak(s.snapshot(), 0, words, To::Near).unwrap();
    run(&mut w, &mut s, 1.);
    s.stage().1.fighters[0].gear.drop_held().unwrap();
    s.stage().0[0].at = at + vec2(3., 1.);
    let gear = s.snapshot().play.as_ref().unwrap().fighters[0].gear.clone();
    w.close(&s);
    let folder = Folder::open("yard", "test", false).unwrap();
    let (_, mut sheets, _) = folder.load().unwrap();
    sheets[0].notes.text = "Player hit me. Birk saw the player.".into();
    folder.save(&sheets[0]).unwrap();
    drop(folder);
    let words = |of: &str| of.to_lowercase().matches("player").count();
    let texts = |sheets: &[Sheet]| {
        sheets
            .iter()
            .map(|s| json!(s).to_string())
            .collect::<Vec<_>>()
    };
    assert!(texts(&load().1).iter().all(|t| words(t) > 0));

    for bad in ["Ash", "birk", "a b", "9"] {
        assert!(!world(&["player", "yard", bad]).0, "{bad}");
    }
    let (good, said) = world(&["player", "yard", "Edda"]);
    assert!(good && said.contains("Characters changed: 2"), "{said}");
    assert!(!world(&["add", "yard", "Edda"]).0);
    let (ground, sheets) = load();
    // One is left: the field with the name.
    assert_eq!(words(&json!(ground).to_string()), 1);
    for text in texts(&sheets) {
        assert_eq!(words(&text), 0, "{text}");
    }
    let ash = &sheets[0];
    assert_eq!(ash.friends.all(), ["Edda"]);
    assert_eq!(ash.notes.text, "Edda hit me. Birk saw Edda.");
    assert!(ash.met.contains_key("Edda"));
    let script = ash.script.as_ref().unwrap();
    assert!(
        script.versions[0]
            .text
            .starts_with("befriend(\"Edda\") -- Edda is kind")
    );
    assert_eq!(script.state["met"]["Edda"], 1);
    let heard = told(&sheets, "Ash");
    let heard = heard
        .iter()
        .find(|e| e.what.kind == Kind::SpokenTo)
        .unwrap();
    assert_eq!(heard.what.by.as_deref(), Some("Edda"));
    assert_eq!(
        ground.race.as_ref().unwrap().teams[0].members,
        ["Edda", "Ash"]
    );
    assert!(ground.parties.together("Edda", "Ash"));

    // The same body with the same things.
    let (mut w, mut s) = open(true);
    let me = &play(&s).fighters[0];
    assert!(me.name == "Edda" && me.gear == gear);
    assert!(s.snapshot().actors[0].at.distance(at + vec2(3., 1.)) < 0.5);
    run(&mut w, &mut s, 1.);
    w.close(&s);
    let ash = &load().1[0];
    assert_eq!(ash.friends.all(), ["Edda"]);
    let failed = |e: &Arc<Entry>| e.what.kind == Kind::Failed;
    assert!(!told(std::slice::from_ref(ash), "Ash").iter().any(failed));
}

#[test]
fn names_that_are_item_ids_do_not_change_the_world_or_the_pack() {
    if !apart("names_that_are_item_ids_do_not_change_the_world_or_the_pack") {
        return;
    }
    found(&[("Ash", IDLE, vec2(37.4, -5.6))], &[]);
    assert!(world(&["player", "yard", "S90"]).0);
    assert!(world(&["admin", "yard", "S90"]).0);
    let (w, mut s) = open(true);
    let sword = items::index("A01").unwrap();
    s.stage().1.fighters[0]
        .gear
        .stow(items::Thing::new(sword))
        .unwrap();
    let gear = play(&s).fighters[0].gear.clone();
    w.close(&s);
    {
        use bellward_gate::{Failure, Happening};
        let (_, mut sheets) = load();
        let diary = sheets[0].diary.get_or_insert_default();
        let victory = Happening::new(Kind::Won, "You defeated S90").detail(json!({
            "fallen": ["S90", "S90-other"], "dealt": [{"who":"S90", "with":"A01"}]
        }));
        let failure = Happening::failed(&Failure {
            view: json!({
                "friends":["S90"], "party":["S90"], "invited_by":["S90"], "invited":["S90"],
                "items":[{"item":"A01"}, {"item":"S90"}]
            }),
            ..Default::default()
        });
        for what in [victory, failure] {
            diary.newest += 1;
            diary.entries.push_back(Arc::new(Entry {
                id: diary.newest,
                at: 1,
                what,
            }));
        }
        Folder::open("yard", "test", false)
            .unwrap()
            .save(&sheets[0])
            .unwrap();
    }
    let mut expected = json!(load().0.moment);
    for (old, new) in [("S90", "A01"), ("A01", "S90")] {
        let body = expected["people"]
            .as_object_mut()
            .unwrap()
            .remove(old)
            .unwrap();
        expected["people"][new] = body;
        assert!(world(&["player", "yard", new]).0);
        let (ground, sheets) = load();
        assert_eq!(sheets[0].kit[0], "A03");
        let entries = told(&sheets, "Ash");
        let detail = |kind| {
            entries
                .iter()
                .find(|e| e.what.kind == kind)
                .unwrap()
                .what
                .detail
                .as_ref()
                .unwrap()
        };
        let won = detail(Kind::Won);
        assert_eq!(won["fallen"], json!([new, "S90-other"]));
        assert_eq!(won["dealt"][0], json!({"who":new,"with":"A01"}));
        let view = &detail(Kind::Failed)["view"];
        for field in ["friends", "party", "invited_by", "invited"] {
            assert_eq!(view[field], json!([new]));
        }
        assert_eq!(view["items"], json!([{"item":"A01"},{"item":"S90"}]));
        assert!(ground.admins.contains(new) && !ground.admins.contains(old));
        assert!(
            json!(ground.moment) == expected,
            "an item changed on rename"
        );
        let (w, s) = open(true);
        assert_eq!(play(&s).fighters[0].gear, gear);
        w.close(&s);
        expected = json!(load().0.moment);
    }
    assert!(world(&["admin", "yard", "S90", "off"]).0);
    assert!(world(&["player", "yard", "A03"]).0);
    assert!(world(&["player", "yard", "S90"]).0);
    assert_eq!(load().1[0].kit[0], "A03");
    let (w, s) = open(true);
    let pack = &play(&s).fighters[0].gear;
    assert_eq!(pack.count(sword), gear.count(sword));
    assert_eq!(pack.count(items::index("S90").unwrap()), 0);
    w.close(&s);
}
