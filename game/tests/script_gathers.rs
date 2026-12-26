//! A script gathers in the real world: it walks to every kind of spot and works it.
#![cfg(feature = "minds")]
mod fixed;

use bellward_effects::{
    bots::{Bots, Temper, way},
    link::script::{Script, Shared},
    sim::{Action, Pad, Part, Play, Server, Skill, Skills, Sort, Spell, Spot, foot, items},
};
use bellward_mind::{Draft, Mind};
use glam::Vec2;

fn play(s: &Server) -> &Play {
    s.snapshot().play.as_ref().unwrap()
}
struct Scene {
    s: Server,
    bots: Bots,
    lead: Shared,
    spot: Spot,
    at: Vec2,
}
/// Ash some steps from a spot, and Wren beside her.
fn scene(sort: Sort, level: u8, belt: &[&str], text: &str) -> Scene {
    let n = fixed::numbers();
    way::prepare();
    let mut skills = Skills::default();
    for skill in Skill::ALL {
        skills.set(skill, n.levels.start(level));
    }
    let part = |name: &str| Part {
        name: name.into(),
        at: Vec2::ZERO,
        dir: Vec2::X,
        human: 0,
        kit: vec!["A01"],
        runes: 50,
        skills,
    };
    let mut s = Server::river(&[part("Ash"), part("Wren")]);
    let actors = &s.snapshot().actors;
    let rooted = (0..actors.len()).map(Spot::Rooted);
    let all = rooted.chain((0..play(&s).plants.len()).map(Spot::Plant));
    let clear = |p: Vec2| {
        let mut solid = actors.iter().skip(2).filter(|a| a.hp > 0.);
        foot::walkable(p) && solid.all(|a| a.at.distance(p) > a.radius() + 0.5)
    };
    let mut all: Vec<_> = all
        .filter_map(|spot| Some((spot, play(&s).spot_at(spot, actors)?)))
        .filter(|(_, (k, _))| *k == sort)
        .collect();
    // Some of the wild ones lie in the cliffs, where nobody gets.
    all.sort_by(|a, b| a.1.1.length().total_cmp(&b.1.1.length()));
    let (spot, at, from) = (all.into_iter())
        .find_map(|(spot, (_, at))| {
            let mut ring = (0..24).map(|k| at + Vec2::from_angle(k as f32 * 0.2618) * 4.);
            Some((
                spot,
                at,
                ring.find(|p| clear(*p) && clear(*p + Vec2::Y * 0.9))?,
            ))
        })
        .unwrap_or_else(|| panic!("no {sort:?}"));
    let (actors, play) = s.stage();
    play.items.clear();
    for (i, p) in [from, from + Vec2::Y * 0.9].into_iter().enumerate() {
        actors[i].at = p;
    }
    for id in belt {
        let item = items::index(id).unwrap();
        play.fighters[0].gear.belt[items::belt_place(item).unwrap()] = Some(item);
    }
    let here = format!("place({}, {})", at.x, at.y);
    let text = text.replace("HERE", &here);
    let mut mind = Mind::new(1);
    mind.change(Draft::new(&text).unwrap(), "", 0.);
    let lead = Shared::new(mind, 0.);
    let mut bots = Bots::default();
    let script = Script::new(lead.clone());
    bots.add(0, Temper::default(), 1, Box::new(script));
    Scene {
        s,
        bots,
        lead,
        spot,
        at,
    }
}
impl Scene {
    fn step(&mut self, seconds: f32, wren: Pad) {
        for _ in 0..(seconds * 60.) as u32 {
            let mut pads = self.bots.pads(self.s.snapshot());
            pads.resize(2, Pad::default());
            pads[1] = wren;
            self.s.play_step(pads);
        }
        let failures = &self.lead.lock().failures;
        assert!(failures.is_empty(), "{failures:?}");
    }
    fn lines(&self) -> Vec<String> {
        let lead = self.lead.lock();
        lead.mind.lines().map(|l| l.text.clone()).collect()
    }
    fn ripe(&self) -> bool {
        play(&self.s).ripe(self.spot, &self.s.snapshot().actors)
    }
    fn until(&mut self, seconds: f32, good: impl Fn(&Self) -> bool) {
        for _ in 0..(seconds * 10.) as u32 {
            if good(self) {
                return;
            }
            self.step(0.1, Pad::default());
        }
        panic!("never, {:?}", self.lines());
    }
}
const GATHER: &str = r#"
print(gather(HERE, { within = 25 }))
wait(999)
"#;

#[test]
fn it_empties_every_kind_of_spot() {
    let mut bad = vec![];
    for sort in Sort::ALL {
        let mut a = scene(sort, 50, &["I10", "I06", "I15"], GATHER);
        let first = a.at;
        for _ in 0..400 {
            if a.lines().is_empty() {
                a.step(0.1, Pad::default());
            }
        }
        let gear = &play(&a.s).fighters[0].gear;
        let got = sort.gives().and_then(items::index);
        let has = got.is_none_or(|i| gear.pack.iter().any(|t| t.item == i));
        if a.lines() != ["true nil"] || !has || gear.worn[items::MAIN] != items::index("A01") {
            let me = a.s.snapshot().actors[0].at;
            bad.push(format!(
                "{sort:?} at {first}, me at {me}: {:?}, has it: {has}",
                a.lines()
            ));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
#[test]
fn of_two_at_one_plant_only_one_has_gathered() {
    let leaf = items::index("Z05").unwrap();
    let mut won = [false; 2];
    for late in 0..8 {
        let mut a = scene(Sort::Heartleaf, 50, &[], GATHER);
        a.until(12., |a| play(&a.s).fighters[0].toil.is_some());
        for _ in 0..late {
            a.step(0.017, Pad::default());
        }
        let (at, me) = (a.at, a.s.snapshot().actors[0].at);
        a.s.stage().0[1].at = at + (at - me).normalize() * 0.7;
        let hold = Pad {
            hold: true,
            ..Pad::default()
        };
        a.step(
            0.017,
            Pad {
                pickup: true,
                ..hold
            },
        );
        for _ in 0..200 {
            if a.lines().is_empty() {
                a.step(0.05, hold);
            }
        }
        let has = |i: usize| {
            let pack = &play(&a.s).fighters[i].gear.pack;
            pack.iter().any(|t| t.item == leaf)
        };
        assert!(has(0) != has(1), "{late}");
        let hope = ["false somebody else took it", "true nil"][usize::from(has(0))];
        assert_eq!(a.lines(), [hope], "{late}");
        won[usize::from(has(0))] = true;
    }
    assert_eq!(won, [true; 2], "each of them comes first at times");
}
#[test]
fn it_is_told_what_is_missing_and_stays_where_it_is() {
    let n = fixed::numbers();
    let level = n.work(Sort::Quartz).level;
    for (level, belt, why) in [
        (
            level - 1,
            &["I02"][..],
            format!("false needs Mining {level}"),
        ),
        (level, &[][..], "false needs a pickaxe".into()),
    ] {
        let mut a = scene(Sort::Quartz, level, belt, GATHER);
        let from = a.s.snapshot().actors[0].at;
        a.until(2., |a| !a.lines().is_empty());
        assert_eq!(a.lines(), [why]);
        assert!(a.s.snapshot().actors[0].at.distance(from) < 0.1 && a.ripe());
    }
}
#[test]
fn it_hangs_a_tool_hears_of_finds_and_goes_on_after_a_blow() {
    let text = r#"
on("found", function(e) state.found = (state.found or 0) + 1 assert(e.skill == "mining") end)
on("level", function(e) state.level = e.skill .. " " .. e.level end)
print(hang("A03"))
print(hang("I02"))
print(me.belt.pickaxe, me.belt.axe)
local here = HERE
local ok, why = gather(here)
while not ok do
  print(ok, why)
  wait(0.5)
  ok, why = gather(here)
end
print(ok, why)
wait(999)
"#;
    let mut a = scene(Sort::Boulder, 1, &[], text);
    let pick = items::index("I02").unwrap();
    let (_, all) = a.s.stage();
    all.fighters[0].gear.stow(items::Thing::new(pick)).unwrap();
    all.fighters[0].skills = Skills::default();
    a.until(12., |a| play(&a.s).fighters[0].toil.is_some());
    a.step(1.2, Pad::default());
    let at = a.s.snapshot().actors[0].at;
    let wren = Pad {
        aim: at,
        ground: at,
        action: Some(Action::Cast(Spell::Beam)),
        power: 1,
        ..Pad::default()
    };
    a.step(0.7, wren);
    a.until(20., |a| !a.ripe());
    a.step(1., Pad::default());
    let lines = a.lines();
    assert_eq!(lines[..3], ["false not in the pack", "true", "I02 nil"]);
    assert!(lines.iter().any(|l| l == "false you were hit"), "{lines:?}");
    assert_eq!(lines.last().unwrap(), "true nil");
    let state = a.lead.lock().mind.state();
    assert_eq!(state["found"], fixed::numbers().work(Sort::Boulder).pieces);
}
#[test]
fn another_order_of_the_hands_ends_the_work() {
    let text = r#"
when(function() return me.working end, function() wait(0.6) cast("nova") print("cast") end)
print(gather(HERE))
wait(999)
"#;
    let mut a = scene(Sort::Slate, 50, &["I02"], text);
    a.until(12., |a| a.lines().len() == 2);
    assert!(a.lines().contains(&"cast".to_string()), "{:?}", a.lines());
    assert!(
        a.lines().contains(&"false interrupted".to_string()),
        "{:?}",
        a.lines()
    );
    assert!(play(&a.s).fighters[0].toil.is_none() && a.ripe());
}
