//! The island in the sky with its real teachers, in a disposable world: a pupil learns all of it, rings
//! the bell and comes down. Another jumps and comes back with the tablet. Saves of the old school move up.
#![cfg(feature = "minds")]
use bellward_effects::{
    link::{
        World, folk,
        sheet::{Folder, School, Sheet, peek},
    },
    sim::{
        Server,
        bell::{self, SOUL, SOULS, Step},
        items,
        rules::START_RUNES,
        start::START,
    },
    terrain::TERRAIN,
};
use bellward_gate::Kind;
use bellward_mind::{Draft, Mind};
use glam::{Vec2, vec2};
use std::{env, fs, process::Command};

/// Runs the test of this name again in a process with a folder of its own.
fn alone(test: &str) -> bool {
    if env::var_os("BELLWARD_BELL_TEST").is_some() {
        return true;
    }
    let root = env::temp_dir().join(format!("bellward-{test}-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let result = Command::new(env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env("XDG_DATA_HOME", &root)
        .env("BELLWARD_BELL_TEST", &root)
        .status();
    fs::remove_dir_all(root).unwrap();
    assert!(result.unwrap().success());
    false
}
fn guest(folder: &Folder, name: &str, at: Vec2, school: Option<School>, script: &str) {
    let mut mind = Mind::new(7);
    mind.change(Draft::new(script).unwrap(), "", 0.);
    let mut sheet = Sheet::new(name, 0, vec!["A03".into(), "G02".into()]);
    sheet.start = Some(at);
    sheet.school = school;
    sheet.script = Some(mind.save(0.));
    folder.save(&sheet).unwrap();
}
fn open(name: &str) -> (World, Server) {
    let (mut world, server) = World::open_to(name, "test", 0, false, Some(200)).unwrap();
    world.bots.hands = 4;
    (world, server)
}
fn id(server: &Server, name: &str) -> usize {
    let play = server.snapshot().play.as_ref().unwrap();
    play.fighters.iter().position(|f| f.name == name).unwrap()
}
fn left(server: &Server, name: &str) -> Option<Vec<Step>> {
    let play = server.snapshot().play.as_ref().unwrap();
    let pupil = play.fighters[id(server, name)].pupil;
    pupil.map(|p| p.left().collect())
}
fn at(server: &Server, name: &str) -> Vec2 {
    server.snapshot().actors[id(server, name)].at
}
fn hp(server: &Server, name: &str) -> f32 {
    server.snapshot().actors[id(server, name)].hp
}
/// Until `done`, at most so many seconds. Prints what is said and what is learnt.
fn run(
    world: &mut World,
    server: &mut Server,
    most: u32,
    mut done: impl FnMut(&Server) -> bool,
) -> bool {
    let mut told = server.snapshot().tick;
    let mut open = left(server, "Ivy");
    for _ in 0..most * 60 {
        let pads = world.before(server);
        server.play_step(pads);
        world.after(server);
        for w in world.bots.spoken.iter().filter(|w| w.tick >= told) {
            let play = server.snapshot().play.as_ref().unwrap();
            println!("{:6} {}: {}", w.tick, play.fighters[w.by].name, w.text);
        }
        told = server.snapshot().tick;
        let now = left(server, "Ivy");
        if now != open {
            println!("{told:6} still to learn: {now:?}");
            open = now;
        }
        if done(server) {
            return true;
        }
    }
    false
}

/// What the pupil's script printed and why it stopped.
fn diary() {
    // Each test has a folder of its own with one of these.
    let all = ["School", "Jump", "Old", "Gate", "Three", "Bare"].into_iter();
    for sheet in all.filter_map(|w| peek(w).ok()).flatten() {
        for e in sheet.diary.iter().flat_map(|d| &d.entries) {
            if ["Ivy", "Una", "Bo"].contains(&sheet.name.as_str()) || e.what.kind == Kind::Failed {
                println!("{} {:?}: {}", sheet.name, e.what.kind, e.what.text);
            }
        }
    }
}

/// Runs until `done`, or stops the test with the diary of the pupil.
fn must(
    mut world: World,
    server: &mut Server,
    most: u32,
    done: impl FnMut(&Server) -> bool,
) -> World {
    if !run(&mut world, server, most, done) {
        let play = server.snapshot().play.as_ref().unwrap();
        let all =
            (play.fighters.iter()).filter(|f| ["Ivy", "Una", "Bo"].contains(&f.name.as_str()));
        let who = all.map(|f| {
            let pack: Vec<_> = (f.gear.pack.iter())
                .map(|t| (t.info().name, t.count))
                .collect();
            format!(
                "{}: {:?} at {}, {pack:?}",
                f.name,
                left(server, &f.name),
                at(server, &f.name)
            )
        });
        let who: Vec<_> = who.collect();
        world.try_close(server).unwrap();
        diary();
        panic!("{who:#?}");
    }
    world
}
fn owned(server: &Server, name: &str, item: &str) -> u16 {
    let play = server.snapshot().play.as_ref().unwrap();
    let gear = &play.fighters[id(server, name)].gear;
    gear.owned(items::index(item).unwrap())
}
/// It stands on the ground below, and its fall is over.
fn below(server: &Server, name: &str) -> bool {
    let play = server.snapshot().play.as_ref().unwrap();
    play.fighters[id(server, name)].leap.is_none() && !TERRAIN.sky(at(server, name))
}

const PUPIL: &str = r#"
on("lesson", function(e) print("lesson", e.what) end)
on("refused", function(e) print("refused", e.why) end)
local HOME = { Fenna = { 291.6, -432.6 }, Joris = { 269.2, -431.6 }, Marit = { 262.6, -431.8 }, Roderic = { 265.5, -453.0 }, Elowen = { 284.3, -466.0 } }
local BOWLS = { place(280.6, -467.2), place(287.2, -469.2) }
local function open(what) return table.find(me.to_learn or {}, what) ~= nil end
local function try(what, ok, why) if not ok then print(what, why) wait(0.5) end end
local function slot(id)
  for _, v in me.trade.pack do if v.id == id then return v.slot end end
end
local function near(name, far)
  local p = person(name)
  local home = place(HOME[name][1], HOME[name][2])
  if not (p and p.seen) and distance(home) > 3 then
    try("find " .. name, go_to(home, { near = 2, within = 40 }))
  elseif p and distance(p) > far then try("walk to " .. name, go_to(p, { near = far - 0.6, within = 20 })) end
  return p
end
local function hemp()
  local field = place(292, -427)
  local s = nearest("spot", 12, function(s) return s.kind == "hemp" and s.ripe end)
  if s then try("gather", gather(s))
  elseif distance(field) > 3 then try("field", go_to(field, { near = 1, within = 40 }))
  else wait(2) end
end
local function buy()
  local t = me.trade
  local d = t.deal
  local marit = near("Marit", 3)
  if not d then trade(t.revision, "invite", marit)
  elseif d.active then
    if #d.mine.wants == 0 then trade(t.revision, "request", "H01", 1)
    elseif #d.mine.offer == 0 then trade(t.revision, "offer", slot("U01") or slot("Z02"), 1)
    elseif d.theirs.confirmed and not d.mine.confirmed then trade(t.revision, "confirm") end
  end
  wait(0.3)
end
local function ring()
  local r = place(262, -454)
  if distance(r) > 3 then try("ring", go_to(r, { near = 1, within = 40 })) end
end
while me.to_learn and #me.to_learn > 0 do
  local what = me.to_learn[1]
  if what == "gather" then hemp()
  elseif what == "cook" then
    near("Fenna", 3)
    if slot("Z39") then try("bread", make("Bread", 1)) else wait(1) end
  elseif what == "craft" then
    near("Joris", 3)
    if slot("Z02") then try("rope", make("Hemp rope", 1)) else wait(1) end
  elseif what == "trade" then buy()
  elseif what == "store" then
    local c = me.trade.nearest_chest
    try("chest", go_to(place(c.x, c.y), { near = 1.8, within = 20 }))
    -- The tablet of whoever jumped goes into no chest.
    for _, v in me.trade.pack do
      if me.trade.at_chest and v.id ~= "S12" then trade(me.trade.revision, "deposit", v.slot, 1) break end
    end
    wait(0.5)
  elseif what == "block" then
    ring()
    if not me.weapons or me.weapons.off ~= "block" then try("buckler", put_on("H01")) wait(0.5)
    else block(person("Roderic")) wait(0.2) end
  elseif what == "roll" then let_go() ring() roll(place(me.at.x - 3, me.at.y)) wait(1)
  elseif what == "hit" then
    ring()
    local foe = nearest("animal", 12, function(a) return a.kind == "skeleton" and not a.down end)
    if foe then try("strike", strike(foe)) else wait(0.3) end
  elseif what == "cast" then
    let_go()
    try("bowls", go_to(place(284, -463), { near = 1, within = 40 }))
    for _, b in BOWLS do try("cast", cast("bolt", b)) wait(0.6) end
  end
  wait(0.1)
end
print("all done")
let_go()
if me.to_learn then
  go_to(place(284.60, -446.20), { near = 1.6, within = 40 })
  print("bell", ring_bell())
end
wait(9999)
"#;
/// Leaves over the nearest edge, goes a way through the village, and comes back with the tablet.
const JUMPER: &str = r#"
go_to(place(296.8, -441), { near = 1, within = 10 })
while me.at.y < -300 do walk(direction(me, place(320, -441))) wait(0.5) end
stop()
wait(6)
go_to(place(40, 4), { near = 1, within = 40 })
print("tablet", teleport("Island"))
wait(9999)
"#;
const PASSER: &str = r#"
print("in", go_to(place(240, -40), { near = 1, within = 30 }))
print("out", go_to(place(240, -12), { near = 1, within = 30 }))
wait(9999)
"#;

#[test]
fn a_pupil_learns_it_all_rings_the_bell_and_comes_down() {
    if !alone("a_pupil_learns_it_all_rings_the_bell_and_comes_down") {
        return;
    }
    let folder = Folder::open("School", "test", true).unwrap();
    folk::plant(&folder, 200).unwrap();
    guest(&folder, "Ivy", bell::WAKE, Some(School::First), PUPIL);
    drop(folder);

    let (mut world, mut server) = open("School");
    assert_eq!(left(&server, "Ivy").unwrap().len(), Step::ALL.len());
    assert!(TERRAIN.sky(at(&server, "Ivy")));
    world = must(world, &mut server, 400, |s| {
        left(s, "Ivy").unwrap().len() <= 5
    });
    let open_then = left(&server, "Ivy");
    world.try_close(&server).unwrap();

    let (mut world, mut server) = open("School");
    assert_eq!(
        left(&server, "Ivy"),
        open_then,
        "the save keeps the lessons"
    );
    let mut least = f32::MAX;
    world = must(world, &mut server, 600, |s| {
        least = least.min(hp(s, "Ivy"));
        left(s, "Ivy").is_none()
    });
    assert!(least >= 25., "a lesson went too far: {least}");
    let secs = server.snapshot().tick / 60;
    println!("all lessons after {secs} s, least health {least}");
    assert_eq!(owned(&server, "Ivy", SOUL), SOULS);
    // It stored its rune bag: that lies in the chest with all that was in it.
    let play = server.snapshot().play.as_ref().unwrap();
    let ivy = &play.fighters[id(&server, "Ivy")];
    let bag = ivy.trade.chest.iter().find(|t| t.runes[0] > 0);
    assert_eq!(bag.map(|t| t.runes[0]), Some(START_RUNES));
    world = must(world, &mut server, 10, |s| below(s, "Ivy"));
    assert!(at(&server, "Ivy").distance(START) < 60.);
    assert_eq!(owned(&server, "Ivy", items::ISLAND), 0);
    world.try_close(&server).unwrap();

    let (world, server) = open("School");
    assert_eq!(left(&server, "Ivy"), None);
    assert_eq!(owned(&server, "Ivy", SOUL), SOULS);
    assert!(below(&server, "Ivy"));
    world.try_close(&server).unwrap();
}

/// Two learn side by side with the same teachers, and a third jumps first and learns after its return.
/// Both come back with the tablet alone. Ivy tries to put it into the chest before anything else.
#[test]
fn whoever_lost_everything_below_can_still_learn_it_all() {
    if !alone("whoever_lost_everything_below_can_still_learn_it_all") {
        return;
    }
    const STORE: &str = "    -- The tablet of whoever jumped goes into no chest.\n";
    let tries = r#"
    if not tried and me.trade.at_chest then
      tried = true
      trade(me.trade.revision, "deposit", slot("S12"), 1)
      wait(0.5)
      print("tablet into the chest:", me.trade.note, slot("S12"))
    end
"#;
    let script = "local tried\n".to_string() + &PUPIL.replace(STORE, tries);
    assert!(script.contains("tablet into"));
    let folder = Folder::open("Bare", "test", true).unwrap();
    folk::plant(&folder, 200).unwrap();
    guest(&folder, "Ivy", bell::WAKE, Some(School::First), &script);
    guest(&folder, "Una", bell::WAKE, Some(School::Later), PUPIL);
    drop(folder);
    let (world, server) = open("Bare");
    world.try_close(&server).unwrap();

    let folder = Folder::open("Bare", "test", false).unwrap();
    let mut ground = folder.load().unwrap().0.unwrap();
    let people = &mut ground.moment.as_mut().unwrap().people;
    for name in ["Ivy", "Una"] {
        let body = people.get_mut(name).unwrap();
        (body.worn, body.belt, body.tooled) = Default::default();
        body.tooled = true;
        body.pack.truncate(1);
        let tablet = &mut body.pack[0];
        (tablet.id, tablet.runes) = (items::ISLAND.into(), None);
        if name == "Ivy" {
            let done = ["gather", "cook", "craft"];
            body.pupil.as_mut().unwrap().done = done.map(String::from).to_vec();
        }
    }
    folder.save_ground(&ground).unwrap();
    drop(folder);

    let (world, mut server) = open("Bare");
    for name in ["Ivy", "Una"] {
        let play = server.snapshot().play.as_ref().unwrap();
        let gear = &play.fighters[id(&server, name)].gear;
        assert_eq!(gear.pack.len(), 1, "{:?}", gear.pack);
        assert_eq!(gear.worn, [None; 12]);
        assert_eq!(owned(&server, name, items::ISLAND), 1);
    }
    let world = must(world, &mut server, 600, |s| {
        ["Ivy", "Una"].iter().all(|n| left(s, n).is_none())
    });
    assert_eq!(owned(&server, "Ivy", items::ISLAND), 0);
    world.try_close(&server).unwrap();
    let ivy = peek("Bare").unwrap().into_iter().find(|s| s.name == "Ivy");
    let diary = ivy.unwrap().diary.unwrap().entries;
    let line = diary
        .iter()
        .find(|e| e.what.text.starts_with("tablet into"));
    let line = &line.unwrap().what.text;
    assert!(line.contains("Bound to you 0"), "{line}");
}

#[test]
fn three_pupils_learn_at_the_same_time() {
    if !alone("three_pupils_learn_at_the_same_time") {
        return;
    }
    let folder = Folder::open("Three", "test", true).unwrap();
    folk::plant(&folder, 200).unwrap();
    let later = JUMPER.replace("wait(9999)", "") + PUPIL;
    assert!(later.len() < JUMPER.len() + PUPIL.len());
    guest(&folder, "Ivy", bell::WAKE, Some(School::First), &later);
    for (i, name) in ["Una", "Bo"].into_iter().enumerate() {
        let from = bell::WAKE + vec2(i as f32 - 0.5, 0.);
        guest(&folder, name, from, Some(School::First), PUPIL);
    }
    drop(folder);
    let (mut world, mut server) = open("Three");
    let all = ["Ivy", "Una", "Bo"];
    let mut ends = [0; 3];
    world = must(world, &mut server, 900, |s| {
        for (end, name) in ends.iter_mut().zip(all) {
            if *end == 0 && left(s, name).is_none() && below(s, name) {
                *end = s.snapshot().tick / 60;
            }
        }
        ends.iter().all(|e| *e > 0)
    });
    println!("{all:?} are down after {ends:?} s");
    for name in all {
        assert_eq!(owned(&server, name, SOUL), SOULS, "{name}");
        assert_eq!(owned(&server, name, items::ISLAND), 0, "{name}");
    }
    world.try_close(&server).unwrap();
}

#[test]
fn whoever_jumps_comes_back_with_the_tablet_and_keeps_its_lessons() {
    if !alone("whoever_jumps_comes_back_with_the_tablet_and_keeps_its_lessons") {
        return;
    }
    let folder = Folder::open("Jump", "test", true).unwrap();
    folk::plant(&folder, 200).unwrap();
    guest(&folder, "Ivy", bell::WAKE, Some(School::First), JUMPER);
    drop(folder);
    let (mut world, mut server) = open("Jump");
    world = must(world, &mut server, 60, |s| below(s, "Ivy"));
    world = must(world, &mut server, 5, |s| {
        owned(s, "Ivy", items::ISLAND) == 1
    });
    assert_eq!(owned(&server, "Ivy", SOUL), 0);
    let casts = |s: &Server| {
        let play = s.snapshot().play.as_ref().unwrap();
        play.fighters[id(s, "Ivy")].travel.is_some()
    };
    world = must(world, &mut server, 60, casts);
    let (from, began) = (at(&server, "Ivy"), server.snapshot().tick);
    world = must(world, &mut server, 40, |s| TERRAIN.sky(at(s, "Ivy")));
    let took = server.snapshot().tick - began;
    assert!((1700..1900).contains(&took), "{took} ticks");
    assert_eq!(left(&server, "Ivy").unwrap().len(), Step::ALL.len());
    world.try_close(&server).unwrap();

    // The place of the next landing is in the save.
    let folder = Folder::open("Jump", "test", false).unwrap();
    let (ground, ..) = folder.load().unwrap();
    let ground = ground.unwrap();
    let body = &ground.moment.as_ref().unwrap().people["Ivy"];
    let (x, y, _) = body.pupil.as_ref().unwrap().back.unwrap();
    assert!(vec2(x, y).distance(from) < 0.5);
}

/// Everybody of the island and one pupil stand where they stood when the headland was the school.
#[test]
fn a_save_of_the_old_school_moves_up_once() {
    if !alone("a_save_of_the_old_school_moves_up_once") {
        return;
    }
    let folder = Folder::open("Old", "test", true).unwrap();
    folk::plant(&folder, 200).unwrap();
    guest(
        &folder,
        "Ivy",
        bell::WAKE,
        Some(School::First),
        "wait(9999)",
    );
    guest(
        &folder,
        "Una",
        bell::WAKE,
        Some(School::Later),
        "wait(9999)",
    );
    guest(&folder, "Esk", START, None, "wait(9999)");
    drop(folder);
    let (world, server) = open("Old");
    world.try_close(&server).unwrap();

    let old = [
        ("Fenna", vec2(236.6, -83.2)),
        ("Joris", vec2(244.6, -74.4)),
        ("Marit", vec2(236.6, -61.4)),
        ("Roderic", vec2(250.5, -55.)),
        ("Elowen", vec2(236.2, -45.4)),
        ("Ivy", vec2(237., -93.)),
    ];
    let folder = Folder::open("Old", "test", false).unwrap();
    let (ground, sheets, _) = folder.load().unwrap();
    let mut ground = ground.unwrap();
    for mut s in sheets {
        if let Some((_, p)) = old.iter().find(|o| o.0 == s.name) {
            s.start = Some(*p);
            folder.save(&s).unwrap();
        }
    }
    let people = &mut ground.moment.as_mut().unwrap().people;
    for (name, p) in old {
        let body = people.get_mut(name).unwrap();
        (body.at, body.height) = (p, 0.);
        if let Some(l) = &mut body.pupil {
            (l.given, l.done) = (None, vec!["gather".into(), "cook".into()]);
        }
    }
    // This one had rung the bell of the old school and stands in its gate.
    let una = people.get_mut("Una").unwrap();
    (una.at, una.height, una.pupil) = (vec2(240., -25.), 0., None);
    // Somebody who never went to school does not stay up there.
    people.get_mut("Esk").unwrap().at = bell::WAKE;
    folder.save_ground(&ground).unwrap();
    drop(folder);

    for _ in 0..2 {
        let (mut world, mut server) = open("Old");
        for (name, _) in old {
            let p = at(&server, name);
            assert!(TERRAIN.sky(p), "{name} at {p}");
        }
        for f in folk::ALL.iter().filter(|f| f.schools()) {
            assert!(at(&server, &f.name).distance(f.at) < 2., "{}", f.name);
        }
        assert_eq!(left(&server, "Ivy").unwrap().len(), Step::ALL.len() - 2);
        assert_eq!(left(&server, "Una"), None);
        assert!(at(&server, "Esk").distance(START) < 10.);
        assert!(at(&server, "Una").distance(vec2(240., -25.)) < 1.);
        run(&mut world, &mut server, 3, |_| false);
        assert_eq!(owned(&server, "Una", items::ISLAND), 0);
        world.try_close(&server).unwrap();
    }
}

#[test]
fn anybody_walks_through_the_gate_of_the_old_bell_and_out_again() {
    if !alone("anybody_walks_through_the_gate_of_the_old_bell_and_out_again") {
        return;
    }
    let folder = Folder::open("Gate", "test", true).unwrap();
    folk::plant(&folder, 200).unwrap();
    guest(&folder, "Ivy", vec2(240., -15.), None, PASSER);
    drop(folder);
    let (mut world, mut server) = open("Gate");
    let full = hp(&server, "Ivy");
    let inside = |s: &Server| bell::inside(at(s, "Ivy"));
    world = must(world, &mut server, 40, inside);
    let out = |s: &Server| at(s, "Ivy").distance(vec2(240., -12.)) < 2.;
    world = must(world, &mut server, 40, out);
    assert!(hp(&server, "Ivy") >= full);
    world.try_close(&server).unwrap();
}

#[test]
fn a_newcomer_goes_to_school_only_where_the_teachers_live() {
    if !alone("a_newcomer_goes_to_school_only_where_the_teachers_live") {
        return;
    }
    let world = |args: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_world"));
        c.args(args).output().unwrap().status.success()
    };
    assert!(world(&["add", "new", "Ash"]));
    assert!(!world(&["add", "new", "Birk", "--soul", "later"]));
    assert!(world(&["plant", "new"]));
    assert!(world(&["add", "new", "Birk", "--soul", "later"]));
    assert!(world(&["add", "new", "Cole"]));
    assert!(world(&["add", "new", "Dorn", "--at", "40,-5"]));
    assert!(!world(&[
        "add", "new", "Esk", "--at", "40,-5", "--soul", "first"
    ]));
    let (_world, server) = open("new");
    let first = |name| {
        let play = server.snapshot().play.as_ref().unwrap();
        play.fighters[id(&server, name)].pupil.map(|p| p.first)
    };
    let all = ["Ash", "Birk", "Cole", "Dorn"].map(first);
    assert_eq!(all, [None, Some(false), Some(true), None]);
    let above = ["Ash", "Birk", "Cole", "Dorn"].map(|n| TERRAIN.sky(at(&server, n)));
    assert_eq!(above, [false, true, true, false]);
}
