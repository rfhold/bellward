//! Exercise the whole local path, including saved Luau scripts, without opening any paid session.
#![cfg(feature = "minds")]

use bellward_effects::{
    bots::arena,
    link::{
        World,
        facts::Facts,
        sheet::{Folder, Ground, Sheet, peek},
    },
    sim::{HUMANS, start::START},
};
use bellward_mind::{Draft, Mind};
use glam::{Vec2, vec2};
use serde_json::Value;
use std::{env, fs, path::Path, process::Command};

const FIGHT: &str = r#"
while true do
  if me.ghost == "bound" then
    give_up()
  elseif me.ghost == "free" then
    rise()
  else
    local target = nearest("person", 18, function(p) return rivals[p.name] end)
    if target then
      if distance(target) < 1.8 then
        strike(target)
      elseif can_cast("bolt") then
        cast("bolt", target)
      else
        go_to(target, { near = 1.3, within = 1 })
      end
    else
      go_to(place(37.4, -5.6), { near = 2, within = 4 })
    end
  end
  wait(0.2)
end
"#;
const LEARN: &str = r#"
while true do
  local crop = nearest("spot", 40, function(s) return s.ripe and s.can end)
  if not crop or not gather(crop, { run = true, within = 12 }) then
    go_to(me.at + place(math.random(-12, 12), math.random(-12, 12)), { near = 2 })
  end
  wait(0.2)
end
"#;
const MAKE: &str = r#"
while true do
  if make("Hemp rope", 1, { within = 15 }) then
    drop("U01", 1)
  else
    local crop = nearest("spot", 40, function(s) return s.can and s.ripe end)
    if crop then gather(crop) end
  end
  wait(1)
end
"#;
const EXPLORE: &str = r#"
local tour = { place(29, -15), place(45, 2), place(45, 15), place(26, 37), place(83, 22) }
while true do
  go_to(tour[math.random(#tour)], { run = true, near = 2, within = 15 })
  wait(1)
end
"#;
const WANDER: &str = r#"
while true do
  local item = nearest("item")
  if item then
    pick_up(item)
  else
    go_to(me.at + place(math.random(-12, 12), math.random(-12, 12)), { near = 2 })
  end
  wait(1)
end
"#;

fn trial(dir: &Path, count: usize) {
    let tool = || {
        let mut cmd = Command::new("python3");
        cmd.args(["-I", "../gate/minds/tools/trial.py"]);
        cmd
    };
    let roster = dir.join("roster.json");
    let log = dir.join("facts.jsonl");
    let output = tool()
        .arg("roster")
        .arg(count.to_string())
        .output()
        .unwrap();
    assert!(output.status.success());
    let people: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(people.len(), count);
    fs::write(&roster, output.stdout).unwrap();
    let names: String = people
        .iter()
        .filter(|p| p["group"] == "fighters")
        .map(|p| format!("[{}]=true,", p["name"]))
        .collect();
    let fight = format!("local rivals = {{{names}}}\n{FIGHT}");
    let name = format!("Offline{count}");
    let folder = Folder::open(&name, "trial", true).unwrap();
    folder
        .save_ground(&Ground {
            seed: 731,
            ..Default::default()
        })
        .unwrap();
    for (i, p) in people.iter().enumerate() {
        let mut kit = arena::kit(p["kit"].as_str().unwrap());
        let (script, base) = match p["group"].as_str().unwrap() {
            "fighters" => (fight.as_str(), START),
            "makers" => {
                kit.extend(["Z02"; 8]);
                (
                    MAKE,
                    [
                        vec2(-23., 2.6),
                        vec2(6.9, -3.3),
                        vec2(22.4, 72.4),
                        vec2(-46.4, -7.4),
                    ][i % 4],
                )
            }
            "levelers" => (
                LEARN,
                [vec2(9., 37.), vec2(-49., 43.), vec2(-16., 96.)][i % 3],
            ),
            "explorers" => (EXPLORE, vec2(45., 2.)),
            "free" => (WANDER, vec2(29., -15.)),
            _ => unreachable!(),
        };
        let mut mind = Mind::new(i as u64);
        mind.change(Draft::new(script).unwrap(), "", 0.);
        let mut sheet = Sheet::new(
            p["name"].as_str().unwrap(),
            i % HUMANS,
            kit.into_iter().map(String::from).collect(),
        );
        sheet.start = Some(base + Vec2::from_angle(2.4 * i as f32) * (2. + (i % 5) as f32));
        sheet.script = Some(mind.save(0.));
        folder.save(&sheet).unwrap();
    }
    drop(folder);
    let (mut world, mut server) = World::open_to(&name, "trial", 0, false, Some(1000)).unwrap();
    assert!(world.news.is_empty(), "{:?}", world.news);
    let mut facts = Facts::create(&log, &mut server).unwrap();
    const SECONDS: u64 = 240;
    for _ in 0..SECONDS * 60 {
        let pads = world.before(&server);
        facts.step(&mut server, &pads).unwrap();
        world.after(&mut server);
    }
    world.try_close(&server).unwrap();
    facts.finish(&mut server).unwrap();
    let sheets = peek(&name).unwrap();
    assert_eq!(sheets.len(), count);
    for sheet in &sheets {
        for entry in sheet.diary.iter().flat_map(|d| &d.entries) {
            assert_ne!(
                entry.what.kind,
                bellward_gate::Kind::Failed,
                "{}: {}",
                sheet.name,
                entry.what.text
            );
        }
    }
    let report = tool().arg("report").arg(roster).arg(&log).output().unwrap();
    assert!(
        report.status.success(),
        "{}",
        String::from_utf8_lossy(&report.stderr)
    );
    let title = format!(
        "# Offline rehearsal with {count} scripts, {SECONDS} seconds\n\nFixed Luau scripts ran in a temporary saved world. Makers began with eight hemp apiece. No paid sessions took part.\n\n"
    );
    let report = String::from_utf8(report.stdout).unwrap();
    fs::write(dir.join("report.md"), title + &report).unwrap();
    assert!(
        report.contains("Hemp (needs 2): "),
        "missing recipe shortage"
    );
    let data = fs::read_to_string(log).unwrap();
    let events: Vec<Value> = data
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let last = events.last().unwrap();
    assert_eq!(last["unexplained"], 0);
    assert_eq!(last["tick"], SECONDS * 60);
    for (group, event) in [
        ("fighters", "hurt"),
        ("fighters", "death"),
        ("explorers", "visit"),
        ("levelers", "found"),
        ("levelers", "level"),
        ("makers", "made"),
        ("makers", "dropped"),
        ("makers", "lack"),
        ("free", "took"),
    ] {
        let n = events
            .iter()
            .filter(|r| {
                r["event"] == event
                    && r["tick"] != 0
                    && people
                        .iter()
                        .any(|p| p["group"] == group && p["name"] == r["who"])
            })
            .count();
        println!("{count} {group}: {n} {event}");
        assert_ne!(n, 0, "{count} {group} {event}");
    }
}

#[test]
#[ignore = "four minutes of play per size; needs Python 3"]
fn local_rehearsal() {
    let output = env::var_os("TRIAL_OUTPUT").map(std::path::PathBuf::from);
    let root = env::temp_dir().join(format!("bellward-rehearsal-{}", std::process::id()));
    if let Some(dir) = env::var_os("BELLWARD_REHEARSAL") {
        let dir = Path::new(&dir);
        assert_eq!(
            env::var_os("XDG_DATA_HOME").as_deref(),
            Some(dir.as_os_str())
        );
        assert!(fs::read_dir(dir).unwrap().next().is_none());
        for count in [25, 50, 100] {
            let run = output.as_deref().unwrap_or(dir).join(count.to_string());
            fs::create_dir(&run).unwrap();
            trial(&run, count);
        }
        return;
    }
    fs::create_dir(&root).unwrap();
    let result = Command::new(env::current_exe().unwrap())
        .args(["--ignored", "--exact", "local_rehearsal", "--nocapture"])
        .env("XDG_DATA_HOME", &root)
        .env("BELLWARD_REHEARSAL", &root)
        .status();
    fs::remove_dir_all(root).unwrap();
    assert!(result.unwrap().success());
}
