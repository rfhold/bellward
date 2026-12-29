//! A script makes things in the real world, from the first stone to the sword.
#![cfg(feature = "minds")]
mod fixed;

use bellward_effects::{
    bots::{Bots, Temper, way},
    link::script::{Script, Shared},
    sim::{
        BENCHES, Bench, Pad, Part, Play, Server, Skill, Skills, Station,
        items::{self, Thing},
        start::START,
    },
};
use bellward_mind::{Draft, Mind, guide};
use glam::{Vec2, vec2};

fn play(s: &Server) -> &Play {
    s.snapshot().play.as_ref().unwrap()
}
fn id(name: &str) -> u16 {
    items::named(name).unwrap_or_else(|| panic!("no {name}"))
}
struct Scene {
    s: Server,
    bots: Bots,
    lead: Shared,
}
/// Ash with the tools of somebody new and nothing else, and no goods in the world.
fn scene(at: Vec2, level: u8, text: &str) -> Scene {
    let n = fixed::numbers();
    way::prepare();
    let mut skills = Skills::default();
    for skill in Skill::ALL {
        skills.set(skill, n.levels.start(level));
    }
    let ash = Part {
        name: "Ash".into(),
        at,
        dir: Vec2::X,
        human: 0,
        kit: vec![],
        runes: 100,
        skills,
    };
    let mut s = Server::river(&[ash]);
    let (_, play) = s.stage();
    play.items.clear();
    for (place, tool) in items::BELT.iter().enumerate() {
        play.fighters[0].gear.belt[place] = Some(id(&format!("Bronze {}", tool.0)));
    }
    let mut mind = Mind::new(1);
    mind.change(Draft::new(text).unwrap(), "", 0.);
    let lead = Shared::new(mind, 0.);
    let mut bots = Bots::default();
    let script = Script::new(lead.clone());
    bots.add(0, Temper::default(), 1, Box::new(script));
    Scene { s, bots, lead }
}
impl Scene {
    fn step(&mut self, seconds: f32) {
        for _ in 0..(seconds * 60.) as u32 {
            let mut pads = self.bots.pads(self.s.snapshot());
            pads.resize(1, Pad::default());
            self.s.play_step(pads);
        }
        let failures = &self.lead.lock().failures;
        assert!(failures.is_empty(), "{failures:?}");
    }
    fn lines(&self) -> Vec<String> {
        let lead = self.lead.lock();
        lead.mind.lines().map(|l| l.text.clone()).collect()
    }
    /// Seconds until it is so.
    fn until(&mut self, seconds: f32, good: impl Fn(&Self) -> bool) -> f32 {
        for i in 0..(seconds * 10.) as u32 {
            if good(self) {
                return i as f32 * 0.1;
            }
            self.step(0.1);
        }
        let at = self.s.snapshot().actors[0].at;
        panic!("never, at {at}, {:?}", self.lines());
    }
    fn has(&self, name: &str) -> u16 {
        play(&self.s).fighters[0].gear.count(id(name))
    }
    fn give(&mut self, all: &[(&str, usize)]) {
        let gear = &mut self.s.stage().1.fighters[0].gear;
        for (name, count) in all {
            for _ in 0..*count {
                gear.stow(Thing::new(id(name))).unwrap();
            }
        }
    }
}
fn first(station: Station) -> &'static Bench {
    BENCHES.iter().find(|b| b.station == station).unwrap()
}

#[test]
fn a_bronze_sword_from_nothing() {
    let text = r#"
local SWORD = recipe("Bronze short sword")
local HIDE = recipe("Stag leather").needs[1].item
local ORE = recipe("Bronze bar").needs[1].item
local function have(id) return me.counts[id] or 0 end
on("lost", function(e) print(e.how) end)

-- A hide lies somewhere on the meadow of the stags.
while have(HIDE) < 1 do
  local hide = nearest("item", 12, function(i) return i.id == HIDE end)
  if hide then
    pick_up(hide)
  else
    local far = place(math.random(-12, 12), math.random(-12, 12))
    go_to(place(0, -24) + far, { near = 2, within = 20 })
    wait(0.2)
  end
end
print("a hide")

-- Wood for the fire, then ore from any rock that can hold it.
while have(recipe("Yew bow").needs[1].item) < 1 do
  gather(nearest("spot", 60, function(s) return s.kind == "tree" and s.ripe end))
end
print("a log")
local function dig(count)
  while have(ORE) < count do
    local rock = nearest("spot", 40, function(s)
      return s.ripe and s.can and (s.kind == "sandstone" or s.kind == "boulder")
    end)
    if not (rock and gather(rock, { within = 40 })) then
      go_to(place(9, 37) + place(math.random(-9, 9), math.random(-9, 9)), { near = 2, within = 90 })
      wait(0.2)
    end
  end
end
go_to(place(9, 37), { near = 8, within = 90 })
dig(3)
print("ore")
print(make("Stag leather", { within = 120 }))
while have(SWORD.needs[1].item) < 2 do
  -- Some metal can spill.
  dig(1)
  local ok, why = make("Bronze bar", "all", { within = 120 })
  if not ok then print(why) wait(1) end
end
local ok, why, done = make(SWORD.item)
print(ok, why, done.made, done.lost)
wait(999)
"#;
    let mut a = scene(START, 1, text);
    // Whether somebody new gets a stag is luck, so the hunt is no part of this.
    a.s.stage().1.items.push(items::Loose {
        thing: Thing::new(id("Stag hide")),
        at: vec2(-6., -28.),
        lift: 0.,
    });
    let seconds = a.until(1800., |a| a.has("Bronze short sword") == 1);
    a.step(1.);
    println!("{seconds:.0} seconds, {:?}", a.lines());
    assert_eq!(a.lines().last().unwrap(), "true nil 1 0");
    let f = &play(&a.s).fighters[0];
    assert_eq!(
        (a.has("Stag leather"), f.gear.belt[3]),
        (0, Some(id("Bronze hammer")))
    );
    for skill in [
        Skill::Mining,
        Skill::Forestry,
        Skill::Tailoring,
        Skill::Smithing,
    ] {
        assert!(f.skills.experience(skill) > 0., "{skill:?}");
    }
}
#[test]
fn it_is_told_what_is_missing_and_stays_where_it_is() {
    let bench = first(Station::Anvil);
    let cases: [(&str, u8, &[(&str, usize)], bool, &str); 4] = [
        (
            "Iron knife",
            9,
            &[("Iron bar", 1)],
            true,
            "needs Smithing 10",
        ),
        (
            "Iron knife",
            10,
            &[("Iron bar", 1)],
            false,
            "needs a hammer",
        ),
        (
            "Bronze short sword",
            10,
            &[("Bronze bar", 2)],
            true,
            "needs 1 Stag leather",
        ),
        ("Iron ore", 10, &[], true, "nobody knows how to make that"),
    ];
    for (thing, level, pack, belt, why) in cases {
        let text = format!("print(make(\"{thing}\"))\nwait(999)");
        let mut a = scene(bench.stands[0], level, &text);
        a.give(pack);
        if !belt {
            a.s.stage().1.fighters[0].gear.belt[items::HAMMER] = None;
        }
        a.until(2., |a| !a.lines().is_empty());
        let said = a.lines();
        assert!(said[0].starts_with(&format!("false {why} ")), "{said:?}");
        for (name, count) in pack {
            assert_eq!(usize::from(a.has(name)), *count);
        }
    }
    // What only the furnace itself knows.
    let text = "print(make(\"Iron bar\"))\nwait(999)";
    let mut a = scene(first(Station::Furnace).stands[0], 10, text);
    a.give(&[("Iron ore", 1)]);
    a.until(4., |a| !a.lines().is_empty());
    let said = a.lines();
    let why = "false the furnace is cold and there is no Log to heat it ";
    assert!(said[0].starts_with(why), "{said:?}");
}
#[test]
fn a_blow_or_another_order_ends_the_piece_and_costs_nothing() {
    let text = r#"
on("hurt", function() state.hurt = true end)
local ok, why, done = make("Bronze knife", 3)
print(ok, why, done.made)
when(function() return me.making end, function() wait(0.5) cast("nova") end)
ok, why, done = make("Bronze knife", "all")
print(ok, why, done.made)
wait(999)
"#;
    let mut a = scene(first(Station::Anvil).stands[0], 30, text);
    a.give(&[("Bronze bar", 4)]);
    a.until(6., |a| a.has("Bronze knife") == 1);
    a.step(1.);
    a.s.stage().0[0].hp -= 4.;
    a.until(4., |a| !a.lines().is_empty());
    assert_eq!(a.has("Bronze bar"), 3);
    a.until(6., |a| a.lines().len() == 2);
    let said = a.lines();
    // The blow came from nobody, so it is only an interruption here.
    assert!(
        said[0] == "false interrupted 1" || said[0] == "false you were hit 1",
        "{said:?}"
    );
    assert_eq!(said[1], "false interrupted 0");
    assert_eq!((a.has("Bronze bar"), a.has("Bronze knife")), (3, 1));
}
/// Letting go of the piece and the wish to leave come in one tick.
#[test]
fn a_teleport_in_the_middle_of_a_piece_begins_at_once() {
    let text = "local once = true\n\
                when(function() return once and me.making end,\n\
                function() once = false print(teleport(\"Castle\")) end)\n\
                print((make(\"Bronze knife\", \"all\")))\nwait(999)";
    let mut a = scene(first(Station::Anvil).stands[0], 30, text);
    a.give(&[("Bronze bar", 3), ("Castle teleport tablet", 1)]);
    a.s.stage().1.fighters[0].circles = u32::MAX;
    a.until(12., |a| a.lines().len() == 2);
    let mut said = a.lines();
    said.sort();
    assert_eq!(said, ["false", "true"]);
    assert_eq!(a.has("Bronze bar"), 3);
}
/// What only the game knows it says at every call, also to the same words.
#[test]
fn a_cold_furnace_is_named_each_time() {
    let text = "for i = 1, 4 do local ok, why = make(\"Bronze bar\") print(ok, why) end\nwait(999)";
    let mut a = scene(first(Station::Furnace).stands[0], 30, text);
    a.give(&[("Copper ore", 1), ("Tin ore", 1)]);
    a.until(3., |a| a.lines().len() == 4);
    let why = "false the furnace is cold and there is no Log to heat it";
    assert_eq!(a.lines(), [why; 4]);
}
/// The nearest rune table to the beacon stands under its roof.
#[test]
fn it_climbs_the_stairs_to_a_station() {
    let mut all = BENCHES.iter().filter(|b| b.station == Station::RuneTable);
    let high = all.find(|b| b.level > 0).expect("one upstairs");
    let foot = BENCHES.iter().filter(|b| b.house == high.house);
    println!("{:?}", foot.map(|b| (b.station, b.at)).collect::<Vec<_>>());
    let from = bellward_effects::build::TOWN[high.house]
        .site
        .to_world(Vec2::new(7., 17.));
    let text = "print(make(\"Arcane rune\", 2, { within = 120 }))\nwait(999)";
    let mut a = scene(from, 5, text);
    a.give(&[("Stone", 2)]);
    let before = a.has("Arcane rune");
    a.until(120., |a| !a.lines().is_empty());
    let said = a.lines();
    assert!(said[0].starts_with("true nil "), "{said:?}");
    assert_eq!(a.has("Arcane rune"), before + 50);
    assert!((a.s.snapshot().actors[0].lift - high.at.y).abs() < 0.3);
}
/// The example of the handbook, by somebody new, from the place where everybody begins.
#[test]
fn the_example_of_the_handbook_makes_bars() {
    let all = guide("examples").unwrap();
    let (_, text) = all.split_once("## Gather and make").unwrap();
    let text = text.split("```lua\n").nth(1).unwrap();
    let mut a = scene(START, 1, text.split("```").next().unwrap());
    // It says one line after each round, and the second needs new ore.
    let seconds = a.until(1800., |a| a.lines().len() == 2);
    println!("{seconds:.0} seconds, {:?}", a.lines());
    assert!(a.has("Bronze bar") >= 4, "{:?}", a.lines());
}
