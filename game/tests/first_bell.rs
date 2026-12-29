//! First Bell with its real teachers and Wardens, in a disposable world: a pupil learns all of it,
//! rings the bell and goes, and a stranger stays outside.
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
    },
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
fn diary(world: &str) {
    let all = peek(world).unwrap();
    for sheet in &all {
        for e in sheet.diary.iter().flat_map(|d| &d.entries) {
            if sheet.name == "Ivy" || e.what.kind == Kind::Failed {
                println!("{} {:?}: {}", sheet.name, e.what.kind, e.what.text);
            }
        }
    }
}

const PUPIL: &str = r#"
on("lesson", function(e) print("lesson", e.what) end)
on("refused", function(e) print("refused", e.why) end)
local HOME = { Fenna = { 236.6, -83.2 }, Joris = { 244.6, -74.4 }, Marit = { 236.6, -61.4 }, Roderic = { 250.5, -55.0 }, Elowen = { 236.2, -45.4 } }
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
  local field = place(228, -90)
  local s = nearest("spot", 12, function(s) return s.kind == "hemp" and s.ripe end)
  if s then try("gather", gather(s))
  elseif distance(field) > 3 then go_to(field, { near = 1, within = 30 })
  else wait(2) end
end
local function buy()
  local t = me.trade
  local d = t.deal
  local marit = near("Marit", 3)
  if not d then trade(t.revision, "invite", marit)
  elseif d.active then
    if #d.mine.wants == 0 then trade(t.revision, "request", "T01", 1)
    elseif #d.mine.offer == 0 then trade(t.revision, "offer", slot("Z02"), 1)
    elseif d.theirs.confirmed and not d.mine.confirmed then trade(t.revision, "confirm") end
  end
  wait(0.3)
end
while me.to_learn and #me.to_learn > 0 do
  local gift = nearest("item", 5, function(i) return (i.id == "Z39" or i.id == "H01") and not slot(i.id) end)
  if gift then try("pick up", pick_up(gift)) end
  local what = me.to_learn[1]
  if open("gather") or not slot("Z02") and (open("craft") or open("trade")) then
    hemp()
  elseif what == "cook" then
    near("Fenna", 3)
    if slot("Z39") then try("bread", make("Bread", 1)) else wait(1) end
  elseif what == "craft" then
    local n = 0
    for _, v in me.trade.pack do if v.id == "Z02" then n += v.count end end
    if n < 3 then hemp() else near("Joris", 3) try("rope", make("Hemp rope", 1)) end
  elseif what == "trade" then buy()
  elseif what == "store" then
    local c = me.trade.nearest_chest
    go_to(place(c.x, c.y), { near = 1.8, within = 20 })
    if me.trade.at_chest then trade(me.trade.revision, "deposit", 1, 1) end
    wait(0.5)
  elseif what == "block" then
    local r = person("Roderic")
    if not r or distance(place(254, -55)) > 3 then go_to(place(254, -55), { near = 1, within = 30 })
    elseif not me.weapons or me.weapons.off ~= "block" then
      if slot("H01") then try("buckler", put_on("H01")) end
      wait(0.5)
    else block(r) wait(0.2) end
  elseif what == "roll" then let_go() go_to(place(254, -55), { near = 1, within = 20 }) roll(place(me.at.x - 3, me.at.y)) wait(1)
  elseif what == "hit" then
    local r = near("Roderic", 1.6)
    try("strike", strike(r))
  elseif what == "cast" then
    near("Elowen", 4)
    try("cast", cast("beam", place(me.at.x, me.at.y - 6)))
  end
  wait(0.1)
end
print("all done")
let_go()
go_to(place(261, -38.5), { near = 1.8, within = 30 })
print("bell", ring_bell())
go_to(place(240, -12), { near = 1, within = 40 })
print("outside")
wait(9999)
"#;
/// Waits in the gate and pushes on, whatever the Wardens say.
const STRANGER: &str = r#"
while true do
  if not me.ghost and distance(place(240, -25)) > 0.5 then go_to(place(240, -25), { near = 0.3, within = 5 }) end
  if not me.ghost then walk("up") end
  wait(0.5)
end
"#;

#[test]
fn a_pupil_learns_it_all_rings_the_bell_and_goes() {
    if !alone("a_pupil_learns_it_all_rings_the_bell_and_goes") {
        return;
    }
    let folder = Folder::open("School", "test", true).unwrap();
    folk::plant(&folder, 200).unwrap();
    guest(&folder, "Ivy", bell::WAKE, Some(School::First), PUPIL);
    drop(folder);

    let (mut world, mut server) = open("School");
    assert_eq!(left(&server, "Ivy").unwrap().len(), Step::ALL.len());
    let full = hp(&server, "Ivy");
    let halfway = |s: &Server| left(s, "Ivy").unwrap().len() <= 5;
    let ok = run(&mut world, &mut server, 400, halfway);
    if !ok {
        let who = format!("{:?} at {}", left(&server, "Ivy"), at(&server, "Ivy"));
        world.try_close(&server).unwrap();
        diary("School");
        panic!("{who}");
    }
    let open_then = left(&server, "Ivy");
    world.try_close(&server).unwrap();

    let (mut world, mut server) = open("School");
    assert_eq!(
        left(&server, "Ivy"),
        open_then,
        "the save keeps the lessons"
    );
    let mut least = full;
    let learnt = |s: &Server| {
        least = least.min(hp(s, "Ivy"));
        left(s, "Ivy").is_none()
    };
    let ok = run(&mut world, &mut server, 600, learnt);
    if !ok {
        let who = format!("{:?} at {}", left(&server, "Ivy"), at(&server, "Ivy"));
        world.try_close(&server).unwrap();
        diary("School");
        panic!("{who}");
    }
    assert!(least >= full, "a lesson hurt: {least} of {full}");
    let souls = |s: &Server| {
        let play = s.snapshot().play.as_ref().unwrap();
        play.fighters[id(s, "Ivy")]
            .gear
            .owned(items::index(SOUL).unwrap())
    };
    assert_eq!(souls(&server), SOULS);
    let out = |s: &Server| at(s, "Ivy").distance(vec2(240., -12.)) < 2.;
    assert!(
        run(&mut world, &mut server, 120, out),
        "{}",
        at(&server, "Ivy")
    );
    assert!(hp(&server, "Ivy") >= full, "the Wardens let a graduate go");
    world.try_close(&server).unwrap();

    let (world, server) = open("School");
    assert_eq!((left(&server, "Ivy"), souls(&server)), (None, SOULS));
    world.try_close(&server).unwrap();
}

#[test]
fn a_stranger_in_the_gate_is_warned_and_then_struck_down() {
    if !alone("a_stranger_in_the_gate_is_warned_and_then_struck_down") {
        return;
    }
    let folder = Folder::open("Gate", "test", true).unwrap();
    folk::plant(&folder, 200).unwrap();
    guest(&folder, "Ivy", vec2(240., -15.), None, STRANGER);
    drop(folder);
    let (mut world, mut server) = open("Gate");
    let mut inside = false;
    let mut started = None;
    let dead = |s: &Server| {
        inside |= bell::inside(at(s, "Ivy"));
        if at(s, "Ivy").distance(vec2(240., -25.)) < 3. {
            started.get_or_insert(s.snapshot().tick);
        }
        hp(s, "Ivy") <= 0.
    };
    assert!(
        run(&mut world, &mut server, 60, dead),
        "{}",
        at(&server, "Ivy")
    );
    let patience = server.snapshot().tick - started.unwrap();
    assert!(patience > 3 * 60, "no time to turn back: {patience} ticks");
    assert!(!inside);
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
    let inside = ["Ash", "Birk", "Cole", "Dorn"].map(|n| bell::inside(at(&server, n)));
    assert_eq!(inside, [false, true, true, false]);
}
