//! The people of the game in a disposable world: a sale, a bully and the watch, and what the next
//! opening finds.
#![cfg(feature = "minds")]
use bellward_effects::{
    link::{
        World,
        folk::{self, Role},
        sheet::{Folder, Sheet, peek},
    },
    sim::{Server, items},
};
use bellward_mind::{Draft, Mind};
use glam::Vec2;
use std::{env, fs, process::Command};

/// Runs the test of this name again in a process with a folder of its own.
fn alone(test: &str) -> bool {
    if env::var_os("BELLWARD_VILLAGE_TEST").is_some() {
        return true;
    }
    let root = env::temp_dir().join(format!("bellward-{test}-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let result = Command::new(env::current_exe().unwrap())
        .args(["--include-ignored", "--exact", test, "--nocapture"])
        .env("XDG_DATA_HOME", &root)
        .env("BELLWARD_VILLAGE_TEST", &root)
        .status();
    fs::remove_dir_all(root).unwrap();
    assert!(result.unwrap().success());
    false
}
fn guest(folder: &Folder, name: &str, at: Vec2, kit: &[&str], script: &str) {
    let mut mind = Mind::new(7);
    mind.change(Draft::new(script).unwrap(), "", 0.);
    let mut sheet = Sheet::new(name, 0, kit.iter().map(|s| s.to_string()).collect());
    sheet.start = Some(at);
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
fn count(server: &Server, name: &str, item: &str) -> u16 {
    let play = server.snapshot().play.as_ref().unwrap();
    let f = &play.fighters[id(server, name)];
    f.gear.owned(items::index(item).unwrap())
}
/// Until `done`, at most so many seconds. Tells whether it came to that, and prints all that is said.
fn run(world: &mut World, server: &mut Server, most: u32, done: impl Fn(&Server) -> bool) -> bool {
    let mut told = server.snapshot().tick;
    let mut health: Vec<_> = server.snapshot().actors.iter().map(|a| a.hp).collect();
    for _ in 0..most * 60 {
        let pads = world.before(server);
        server.play_step(pads);
        world.after(server);
        for w in world.bots.spoken.iter().filter(|w| w.tick >= told) {
            let play = server.snapshot().play.as_ref().unwrap();
            println!("{:6} {}: {}", w.tick, play.fighters[w.by].name, w.text);
        }
        let play = server.snapshot().play.as_ref().unwrap();
        for (i, f) in play
            .fighters
            .iter()
            .enumerate()
            .filter(|(_, f)| f.beast.is_none())
        {
            let hp = server.snapshot().actors[i].hp;
            if hp < health[i] {
                println!("{told:6} {} falls to {hp:.0}", f.name);
            }
            health[i] = hp;
        }
        told = server.snapshot().tick;
        if done(server) {
            return true;
        }
    }
    false
}

const CUSTOMER: &str = r#"
local want, pay, many = "A01", "V04", 2
while true do
  local t = me.trade
  local d = t.deal
  local smith = person("Garrick")
  if t.note == "Trade completed" then print("done") wait(999) end
  if not d then
    if smith and smith.seen and distance(smith) < 3.5 then trade(t.revision, "invite", smith)
    elseif smith then go_to(smith, { near = 2, within = 5 }) end
  elseif d.active then
    if #d.mine.wants == 0 then trade(t.revision, "request", want, 1)
    elseif #d.mine.offer < many then
      for _, v in t.pack do
        local there = false
        for _, o in d.mine.offer do there = there or o.slot == v.slot end
        if v.id == pay and not there then trade(t.revision, "offer", v.slot, 1) break end
      end
    elseif d.theirs.confirmed and not d.mine.confirmed then trade(t.revision, "confirm") end
  end
  wait(0.2)
end
"#;

#[test]
fn a_smith_swaps_a_sword_for_iron_and_keeps_shop_after_a_restart() {
    if !alone("a_smith_swaps_a_sword_for_iron_and_keeps_shop_after_a_restart") {
        return;
    }
    let folder = Folder::open("Village", "test", true).unwrap();
    let (came, news) = folk::plant(&folder, 200).unwrap();
    assert_eq!((came.len(), news.len()), (folk::ALL.len(), 0), "{news:?}");
    let smith = folk::find("Garrick").unwrap();
    let door = smith.at + (smith.looks - smith.at).normalize() * 2.;
    guest(&folder, "Ivy", door, &["V04", "V04"], CUSTOMER);
    let (came, _) = folk::plant(&folder, 200).unwrap();
    assert!(came.is_empty(), "nobody comes twice");
    drop(folder);

    let (mut world, mut server) = open("Village");
    let bought = |s: &Server| count(s, "Ivy", "A01") == 1;
    assert!(run(&mut world, &mut server, 60, bought));
    assert_eq!(count(&server, "Ivy", "V04"), 0);
    assert_eq!(count(&server, "Garrick", "V04"), 2);
    // Two iron bars are worth four coins and the sword three, but a new shop has none to give back.
    assert_eq!(count(&server, "Ivy", folk::COIN), 0);
    world.try_close(&server).unwrap();

    let (world, server) = open("Village");
    assert_eq!(count(&server, "Garrick", "A01"), 2, "no second first day");
    world.try_close(&server).unwrap();
    for sheet in peek("Village").unwrap().iter().filter(|s| s.planted) {
        for e in sheet.diary.iter().flat_map(|d| &d.entries) {
            assert_ne!(e.what.kind, bellward_gate::Kind::Failed, "{}", e.what.text);
        }
    }
}

const VICTIM: &str = r#"
on("hurt", function(e)
  if e.by and distance(e.by) < 2 then strike(e.by) end
end)
wait(999)
"#;
const BULLY: &str = r#"
while true do
  local p = person("Reed")
  if me.ghost then wait(999) end
  if p and p.seen and not p.down then
    follow(p, 1.2)
    if distance(p) < 1.8 then strike(p) end
  end
  wait(1)
end
"#;

#[test]
fn the_watch_warns_a_bully_then_strikes_and_leaves_the_victim_alone() {
    if !alone("the_watch_warns_a_bully_then_strikes_and_leaves_the_victim_alone") {
        return;
    }
    for i in 0..4 {
        let name = format!("Watch{i}");
        let folder = Folder::open(&name, "test", true).unwrap();
        folk::plant(&folder, 200).unwrap();
        let post = folk::find("Aldous").unwrap();
        guest(
            &folder,
            "Reed",
            post.at + Vec2::new(3., 1.),
            &["K04", "L04", "J04"],
            VICTIM,
        );
        guest(
            &folder,
            "Thorn",
            post.at + Vec2::new(3., 1.) + Vec2::from_angle(i as f32 * 1.57) * 1.1,
            &["B01"],
            BULLY,
        );
        drop(folder);
        let (mut world, mut server) = open(&name);
        let hp = |s: &Server| s.snapshot().actors[id(s, "Reed")].hp;
        // The knife of the bully takes 11. Whatever takes more is the sword of a guard.
        let last = std::cell::Cell::new(hp(&server));
        let spared = std::cell::Cell::new(true);
        // Once the watch has it, a red mark is gone again with the first death.
        let mark =
            |s: &Server| s.snapshot().play.as_ref().unwrap().fighters[id(s, "Thorn")].reputation;
        assert!(run(&mut world, &mut server, 10, |s| mark(s) < 0));
        let down = |s: &Server| {
            let now = hp(s);
            spared.set(spared.get() && last.replace(now) - now < 20.);
            s.snapshot().actors[id(s, "Thorn")].hp <= 0.
        };
        assert!(run(&mut world, &mut server, 60, down), "the bully got away");
        // Nobody goes for the one who only hit back.
        assert!(spared.get(), "a guard hit the victim");
        let left = hp(&server);
        assert!(left > 0.);
        run(&mut world, &mut server, 10, |_| false);
        assert!(hp(&server) >= left);
        let play = server.snapshot().play.as_ref().unwrap();
        for guard in folk::ALL.iter().filter(|f| f.role == Role::Guard) {
            let f = &play.fighters[id(&server, &guard.name)];
            assert!(f.reputation >= 0, "{} has {}", guard.name, f.reputation);
        }
        world.try_close(&server).unwrap();
    }
}

/// A delivery lies in the chest until the shopkeeper has walked there and back.
#[test]
fn a_shopkeeper_fetches_new_goods_from_the_chest() {
    if !alone("a_shopkeeper_fetches_new_goods_from_the_chest") {
        return;
    }
    let folder = Folder::open("Stock", "test", true).unwrap();
    folk::plant(&folder, 200).unwrap();
    drop(folder);
    let (mut world, mut server) = open("Stock");
    // The shop on the island in the sky has its goods at once, see `link::folk`.
    let shops = folk::ALL.iter().filter(|f| f.role == Role::Shop);
    let shops: Vec<_> = shops.filter(|f| !f.schools()).collect();
    for shop in &shops {
        let i = id(&server, &shop.name);
        let f = &mut server.stage().1.fighters[i];
        f.gear.pack.retain(|t| t.item != shop.sell[0].item);
        f.trade.chest.clear();
        shop.deliver(f);
        assert!(!f.trade.chest.is_empty(), "{}", shop.name);
    }
    let back = |s: &Server| {
        shops.iter().all(|shop| {
            let i = id(s, &shop.name);
            let f = &s.snapshot().play.as_ref().unwrap().fighters[i];
            let home = s.snapshot().actors[i].at.distance(shop.at) < 1.5;
            home && f.trade.chest.is_empty()
                && f.gear.pack.iter().any(|t| t.item == shop.sell[0].item)
        })
    };
    let done = run(&mut world, &mut server, 150, back);
    for shop in &shops {
        let i = id(&server, &shop.name);
        let left = server.snapshot().play.as_ref().unwrap().fighters[i]
            .trade
            .chest
            .len();
        println!(
            "{}: {left} left, at {}",
            shop.name,
            server.snapshot().actors[i].at
        );
    }
    assert!(done);
    world.try_close(&server).unwrap();
}

/// How long a tick takes with everybody of the game at work and nobody else there.
#[test]
#[ignore = "a measure, run by hand"]
fn cost() {
    if !alone("cost") {
        return;
    }
    let folder = Folder::open("Cost", "test", true).unwrap();
    folk::plant(&folder, 200).unwrap();
    drop(folder);
    let (mut world, mut server) = open("Cost");
    run(&mut world, &mut server, 5, |_| false);
    let start = std::time::Instant::now();
    run(&mut world, &mut server, 60, |_| false);
    println!(
        "{:.3} ms a tick",
        start.elapsed().as_secs_f64() * 1000. / 3600.
    );
    world.try_close(&server).unwrap();
}

/// Comes down the road to Gorm, pays him with what it has, and walks through both gates.
const TRAVELER: &str = r#"
local paid = false
while not paid do
  local t = me.trade
  local d = t.deal
  local boss = person("Gorm")
  if t.note == "Trade completed" then paid = true
  elseif not d then
    if boss and boss.seen and distance(boss) < 3.8 then trade(t.revision, "invite", boss)
    else go_to(place(105.3, -268.6), { near = 0.5, within = 5 }) end
  elseif d.active then
    local given, next = 0, nil
    for _, v in t.pack do
      local there = 0
      for _, o in d.mine.offer do if o.slot == v.slot then there = o.count end end
      given += there
      if v.id == "PAY" and there == 0 then next = next or v end
    end
    if given < 2 and next then trade(t.revision, "offer", next.slot, math.min(2, next.count))
    elseif d.theirs.confirmed and not d.mine.confirmed then trade(t.revision, "confirm") end
  end
  wait(0.2)
end
wait(1)
while distance(place(72, -299)) > 2 do go_to(place(72, -299), { near = 1, within = 60 }) wait(0.2) end
print("through")
wait(999)
"#;
const RUNNER: &str = r#"
while not me.ghost and distance(place(72, -299)) > 2 do
  go_to(place(72, -299), { near = 1, run = true, within = 60 })
  wait(0.2)
end
go_to(place(30, -318), { near = 1, run = true, within = 60 })
wait(999)
"#;
fn fort(name: &str, guests: &[(&str, Vec2, &[&str], &str)]) -> (World, Server) {
    let folder = Folder::open(name, "test", true).unwrap();
    folk::plant(&folder, 200).unwrap();
    for (name, at, kit, script) in guests {
        guest(&folder, name, *at, kit, script);
    }
    drop(folder);
    open(name)
}
fn health(s: &Server, name: &str) -> f32 {
    s.snapshot().actors[id(s, name)].hp
}
fn outlaws() -> impl Iterator<Item = &'static folk::Folk> {
    held(Vec2::new(91.6, -280.4))
}
/// The outlaws of the fort around that place.
fn held(middle: Vec2) -> impl Iterator<Item = &'static folk::Folk> {
    let all = folk::ALL.iter().filter(|f| f.role == Role::Outlaw);
    all.filter(move |f| f.at.distance(middle) < 20.)
}

#[test]
fn the_toll_is_paid_once_in_coins_or_goods_and_the_way_is_free() {
    if !alone("the_toll_is_paid_once_in_coins_or_goods_and_the_way_is_free") {
        return;
    }
    for (name, pay) in [("Coins", folk::COIN), ("Iron", "V04")] {
        let script = TRAVELER.replace("PAY", pay);
        let bystander = Vec2::new(111., -259.);
        let (mut world, mut server) = fort(
            name,
            &[
                ("Ivy", Vec2::new(109.5, -254.), &[pay, pay], &script),
                ("Reed", bystander, &[], "wait(9999)"),
            ],
        );
        let through = |s: &Server| {
            s.snapshot().actors[id(s, "Ivy")]
                .at
                .distance(Vec2::new(72., -299.))
                < 3.
        };
        assert!(run(&mut world, &mut server, 120, through), "{name}");
        assert_eq!(health(&server, "Ivy"), 100., "{name}");
        assert_eq!(
            health(&server, "Reed"),
            100.,
            "outside is nobody's business"
        );
        assert_eq!(count(&server, "Ivy", pay), 0);
        let has = count(&server, "Gorm", pay);
        assert!(has >= 2, "{has}");
        world.try_close(&server).unwrap();
    }
}
#[test]
fn whoever_runs_through_the_fort_without_paying_is_hunted() {
    if !alone("whoever_runs_through_the_fort_without_paying_is_hunted") {
        return;
    }
    let (mut world, mut server) = fort(
        "Runner",
        &[("Thorn", Vec2::new(109.5, -254.), &["K01", "L01"], RUNNER)],
    );
    let done = |s: &Server| {
        let at = s.snapshot().actors[id(s, "Thorn")].at;
        health(s, "Thorn") <= 0. || at.distance(Vec2::new(30., -318.)) < 3.
    };
    assert!(run(&mut world, &mut server, 60, done));
    println!("Thorn has {}", health(&server, "Thorn"));
    assert!(health(&server, "Thorn") < 80.);
    // Afterwards all go back to their places.
    run(&mut world, &mut server, 45, |_| false);
    for f in outlaws() {
        let at = server.snapshot().actors[id(&server, &f.name)].at;
        let near = [f.at].iter().chain(&f.posts).any(|p| p.distance(at) < 8.);
        assert!(near, "{} is at {at}", f.name);
    }
    world.try_close(&server).unwrap();
}
/// Raiders with long blades: each strikes only where none of the others stands in the sweep.
const RAIDER: &str = r#"
local WAY, at = { place(91.6, -280.4), place(78, -293), place(105, -268) }, 1
local function spares(foe)
  local fx, fy = foe.at.x - me.at.x, foe.at.y - me.at.y
  for _, p in view.others do
    if string.sub(p.name, 1, 4) == "Raid" and not p.ghost and not p.down and distance(p) < 2.6
      and (p.at.x - me.at.x) * fx + (p.at.y - me.at.y) * fy > -0.2 then return false end
  end
  return true
end
local over = false
while true do
  local foe = nearest("person", 26, function(p) return string.sub(p.name, 1, 4) ~= "Raid" end)
  over = over or me.ghost ~= nil and me.ghost ~= false or distance(WAY[1]) > 100
  if over then wait(9999)
  elseif foe then
    if distance(foe) > 1.75 then follow(foe, 1.4, { run = true })
    elseif spares(foe) then stop() strike(foe)
    else circle(foe, 1.5) wait(0.2) end
  elseif go_to(WAY[at], { near = 2, run = true, within = 3 }) then at = at % #WAY + 1 end
  wait(0.1)
end
"#;
#[test]
fn a_taken_fort_gives_up_its_goods_and_is_held_again_later() {
    if !alone("a_taken_fort_gives_up_its_goods_and_is_held_again_later") {
        return;
    }
    // Five beginners win only by luck, even in the best armour. Eight have enough to spare.
    let names = [
        "RaidA", "RaidB", "RaidC", "RaidD", "RaidE", "RaidF", "RaidG", "RaidH",
    ];
    let kit = ["A05", "H05", "J05", "K05", "L05", "M05"];
    let guests: Vec<_> = (names.iter().enumerate())
        .map(|(i, n)| (*n, Vec2::new(108. + i as f32, -254.), &kit[..], RAIDER))
        .collect();
    let (mut world, mut server) = fort("Raid", &guests);
    let down = |s: &Server| outlaws().filter(|f| health(s, &f.name) <= 0.).count();
    let mark =
        |s: &Server, n: &str| s.snapshot().play.as_ref().unwrap().fighters[id(s, n)].reputation;
    assert!(run(&mut world, &mut server, 240, |s| down(s) == 6));
    let left = names.iter().filter(|n| health(&server, n) > 0.).count();
    println!(
        "{left} raiders left, marks {:?}",
        names.map(|n| mark(&server, n))
    );
    // One of them may have hit a friend, but outlaws cost nobody a mark.
    assert!(names.iter().any(|n| mark(&server, n) > 0));
    assert!(outlaws().all(|f| mark(&server, &f.name) == -3));
    let play = server.snapshot().play.as_ref().unwrap();
    let iron = items::index("V04").unwrap();
    let lying = play.items.iter().filter(|l| l.item == iron);
    println!("{} iron on the ground", lying.count());
    assert!(play.items.iter().any(|l| l.item == iron));
    assert_eq!(count(&server, "Gorm", "V04"), 0);
    // Whoever took the fort goes home.
    for n in names {
        let i = id(&server, n);
        server.stage().0[i].at = Vec2::new(50.6, 2.4);
    }
    run(&mut world, &mut server, 240, |_| false);
    assert_eq!(down(&server), 6, "too early");
    assert!(run(&mut world, &mut server, 400, |s| down(s) == 0));
    run(&mut world, &mut server, 30, |_| false);
    for f in outlaws() {
        let i = id(&server, &f.name);
        let fighter = &server.snapshot().play.as_ref().unwrap().fighters[i];
        assert!(fighter.outlaw && fighter.reputation == -3);
        let at = server.snapshot().actors[i].at;
        assert!(at.distance(f.at) < 16., "{} is at {at}", f.name);
        let armed = fighter.gear.owned(items::index(f.kit[0]).unwrap());
        assert_eq!(armed, 1, "{}", f.name);
    }
    world.try_close(&server).unwrap();
}

/// Two enemies side by side do not cover each other.
#[test]
fn outlaws_bring_down_two_enemies_who_stand_close_together() {
    if !alone("outlaws_bring_down_two_enemies_who_stand_close_together") {
        return;
    }
    // Here two raiders once stood for ever among outlaws who did not strike.
    let middle = Vec2::new(89.74, -278.38);
    let kit = ["A05", "H05", "J05", "K05", "L05", "M05"];
    for archers in [false, true] {
        let guests = [0.7_f32, 0.7 + std::f32::consts::PI]
            .map(|turn| middle + Vec2::from_angle(turn) * 0.41)
            .into_iter()
            .zip(["Thorn", "Reed"])
            .map(|(at, name)| (name, at, &kit[..], "wait(9999)"));
        let (mut world, mut server) = fort(&format!("Pair{archers}"), &guests.collect::<Vec<_>>());
        for (i, name) in ["Ragna", "Skadi"].into_iter().enumerate() {
            if !archers {
                let archer = id(&server, name);
                server.stage().0[archer].at = Vec2::new(50.6, 2.4 + i as f32);
            }
        }
        let both = |s: &Server| health(s, "Thorn") <= 0. && health(s, "Reed") <= 0.;
        let done = run(&mut world, &mut server, 30, both);
        let left = ["Thorn", "Reed"].map(|n| health(&server, n));
        assert!(done, "archers {archers}: {left:?} are left");
        world.try_close(&server).unwrap();
    }
}
/// Who has paid, and who stands outside, each beside an enemy.
#[test]
fn outlaws_spare_whoever_gave_no_reason_beside_an_enemy() {
    if !alone("outlaws_spare_whoever_gave_no_reason_beside_an_enemy") {
        return;
    }
    let middle = Vec2::new(91.6, -280.4);
    let script = (TRAVELER.replace("PAY", folk::COIN)).replace("72, -299", "91.6, -280.4");
    let gate = Vec2::new(0.757, 0.653);
    let kit = ["A05", "H05", "J05", "K05", "L05", "M05"];
    let (mut world, mut server) = fort(
        "Beside",
        &[
            ("Ivy", Vec2::new(109.5, -254.), &[folk::COIN; 2], &script),
            ("Reed", Vec2::new(111., -259.), &[], "wait(9999)"),
            ("Thorn", Vec2::new(112., -250.), &kit, "wait(9999)"),
        ],
    );
    let there = |s: &Server| s.snapshot().actors[id(s, "Ivy")].at.distance(middle) < 2.5;
    assert!(run(&mut world, &mut server, 120, there));
    // Whoever still walks may walk into a blade.
    run(&mut world, &mut server, 3, |_| false);
    let [ivy, thorn] = ["Ivy", "Thorn"].map(|n| id(&server, n));
    let by_ivy = server.snapshot().actors[ivy].at + Vec2::X;
    server.stage().0[thorn].at = by_ivy;
    let down = |s: &Server| health(s, "Thorn") <= 0.;
    let fell = run(&mut world, &mut server, 30, down);
    assert!(fell, "beside Ivy {} is left", health(&server, "Thorn"));
    assert_eq!(health(&server, "Ivy"), 100.);

    let (mut world, mut server) = {
        world.try_close(&server).unwrap();
        let guests = [
            ("Reed", middle + gate * 12.3, &[][..], "wait(9999)"),
            ("Thorn", middle + gate * 10.9, &kit[..], "wait(9999)"),
        ];
        fort("Outside", &guests)
    };
    let fell = run(&mut world, &mut server, 30, down);
    assert!(fell, "beside Reed {} is left", health(&server, "Thorn"));
    assert_eq!(health(&server, "Reed"), 100.);
    world.try_close(&server).unwrap();
}

const STRIKER: &str = r#"
while not me.ghost do
  local p = person("PREY")
  if p and p.seen and not p.down and distance(p) < 2.2 then strike(p) end
  wait(0.4)
end
wait(9999)
"#;
fn watch() -> impl Iterator<Item = &'static folk::Folk> {
    folk::ALL.iter().filter(|f| f.role == Role::Guard)
}
#[test]
fn guards_bring_down_two_attackers_who_stand_close_together() {
    if !alone("guards_bring_down_two_attackers_who_stand_close_together") {
        return;
    }
    let post = folk::find("Aldous").unwrap();
    let script = STRIKER.replace("PREY", "Aldous");
    let middle = post.at + Vec2::X;
    let kit = ["B01", "H05", "J05", "K05", "L05", "M05"];
    for mark in [0, 2] {
        let guests = [
            ("Thorn", middle + Vec2::Y * 0.41, &kit[..], script.as_str()),
            ("Birch", middle - Vec2::Y * 0.41, &kit[..], script.as_str()),
        ];
        let (mut world, mut server) = fort(&format!("Two{mark}"), &guests);
        for name in ["Thorn", "Birch"] {
            let i = id(&server, name);
            server.stage().1.fighters[i].reputation = mark;
        }
        let marks = |s: &Server| {
            watch()
                .map(|f| (reputation(s, &f.name), &f.name))
                .collect::<Vec<_>>()
        };
        let before = marks(&server);
        let both = |s: &Server| health(s, "Thorn") <= 0. && health(s, "Birch") <= 0.;
        let done = run(&mut world, &mut server, 30, both);
        let left = ["Thorn", "Birch"].map(|n| health(&server, n));
        for (old, new) in before
            .iter()
            .zip(marks(&server))
            .filter(|(a, b)| a.0 != b.0)
        {
            println!(
                "MARKS attackers at {mark}: {} {} to {}",
                new.1, old.0, new.0
            );
        }
        println!("MARKS attackers at {mark}: {left:?} are left");
        for (old, name) in &before {
            let now = reputation(&server, name);
            assert!(now >= *old, "attackers at {mark}: {name} {old} to {now}");
        }
        assert!(done, "attackers at {mark}: {left:?} are left");
        world.try_close(&server).unwrap();
    }
}
/// Side by side in front of a guard each of them stands in the way of the blow at the other.
#[test]
fn a_guard_strikes_at_two_attackers_side_by_side() {
    if !alone("a_guard_strikes_at_two_attackers_side_by_side") {
        return;
    }
    let far = folk::find("Aldous").unwrap().at + Vec2::X * 4.;
    let script = STRIKER.replace("PREY", "Aldous");
    let kit = ["B01", "H05", "J05", "K05", "L05", "M05"];
    let guests = [
        ("Thorn", far, &kit[..], script.as_str()),
        ("Birch", far + Vec2::X * 2., &kit[..], script.as_str()),
    ];
    let (mut world, mut server) = fort("Side", &guests);
    run(&mut world, &mut server, 2, |_| false);
    let [guard, thorn, birch] = ["Aldous", "Thorn", "Birch"].map(|n| id(&server, n));
    let at = server.snapshot().actors[guard].at;
    let out = (far - at).normalize();
    for (who, side) in [(thorn, 0.38), (birch, -0.38)] {
        server.stage().0[who].at = at + out + out.perp() * side;
    }
    let one = |s: &Server| health(s, "Thorn") <= 0. || health(s, "Birch") <= 0.;
    let fell = run(&mut world, &mut server, 30, one);
    let left = ["Thorn", "Birch"].map(|n| health(&server, n));
    assert!(fell, "{left:?} are left");
    world.try_close(&server).unwrap();
}
/// Saved before there was a seal: one guard has a full pack, one lies in its grave.
#[test]
fn guards_of_an_older_world_get_one_seal_each_and_keep_it() {
    if !alone("guards_of_an_older_world_get_one_seal_each_and_keep_it") {
        return;
    }
    let seal = items::index(items::SEAL).unwrap();
    let guests = [("Reed", Vec2::new(111., -259.), &[][..], "wait(9999)")];
    let (mut world, mut server) = fort("Older", &guests);
    let names: Vec<_> = watch().map(|f| f.name.as_str()).collect();
    let (full, dead) = (id(&server, names[0]), id(&server, names[1]));
    let (actors, play) = server.stage();
    for f in &mut play.fighters {
        f.gear.pack.retain(|t| t.item != seal);
    }
    let log = items::Thing::new(items::index("U05").unwrap());
    play.fighters[full].gear.pack = vec![log; items::PACK_SLOTS];
    actors[dead].hp = 0.;
    let grave = |s: &Server, i: usize| {
        let play = s.snapshot().play.as_ref().unwrap();
        play.graves.iter().any(|g| g.owner == i)
    };
    assert!(run(&mut world, &mut server, 120, |s| grave(s, dead)));
    world.try_close(&server).unwrap();
    for round in 0..3 {
        let (mut world, mut server) = open("Older");
        run(&mut world, &mut server, 2, |_| false);
        if round == 2 {
            let risen = |s: &Server| s.snapshot().actors[dead].hp > 0.;
            assert!(run(&mut world, &mut server, 600, risen));
        }
        assert_eq!(grave(&server, dead), round < 2);
        let play = server.snapshot().play.as_ref().unwrap();
        for (i, f) in play.fighters.iter().enumerate() {
            let guard = names.contains(&f.name.as_str());
            let hope = u16::from(guard && !grave(&server, i));
            assert_eq!(f.gear.count(seal), hope, "{} in round {round}", f.name);
            assert!(f.gear.pack.len() <= items::PACK_SLOTS);
        }
        let f = &play.fighters[id(&server, names[0])];
        let logs = f.gear.pack.iter().chain(&f.trade.owed);
        let logs = logs.filter(|t| t.info().id == "U05").count();
        assert_eq!(logs, items::PACK_SLOTS, "round {round}");
        world.try_close(&server).unwrap();
    }
}

/// Whoever comes in by either way is hunted, and whoever stays away is not.
fn both_ways_are_guarded(
    name: &str,
    middle: Vec2,
    count: usize,
    goal: Vec2,
    away: Vec2,
    ways: [(Vec2, Vec2); 2],
) {
    if !alone(name) {
        return;
    }
    let walk = format!(
        "go_to(place({}, {}), {{ near = 1.5, within = 60 }}) wait(9999)",
        goal.x, goal.y
    );
    for (way, (from, gap)) in ["First", "Second"].into_iter().zip(ways) {
        let guests = [
            ("Moss", from, &["K05", "L05", "J05"][..], walk.as_str()),
            ("Reed", away, &[], "wait(9999)"),
        ];
        let (mut world, mut server) = fort(way, &guests);
        assert_eq!(held(middle).count(), count);
        let at = |s: &Server| s.snapshot().actors[id(s, "Moss")].at;
        assert!(
            run(&mut world, &mut server, 30, |s| at(s).distance(gap) < 2.),
            "{way}: {}",
            at(&server)
        );
        let hurt = |s: &Server| health(s, "Moss") <= 0.;
        assert!(run(&mut world, &mut server, 60, hurt), "{way}");
        assert_eq!(health(&server, "Reed"), 100., "{way}");
        run(&mut world, &mut server, 30, |_| false);
        for f in held(middle) {
            let now = server.snapshot().actors[id(&server, &f.name)].at;
            let near = [f.at].iter().chain(&f.posts).any(|p| p.distance(now) < 3.);
            assert!(near, "{} is at {now}", f.name);
        }
        world.try_close(&server).unwrap();
    }
}
#[test]
fn both_ways_into_frost_keep_are_open_and_guarded() {
    both_ways_are_guarded(
        "both_ways_into_frost_keep_are_open_and_guarded",
        Vec2::new(28., -368.),
        8,
        Vec2::new(27., -363.6),
        Vec2::new(16., -338.),
        [
            (Vec2::new(19.5, -345.), Vec2::new(25.3, -357.1)),
            (Vec2::new(50., -361.), Vec2::new(38.9, -365.3)),
        ],
    );
}
#[test]
fn both_ways_into_ember_fort_are_open_and_guarded() {
    both_ways_are_guarded(
        "both_ways_into_ember_fort_are_open_and_guarded",
        Vec2::new(-294., -147.),
        6,
        Vec2::new(-292.8, -143.1),
        Vec2::new(-300., -118.),
        [
            (Vec2::new(-291.5, -124.), Vec2::new(-292.8, -135.9)),
            (Vec2::new(-286.5, -167.), Vec2::new(-289.4, -157.2)),
        ],
    );
}
#[test]
fn both_ways_into_the_sunken_fort_are_open_and_guarded() {
    both_ways_are_guarded(
        "both_ways_into_the_sunken_fort_are_open_and_guarded",
        Vec2::new(-326., 135.),
        6,
        Vec2::new(-327., 137.5),
        Vec2::new(-300., 121.),
        [
            (Vec2::new(-318., 153.), Vec2::new(-322.6, 144.)),
            (Vec2::new(-350., 136.), Vec2::new(-338., 135.)),
        ],
    );
}

const VISITOR: &str = r#"
local keeper, want, price = "KEEPER", "WANT", PRICE
while true do
  local t = me.trade
  local d = t.deal
  local shop = person(keeper)
  if t.note == "Trade completed" then break end
  if not d then
    if shop and shop.seen and distance(shop) < 3.5 then trade(t.revision, "invite", shop)
    else go_to(place(AT), { near = 2, within = 60 }) end
  elseif d.active then
    if #d.mine.wants == 0 then trade(t.revision, "request", want, 1)
    elseif #d.mine.offer == 0 then
      for _, v in t.pack do
        if v.id == "Z49" then trade(t.revision, "offer", v.slot, price) break end
      end
    elseif d.theirs.confirmed and not d.mine.confirmed then trade(t.revision, "confirm") end
  end
  wait(0.2)
end
while distance(place(-429.6, 51.2)) > 1 do
  go_to(place(-429.6, 51.2), { near = 0.6, within = 60 })
  wait(0.2)
end
wait(9999)
"#;

/// Stilltown stands on posts in the water. Both ways onto its boards lead to both shops and the chest.
#[test]
fn both_ways_into_stilltown_lead_to_its_shops_and_its_chest() {
    if !alone("both_ways_into_stilltown_lead_to_its_shops_and_its_chest") {
        return;
    }
    let script = |keeper: &str, want: &str, price: u16| {
        let at = folk::find(keeper).unwrap().at;
        VISITOR
            .replace("KEEPER", keeper)
            .replace("WANT", want)
            .replace("PRICE", &price.to_string())
            .replace("AT", &format!("{}, {}", at.x, at.y))
    };
    let (west, east) = (script("Bastian", "U01", 1), script("Nerys", "T01", 2));
    let coins = [folk::COIN; 2];
    let guests = [
        ("West", Vec2::new(-450., 47.), &coins[..1], west.as_str()),
        ("East", Vec2::new(-401., 50.), &coins[..], east.as_str()),
    ];
    let (mut world, mut server) = fort("Stilltown", &guests);
    let chest = Vec2::new(-429.6, 49.6);
    for (name, item) in [("West", "U01"), ("East", "T01")] {
        let done = |s: &Server| {
            let at = s.snapshot().actors[id(s, name)].at;
            count(s, name, item) == 1 && at.distance(chest) < 2.8
        };
        let came = run(&mut world, &mut server, 150, done);
        let i = id(&server, name);
        let a = &server.snapshot().actors[i];
        assert!(came, "{name} is at {}, {}", a.at, a.lift);
        assert_eq!(count(&server, name, folk::COIN), 0, "{name}");
        assert_eq!(health(&server, name), 100., "{name}");
        let play = server.snapshot().play.as_ref().unwrap();
        assert_eq!(play.fighters[i].depth, 0., "{name} stands in the water");
    }
    world.try_close(&server).unwrap();
}

const KILLER: &str = r#"
while true do
  local prey = person("PREY")
  if not prey or prey.down or prey.ghost then break end
  if distance(prey) < 1.75 then strike(prey) else follow(prey, 1.4) end
  wait(0.2)
end
while true do
  local t = me.trade
  local d = t.deal
  local shop = person("KEEPER")
  if t.note == "Trade completed" then break end
  if not d then
    if shop and shop.seen and distance(shop) < 3.5 then trade(t.revision, "invite", shop)
    else go_to(place(AT), { near = 2, within = 60 }) end
  elseif d.active then
    if #d.mine.wants == 0 then trade(t.revision, "request", "WANT", 1)
    elseif #d.mine.offer == 0 then
      for _, v in t.pack do
        if v.id == "Z49" then trade(t.revision, "offer", v.slot, 1) break end
      end
    elseif d.theirs.confirmed and not d.mine.confirmed then trade(t.revision, "confirm") end
  end
  wait(0.2)
end
wait(9999)
"#;

fn reputation(s: &Server, name: &str) -> i8 {
    s.snapshot().play.as_ref().unwrap().fighters[id(s, name)].reputation
}

/// Honest shops turn murderers away and say who does not.
#[test]
fn a_murderer_can_only_trade_with_the_smugglers() {
    if !alone("a_murderer_can_only_trade_with_the_smugglers") {
        return;
    }
    let script = |prey: &str, keeper: &str, want: &str| {
        let folk = folk::find(keeper).unwrap();
        let at = folk.at + (folk.looks - folk.at).normalize() * 2.8;
        KILLER
            .replace("PREY", prey)
            .replace("KEEPER", keeper)
            .replace("WANT", want)
            .replace("AT", &format!("{}, {}", at.x, at.y))
    };
    let (town, cove) = (
        script("Lamb", "Perrin", "T42"),
        script("Dove", "Dario", "T38"),
    );
    let kit = ["A05", folk::COIN];
    let (meadow, beach) = (Vec2::new(98., -170.), Vec2::new(-68., 147.));
    let guests = [
        ("Wolf", meadow, &kit[..], town.as_str()),
        ("Lamb", meadow + Vec2::X * 2., &[][..], "wait(9999)"),
        ("Shark", beach, &kit[..], cove.as_str()),
        ("Dove", beach + Vec2::X * 2., &[][..], "wait(9999)"),
    ];
    let (mut world, mut server) = fort("Cove", &guests);
    let bought = |s: &Server| count(s, "Shark", "T38") == 1;
    assert!(run(&mut world, &mut server, 90, bought));
    assert!(reputation(&server, "Shark") <= -2);
    let refused = std::cell::Cell::new(false);
    for _ in 0..60 {
        run(&mut world, &mut server, 1, |_| false);
        let said = world.bots.spoken.iter();
        refused.set(
            refused.get()
                || said
                    .into_iter()
                    .any(|w| w.text.contains("red mark on you, Wolf")),
        );
    }
    assert!(refused.get() && reputation(&server, "Wolf") <= -2);
    assert_eq!(count(&server, "Wolf", "T42"), 0);
    assert_eq!(count(&server, "Wolf", folk::COIN), 1);
    world.try_close(&server).unwrap();
}
