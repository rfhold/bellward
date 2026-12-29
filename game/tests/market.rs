//! A disposable saved world with two independent Luau traders.
#![cfg(feature = "minds")]
use bellward_effects::{
    link::{
        World,
        facts::Facts,
        sheet::{Folder, Ground, Sheet, peek},
    },
    sim::{items, start::START},
};
use bellward_mind::{Draft, Mind};
use glam::Vec2;
use std::{env, fs, process::Command};

const BARTER: &str = r#"
while true do
  local t = me.trade
  local d = t.deal
  if t.note == "Trade completed" then break end
  if not d then
    if buyer then
      local seller = person("Rowan")
      if seller and seller.seen then trade(t.revision, "invite", seller) end
    end
  elseif not d.active then
    if d.incoming then trade(t.revision, "accept") end
  elseif #d.mine.offer == 0 then
    for _,v in t.pack do
      if v.id == give then trade(t.revision, "offer", v.slot, 1) break end
    end
  elseif #d.mine.wants == 0 then
    trade(t.revision, "request", want, 1)
  elseif not d.mine.confirmed and #d.theirs.offer == 1 and d.theirs.offer[1].id == want then
    trade(t.revision, "confirm")
  end
  wait(0.15)
end
wait(999)
"#;

#[test]
fn shop() {
    rehearse("shop", false);
}

#[test]
#[ignore = "thirty saved scripts in a temporary island world"]
fn settlement() {
    rehearse("settlement", true);
}

fn rehearse(test: &str, mixed: bool) {
    let root = env::temp_dir().join(format!("bellward-{test}-{}", std::process::id()));
    let Some(dir) = env::var_os("BELLWARD_SHOP_TEST") else {
        fs::create_dir(&root).unwrap();
        let result = Command::new(env::current_exe().unwrap())
            .args(["--include-ignored", "--exact", test, "--nocapture"])
            .env("XDG_DATA_HOME", &root)
            .env("BELLWARD_SHOP_TEST", &root)
            .status();
        fs::remove_dir_all(root).unwrap();
        assert!(result.unwrap().success());
        return;
    };
    assert_eq!(env::var_os("XDG_DATA_HOME").unwrap(), dir);
    assert!(fs::read_dir(&dir).unwrap().next().is_none());
    let folder = Folder::open("MarketTest", "test", true).unwrap();
    let race = mixed.then(|| populate(&folder));
    folder
        .save_ground(&Ground {
            seed: 731,
            race,
            ..Default::default()
        })
        .unwrap();
    for (i, (name, give, want)) in [("Rowan", "V04", "Z49"), ("Ivy", "Z49", "V04")]
        .into_iter()
        .enumerate()
    {
        let script = format!(
            "local buyer, give, want = {}, '{give}', '{want}'\n{BARTER}",
            i == 1
        );
        let mut mind = Mind::new(i as u64);
        mind.change(Draft::new(&script).unwrap(), "", 0.);
        let mut sheet = Sheet::new(name, i, vec![give.into()]);
        sheet.start = Some(START + Vec2::X * i as f32 * 1.5);
        sheet.script = Some(mind.save(0.));
        folder.save(&sheet).unwrap();
    }
    drop(folder);
    let log = std::path::Path::new(&dir).join("events.jsonl");
    let (mut world, mut server) =
        World::open_to("MarketTest", "test", 0, false, Some(1000)).unwrap();
    world.bots.hands = 2;
    let mut facts = Facts::create(&log, &mut server).unwrap();
    for _ in 0..600 {
        let pads = world.before(&server);
        facts.step(&mut server, &pads).unwrap();
        world.after(&mut server);
    }
    if mixed {
        let standing = world.standing().unwrap();
        assert_eq!(standing.teams.len(), 2);
        assert_eq!(standing.top, 750);
        for team in &standing.teams {
            println!("{}: {} points", team.team.name, team.points);
        }
    }
    world.try_close(&server).unwrap();
    facts.finish(&mut server).unwrap();
    let saved = peek("MarketTest").unwrap();
    assert_eq!(saved.len(), if mixed { 30 } else { 2 });
    for sheet in saved {
        for e in sheet.diary.iter().flat_map(|d| &d.entries) {
            assert_ne!(e.what.kind, bellward_gate::Kind::Failed, "{}", e.what.text);
        }
    }
    let data = fs::read_to_string(log).unwrap();
    let events = data
        .lines()
        .filter(|l| l.contains("\"trade\""))
        .collect::<Vec<_>>();
    assert_eq!(data.matches("Trade completed").count(), 2, "{events:?}");
    let (world, server) = World::open_to("MarketTest", "test", 0, false, Some(1000)).unwrap();
    for (name, item) in [("Rowan", "Z49"), ("Ivy", "V04")] {
        let f = server
            .snapshot()
            .play
            .as_ref()
            .unwrap()
            .fighters
            .iter()
            .find(|f| f.name == name)
            .unwrap();
        assert_eq!(f.gear.owned(items::index(item).unwrap()), 1);
        assert!(f.trade.deal.is_none());
    }
    world.try_close(&server).unwrap();
}

fn populate(folder: &Folder) -> bellward_effects::link::race::Race {
    use bellward_effects::{link::race::Race, sim::HUMANS};
    let mut race = Race::default();
    let mut i = 2;
    for (group, size, program) in [
        (
            "Market",
            4,
            "local p=nearest('spot',30,function(v) return v.ripe and v.can end) if p then gather(p,{within=5}) end",
        ),
        (
            "Shore",
            4,
            "local p=nearest('spot',30,function(v) return v.ripe and v.can end) if p then gather(p,{within=5}) end",
        ),
        (
            "Free",
            5,
            "local v=nearest('item',6) if v then pick_up(v) else wait(math.random(1,3)) end",
        ),
        (
            "Guard",
            1,
            "local p=person('Rowan') if p and p.seen then tactics.space(p,2,4,{within=2}) end",
        ),
        (
            "Worker",
            1,
            "local p=nearest('spot',40,function(v) return v.can and v.ripe end) if p then gather(p,{within=5}) end",
        ),
        ("Retired", 1, "wait(3)"),
        (
            "Iron",
            4,
            "local p=nearest('person',12,function(v) return string.sub(v.name,1,3)=='Oak' end) if p then tactics.space(p,2,3,{within=1}) end",
        ),
        (
            "Oak",
            4,
            "local p=nearest('person',12,function(v) return string.sub(v.name,1,5)=='Storm' end) if p then tactics.space(p,3,4,{within=1}) end",
        ),
        (
            "Storm",
            4,
            "local p=nearest('person',12,function(v) return string.sub(v.name,1,4)=='Iron' end) if p then tactics.space(p,4,5,{within=1}) end",
        ),
    ] {
        let members: Vec<_> = (1..=size).map(|n| format!("{group}{n}")).collect();
        if matches!(group, "Market" | "Shore") {
            race.set(
                group,
                &members.iter().map(String::as_str).collect::<Vec<_>>(),
            )
            .unwrap();
        }
        for who in members {
            let mut sheet = Sheet::new(&who, i % HUMANS, vec![]);
            let mut mind = Mind::new(i as u64);
            let script = format!("while true do {program} wait(0.5) end");
            mind.change(Draft::new(&script).unwrap(), "", 0.);
            sheet.script = Some(mind.save(0.));
            sheet.start = Some(START + Vec2::from_angle(i as f32 * 2.4) * (4. + (i % 5) as f32));
            folder.save(&sheet).unwrap();
            i += 1;
        }
    }
    race
}
