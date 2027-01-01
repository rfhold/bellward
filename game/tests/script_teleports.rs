//! Scripts teleport in the real world, and hear why it did not work.
#![cfg(feature = "minds")]
mod fixed;

use bellward_effects::{
    bots::{Bots, Temper, way},
    link::script::{Script, Shared},
    sim::{
        Action, Pad, Part, Server, Spell, WORLD,
        items::Pick,
        start::START,
        teleport::{CIRCLES, rings},
    },
    terrain::TERRAIN,
};
use bellward_mind::{Draft, Mind};
use glam::{Vec2, vec2, vec3};

struct Scene {
    s: Server,
    bots: Bots,
    lead: Shared,
    /// What the second one does. It has no script.
    other: Pad,
}
impl Scene {
    /// Ash has all tablets, knows all circles and is led by this script. Birk stands beside it, and
    /// they are no party.
    fn new(at: Vec2, text: &str) -> Self {
        fixed::numbers();
        way::prepare();
        let kit = vec![
            "S01", "S02", "S03", "S04", "S05", "S06", "S07", "S08", "S09", "S10", "S11",
        ];
        let part = |name: &str, at: Vec2| Part {
            name: name.into(),
            at,
            dir: Vec2::Y,
            human: 0,
            kit: kit.clone(),
            runes: 20,
            skills: Default::default(),
        };
        let mut s = Server::river(&[part("Ash", at), part("Birk", at + vec2(0., 2.))]);
        s.endless(1, true);
        for f in &mut s.stage().1.fighters[..2] {
            f.circles = u32::MAX;
        }
        let mut mind = Mind::new(1);
        mind.change(Draft::new(&format!("{text}\nwait(999)")).unwrap(), "", 0.);
        let lead = Shared::new(mind, 0.);
        let mut bots = Bots::default();
        bots.add(0, Temper::default(), 1, Box::new(Script::new(lead.clone())));
        Self {
            s,
            bots,
            lead,
            other: Pad::default(),
        }
    }
    fn step(&mut self, seconds: f32) {
        for _ in 0..(seconds * 60.) as u32 {
            let mut pads = self.bots.pads(self.s.snapshot());
            pads.resize(2, Pad::default());
            pads[1] = self.other;
            self.s.play_step(pads);
        }
        let failures = &self.lead.lock().failures;
        assert!(failures.is_empty(), "{failures:?}");
    }
    fn lines(&self) -> Vec<String> {
        let lead = self.lead.lock();
        lead.mind.lines().map(|l| l.text.clone()).collect()
    }
    fn at(&self) -> Vec2 {
        self.s.snapshot().actors[0].at
    }
    fn casts(&self) -> bool {
        let play = self.s.snapshot().play.as_ref().unwrap();
        play.fighters[0].travel.is_some()
    }
    /// From here on they are one party.
    fn band(&mut self) {
        for f in &mut self.s.stage().1.fighters[..2] {
            f.party = 1;
        }
    }
}

#[test]
fn a_script_travels_through_all_circles() {
    let text = r#"
on("teleported", function(e) print("came", e.to, e.by) end)
for _, name in { "Castle", "Bridge", "Lighthouse", "Mine", "Abbey", "Desert",
                 "Meadows", "Beach", "Swamp", "Tundra", "Forest edge" } do
    local ok, why = teleport(name)
    print(ok, why)
end
print(me.runes.arcane, me.runes.wind, me.runes.fire, #me.circles)"#;
    let mut w = Scene::new(START, text);
    w.step(44.);
    let mut hope = vec![];
    for c in rings().iter() {
        hope.extend([format!("came {} nil", c.name), "true nil".into()]);
    }
    hope.push("9 9 20 11".into());
    let mut said = w.lines();
    // The event and the end of the verb come with the same look, in any order.
    said.sort();
    hope.sort();
    assert_eq!(said, hope);
    assert!(w.at().distance(rings().last().unwrap().at) < 0.1);
    // With the party, whoever stands near comes along.
    let mut w = Scene::new(START, "print(teleport(\"bridge\", \"party\"))");
    w.band();
    w.step(5.);
    assert_eq!(w.lines(), ["true"]);
    let birk = w.s.snapshot().actors[1].at;
    assert!(birk.distance(CIRCLES[1].at) < 2.9);
}

type Change = fn(&mut Scene);

#[test]
fn a_script_hears_why_a_teleport_does_not_begin() {
    let river = (0..40_000)
        .map(|i| vec2((i % 200) as f32, (i / 200) as f32) - vec2(80., 60.))
        .find(|p| (0.4..0.9).contains(&TERRAIN.depth(*p)) && WORLD.room(*p, 0.))
        .unwrap();
    let cases: [(Vec2, &str, &str, Change); 8] = [
        (
            START,
            "\"Castle\"",
            "you have never stood in the Castle circle",
            |w| w.s.stage().1.fighters[0].circles = 0b10,
        ),
        (START, "\"Castle\"", "needs a Castle teleport tablet", |w| {
            without(w, 0)
        }),
        (
            START,
            "\"Castle\"",
            "needs 1 Arcane rune and 1 Wind rune",
            |w| runes(w, [0; 7]),
        ),
        (
            START,
            "\"Castle\", \"party\"",
            "needs 7 Arcane runes and 7 Wind runes",
            |w| {
                w.band();
                runes(w, [9, 9, 9, 9, 9, 6, 9]);
            },
        ),
        (
            START,
            "\"Castle\", \"party\"",
            "you are in no party",
            |_| (),
        ),
        (river, "\"Castle\"", "you stand in water", |_| ()),
        (START, "\"Castle\"", "you cannot act now", |w| {
            w.s.stage().1.fighters[0].frozen = 9.
        }),
        (START, "\"Castle\"", "you are a ghost", |w| {
            w.s.stage().0[0].hp = 0.
        }),
    ];
    for (at, how, why, change) in cases {
        // First the world changes, then the script begins.
        let text = format!("wait(1)\nlocal ok, why = teleport({how})\nprint(ok, why)");
        let mut w = Scene::new(at, &text);
        change(&mut w);
        w.step(4.);
        assert_eq!(w.lines(), [format!("false {why}")], "{how}");
        assert!(w.at().distance(CIRCLES[0].at) > 20.);
    }
}
/// Nobody waits between two calls, so letting go and the next wish come in one tick.
#[test]
fn each_call_is_a_new_try() {
    let text = "for i = 1, 4 do print(teleport(\"Castle\")) end";
    let mut w = Scene::new(START, text);
    without(&mut w, 0);
    w.step(1.5);
    assert_eq!(w.lines(), ["false needs a Castle teleport tablet"; 4]);
    let text = "for i = 1, 3 do print(teleport(\"Castle\")) end\nprint(me.runes.arcane)";
    let mut w = Scene::new(START, text);
    w.step(12.);
    assert_eq!(w.lines(), ["true", "true", "true", "17"]);
}
/// It names its own reason, whatever the hands did until then.
#[test]
fn a_call_in_the_middle_of_a_cast_is_refused_in_words() {
    let cases = [
        ("\"Lighthouse\"", "needs a Lighthouse teleport tablet"),
        ("\"Castle\", \"party\"", "you are in no party"),
    ];
    for (how, why) in cases {
        let text = format!(
            "local once = true\n\
             when(function() return once and me.teleporting and me.teleporting.share > 0.3 end,\n\
             function() once = false print(teleport({how})) end)\nprint(teleport(\"Castle\"))"
        );
        let mut w = Scene::new(START, &text);
        without(&mut w, 2);
        w.step(5.);
        let mut said = w.lines();
        said.sort();
        assert_eq!(said, ["false interrupted".into(), format!("false {why}")]);
        assert!(!w.casts() && w.at().distance(START) < 1.);
    }
}
/// Alone and with the party are two casts, also when they go to the same circle.
#[test]
fn a_cast_with_other_company_answers_for_itself() {
    for (first, then) in [("", ", \"party\""), (", \"party\"", "")] {
        let text = format!(
            "local once = true\n\
             when(function() return once and me.teleporting and me.teleporting.share > 0.3 end,\n\
             function() once = false print(\"then\", teleport(\"Castle\"{then})) end)\n\
             print(\"first\", teleport(\"Castle\"{first}))"
        );
        let mut w = Scene::new(START, &text);
        w.band();
        w.step(7.);
        let mut said = w.lines();
        said.sort();
        assert_eq!(said, ["first false interrupted", "then true"]);
        assert!(w.at().distance(CIRCLES[0].at) < 14.);
    }
}
/// What broke the cast before is told a moment later, when the next one has begun.
#[test]
fn a_new_cast_does_not_answer_for_the_one_before() {
    for pause in ["", "wait(0.05)", "wait(0.1)", "wait(0.2)", "wait(0.3)"] {
        let text = format!(
            "local once = true\n\
             when(function() return once and me.teleporting and me.teleporting.share > 0.3 end,\n\
             function() once = false block(nearest(\"person\"), 0.1) {pause} \
             print(\"then\", teleport(\"Castle\")) end)\nprint(\"first\", teleport(\"Castle\"))"
        );
        let mut w = Scene::new(START, &text);
        w.step(7.);
        let said = w.lines();
        assert!(said.iter().any(|l| l == "then true"), "{pause}: {said:?}");
        assert!(w.at().distance(CIRCLES[0].at) < 14.);
    }
    // Whoever lies or is frozen hears why the new one does not begin, not what broke the old one.
    let blows: [Change; 2] = [
        |w| w.s.shove(0, vec3(2., 2., 0.)),
        |w| w.s.stage().1.fighters[0].frozen = 1.,
    ];
    for blow in blows {
        let text = "local was = false\n\
             when(function() return me.teleporting ~= nil end, function() was = true end)\n\
             when(function() return was and not me.teleporting end,\n\
             function() was = false print(\"then\", teleport(\"Castle\")) end)\nteleport(\"Castle\")";
        let mut w = Scene::new(START, text);
        w.step(1.);
        assert!(w.casts());
        blow(&mut w);
        w.step(1.);
        assert_eq!(w.lines(), ["then false you cannot act now"]);
    }
}
/// The tablet of this circle is lost.
fn without(w: &mut Scene, circle: usize) {
    let pack = &mut w.s.stage().1.fighters[0].gear.pack;
    pack.retain(|t| t.item != CIRCLES[circle].tablet);
}
/// What the bag in the pack holds.
fn runes(w: &mut Scene, all: [u16; 7]) {
    let pack = &mut w.s.stage().1.fighters[0].gear.pack;
    let bag = pack.iter_mut().find(|t| t.runes != [0; 7]);
    bag.unwrap().runes = all;
}

#[test]
fn a_script_hears_what_broke_its_teleport() {
    // What the script does itself in the middle of the cast.
    let own = [
        ("go_to(me.at + north * 4)", "you moved"),
        ("roll(me.at + north * 4)", "you moved"),
        (
            "cast(\"bolt\", nearest(\"person\"))",
            "you did something else",
        ),
        ("block(nearest(\"person\"), 1)", "you did something else"),
    ];
    for (does, why) in own {
        let text = format!(
            "local once = true\n\
             when(function() return once and me.teleporting and me.teleporting.share > 0.3 end,\n\
             function() once = false {does} end)\nprint(teleport(\"Castle\"))"
        )
        .replace("north * 4", "NORTH")
        .replace("me.at + NORTH", "{ x = me.at.x, y = me.at.y - 4 }");
        let mut w = Scene::new(START, &text);
        w.step(6.);
        let hope = [format!("false {why}"), "false interrupted".into()];
        assert_eq!(w.lines().len(), 1, "{does}: {:?}", w.lines());
        assert!(hope.contains(&w.lines()[0]), "{does}: {:?}", w.lines());
        assert!(w.at().distance(START) < 12.);
    }
    // What befalls it.
    let blows: [(&str, Change); 6] = [
        ("you were hit", |w| {
            let me = w.at();
            w.other = Pad {
                aim: me,
                ground: me,
                action: Some(Action::Cast(Spell::Fire)),
                power: 1,
                ..Default::default()
            };
        }),
        ("you were pushed", |w| {
            w.s.stage().0[0].velocity = vec2(2., 0.)
        }),
        ("you fell", |w| w.s.shove(0, vec3(2., 2., 0.))),
        ("you froze", |w| w.s.stage().1.fighters[0].frozen = 1.),
        ("you are a ghost", |w| w.s.stage().0[0].hp = 0.),
        ("you were taken along to the Mine circle", |w| {
            w.band();
            let tablet = CIRCLES[3].tablet;
            let pick = Some(Pick::Travel {
                tablet,
                party: true,
            });
            w.s.stage().1.fighters[1].endless = true;
            w.other = Pad {
                pick,
                ..Default::default()
            };
        }),
    ];
    for (why, blow) in blows {
        let taken = why.contains("Mine");
        // The other one needs its own three seconds.
        let text = if taken { "wait(1.5)\n" } else { "" };
        let text = format!("{text}local ok, why = teleport(\"Castle\")\nprint(ok, why)");
        let mut w = Scene::new(START, &text);
        w.step(0.2);
        if !taken {
            w.step(0.8);
            assert!(w.casts());
        }
        blow(&mut w);
        w.step(4.);
        assert_eq!(w.lines(), [format!("false {why}")]);
        let runes = w.s.snapshot().play.as_ref().unwrap().fighters[0]
            .gear
            .runes();
        assert_eq!(runes, [20; 7], "{why}");
    }
}
