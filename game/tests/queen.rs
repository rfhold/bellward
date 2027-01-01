//! Characters with scripts of their own walk to the queen of the spiders from each of her mouths and
//! fight her. They find the way, nobody stays caught on the way or in the hall, and she uses all her
//! moves.
#![cfg(feature = "minds")]
use bellward_effects::{
    bots::{Bots, Temper, way},
    link::script::{Script, Shared},
    sim::{
        Body, Pad, Part, Server, WORLD,
        ails::Ail,
        beasts::{Beast, Place},
    },
    terrain::cave::{self, FLOOR, PLAN},
};
use bellward_mind::{Draft, Mind};
use glam::{Vec2, vec2};
use std::collections::{BTreeMap, BTreeSet};

/// Before the first skin, in the Larder, and where the cold crack begins.
const FROM: [Vec2; 3] = [vec2(-262., -150.), vec2(-362., -152.), vec2(-303.5, -250.)];
const FIGHT: &str = r#"
-- They see no further than the picture of a player, so they look for her all over the hall.
local hall = { place(-318, -192), place(-328, -186), place(-333, -195), place(-324, -201), place(-311, -197) }
local turn = 0
local function queen()
	for _, a in view.animals do
		if a.kind == "spiderqueen" and not a.down then return a end
	end
end
local dodged = false
while true do
	local q = queen()
	local again = dodged
	dodged = false
	if me.ghost == "bound" then
		wait(1)
	elseif not q then
		go_to(hall[turn % #hall + 1], { near = 2, run = true, within = 20 })
		turn += 1
	elseif danger(0.4) and me.stamina > 40 and not again then
		-- Only once, for on her thread she is a danger all the time.
		dodged = true
		keep_distance(q, 9, { run = true })
		wait(0.5)
	elseif CASTS then
		if distance(q) > 13 or not q.seen then
			go_to(q.at, { near = 11, run = true, within = 1 })
		elseif distance(q) < 6 then
			keep_distance(q, 9, { run = true })
			wait(0.4)
		else
			cast("bolt", q)
		end
	elseif distance(q) > 2.6 then
		go_to(q.at, { near = 2, run = true, within = 0.5 })
	else
		strike(q)
	end
	wait(0.1)
end
"#;

#[derive(Default)]
struct Seen {
    /// Seconds until each of them stood in the hall.
    came: Vec<Option<f32>>,
    moves: BTreeMap<&'static str, usize>,
    /// The longest time on her thread, in seconds.
    hung: f32,
    /// Who fell, when and where.
    fell: Vec<(usize, f32, Vec2)>,
    /// Who wanted to walk and did not get on for five seconds: when and where.
    stuck: Vec<(usize, f32, Vec2)>,
    /// Who was in rock or under the floor.
    walled: Vec<(usize, f32, Vec2)>,
    /// The share of her health at the end.
    left: f32,
    /// Seconds in which somebody lost health from her or her brood.
    hurt: BTreeSet<usize>,
}
/// Six of them, two from each mouth. `share`: how much health she has at the start.
fn fight(seed: u32, share: f32, seconds: usize) -> Seen {
    let people: Vec<Part> = (0..6)
        .map(|i| Part {
            name: format!("Ash {i}"),
            at: FROM[i % 3],
            dir: Vec2::X,
            human: i,
            kit: if i < 3 {
                vec!["A04", "H04", "J04", "K04", "L04", "M04"]
            } else {
                vec!["A03", "G02", "X01", "X02", "J07", "K07", "L07", "M01"]
            },
            runes: 5000,
            skills: Default::default(),
        })
        .collect();
    way::prepare();
    let mut s = Server::river(&people);
    let mut bots = Bots::default();
    for i in 0..6 {
        s.endless(i, true);
        let a = &mut s.stage().0[i];
        a.at = FROM[i % 3] + Vec2::from_angle(i as f32) * 0.8;
        a.lift = WORLD.stand(a.at, FLOOR);
        assert!(PLAN.under(a.at) && WORLD.room(a.at, a.lift), "{}", a.at);
        let text = FIGHT.replace("CASTS", if i < 3 { "false" } else { "true" });
        let mut mind = Mind::new(u64::from(seed) * 31 + i as u64);
        mind.change(Draft::new(&text).unwrap(), "", 0.);
        let script = Script::new(Shared::new(mind, 0.));
        bots.add(i, Temper::default(), seed + i as u32, Box::new(script));
    }
    let queen = |a: &bellward_effects::sim::Actor| a.kind == Body::Beast(Beast::SpiderQueen);
    let id = s.snapshot().actors.iter().position(queen).unwrap();
    let whole = s.snapshot().actors[id].hp;
    let full: Vec<f32> = s.snapshot().actors[..6].iter().map(|a| a.hp).collect();
    s.stage().0[id].hp = whole * share;
    let mut seen = Seen {
        came: vec![None; 6],
        ..Default::default()
    };
    let (mut last, mut hung, mut long) = (None, false, 0_f32);
    // Where each of them was when it last got on, and since when it wants to.
    let mut stood = [(Vec2::ZERO, 0); 6];
    let mut before = [0.; 6];
    for t in 0..seconds * 60 {
        let pads: Vec<Pad> = bots.pads(s.snapshot());
        let wants: Vec<bool> = (0..6).map(|i| pads[i].movement.length() > 0.3).collect();
        // The spiders on the way are not the question here, so nobody dies before the hall.
        for i in (0..6).filter(|&i| seen.came[i].is_none()) {
            s.stage().0[i].hp = full[i];
        }
        s.play_step(&pads);
        let now = t as f32 / 60.;
        let s = s.snapshot();
        let play = s.play.as_ref().unwrap();
        let beast = play.fighters[id].beast.as_ref().unwrap();
        // To climb is no act: she is on her thread from one moment to the next.
        let hangs = beast.place == Place::Thread;
        if hangs && !hung {
            *seen.moves.entry("climb").or_default() += 1;
        }
        hung = hangs;
        long = if hangs { long + 1. / 60. } else { 0. };
        seen.hung = seen.hung.max(long);
        let act = beast.act.as_ref().and_then(|a| a.number);
        if act != last
            && let Some(n) = act
        {
            let name = Beast::SpiderQueen.row().moves[n].name;
            *seen.moves.entry(name).or_default() += 1;
        }
        last = act;
        for i in 0..6 {
            let (p, f) = (&s.actors[i], &play.fighters[i]);
            if p.hp < before[i] {
                seen.hurt.insert(t / 60);
            }
            if p.hp <= 0. && before[i] > 0. {
                seen.fell.push((i, now, p.at));
            }
            before[i] = p.hp;
            if p.hp <= 0. || f.doll.is_some() {
                stood[i] = (p.at, t);
                continue;
            }
            if p.at.distance(cave::HALL) < 17. && seen.came[i].is_none() {
                seen.came[i] = Some(now);
            }
            if cave::below(p.at, p.lift) && !(PLAN.under(p.at) && WORLD.room(p.at, p.lift)) {
                seen.walled.push((i, now, p.at));
            }
            if !wants[i] || p.at.distance(stood[i].0) > 0.5 || f.ails.has(Ail::Hold) {
                stood[i] = (p.at, t);
            } else if t - stood[i].1 == 300 {
                seen.stuck.push((i, now, p.at));
            }
        }
    }
    seen.left = s.snapshot().actors[id].hp / whole;
    seen
}

#[test]
fn bots_reach_the_queen_from_every_mouth_and_she_fights_with_all_she_has() {
    let mut moves = BTreeSet::new();
    for (seed, share) in [(1, 1.), (2, 0.62), (3, 0.3)] {
        let seen = fight(seed, share, 90);
        println!(
            "FIGHT from {share}: came {:?}, moves {:?}, on her thread {:.1} s, fell {:?}, hurt in {} seconds, {:.3} left, \
             stuck {:?}, in rock {:?}",
            seen.came,
            seen.moves,
            seen.hung,
            seen.fell,
            seen.hurt.len(),
            seen.left,
            seen.stuck,
            seen.walled
        );
        assert!(seen.came.iter().all(Option::is_some), "{:?}", seen.came);
        assert!(seen.stuck.is_empty() && seen.walled.is_empty());
        assert!(seen.hung < 20., "she hangs for {} s", seen.hung);
        assert!(seen.left < share, "nobody hurt her");
        moves.extend(seen.moves.into_keys());
    }
    let all = Beast::SpiderQueen.row().moves.iter().map(|m| m.name);
    let never: Vec<_> = all.filter(|m| !moves.contains(m)).collect();
    assert!(never.is_empty(), "she never used {never:?}");
}

/// The spiders at the first skin, for a party of four from Cinder Fork: a sword and a shield, two
/// swords, and somebody who casts and heals. A measurement, so it asserts nothing about the herds.
#[test]
#[ignore = "measures how hard the spiders are"]
fn a_party_of_four_passes_the_first_skin() {
    const GO: &str = r#"
local goal = place(GOAL)
-- A blade meets friends as well.
local function spares(who)
	local fx, fy = who.at.x - me.at.x, who.at.y - me.at.y
	for _, p in view.others do
		local x, y = p.at.x - me.at.x, p.at.y - me.at.y
		if not p.down and not p.ghost and x * x + y * y < 5 and x * fx + y * fy > 0 then return false end
	end
	return true
end
local function hurt()
	local worst
	for _, p in view.others do
		if p.party and not p.down and not p.ghost and p.health < 65 and distance(p) < 12 then
			if not worst or p.health < worst.health then worst = p end
		end
	end
	return worst
end
while true do
	local near, count = nil, 0
	for _, a in view.animals do
		if a.kind == "spider" and not a.down and distance(a) < 14 then
			count += 1
			if not near or distance(a) < distance(near) then near = a end
		end
	end
	if me.ghost == "bound" then
		wait(1)
	elseif CASTS and hurt() and can_cast("heal") then
		cast("heal", hurt())
	elseif CASTS and me.health < 60 and can_cast("heal") then
		cast("heal", me)
	elseif not near then
		if CASTS then wait(1) end
		go_to(goal, { near = 3, within = 1 })
	elseif CASTS then
		if distance(near) < 4 then
			keep_distance(near, 7, { run = true })
			wait(0.3)
		elseif safe("bolt", near) then
			cast("bolt", near)
		else
			circle(near, 7)
			wait(0.3)
		end
	elseif distance(near) > 7 then
		-- They wait for the spiders to come, and stay together.
		go_to(near.at, { near = 6, within = 0.4 })
	elseif distance(near) > 1.9 then
		if danger(0.4) then
			block(near)
			wait(0.3)
			let_go()
		else
			go_to(near.at, { near = 1.5, run = true, within = 0.3 })
		end
	elseif spares(near) then
		stop()
		strike(near)
	else
		circle(near, 1.6)
		wait(0.2)
	end
	wait(0.05)
end
"#;
    way::prepare();
    // The first skin, and a herd of six on open ground for comparison.
    for (place, start, goal, floor) in [
        ("first skin", vec2(-240., -128.), vec2(-285., -170.), FLOOR),
        ("open ground", vec2(-450., 15.), vec2(-500., 15.), 0.),
    ] {
        for (name, level, grade) in [
            ("bronze", 1, 1),
            ("iron", 10, 2),
            ("steel", 20, 3),
            ("mithril", 30, 4),
            ("adamant", 40, 5),
        ] {
            for count in [1, 4] {
                let mut sum = vec![];
                for seed in 1..=12_u32 {
                    let kit = |i: usize| -> Vec<&'static str> {
                        let own = [
                            ["A01", "H01", "J01", "K01", "L01", "M01"],
                            ["A02", "H02", "J02", "K02", "L02", "M01"],
                            ["A03", "H03", "J03", "K03", "L03", "M04"],
                            ["A04", "H04", "J04", "K04", "L04", "M04"],
                            ["A05", "H05", "J05", "K05", "L05", "M04"],
                        ][grade - 1];
                        if i == 3 {
                            vec!["A01", "G02", "X01", "X02", "J07", "K07", "L07", "M01"]
                        } else {
                            own.to_vec()
                        }
                    };
                    let mut skills = bellward_effects::sim::skills::Skills::default();
                    let b = bellward_effects::sim::Numbers::default();
                    for s in bellward_effects::sim::skills::Skill::ALL {
                        skills.set(s, b.levels.start(level));
                    }
                    let people: Vec<Part> = (0..count)
                        .map(|i| Part {
                            name: format!("Ash {i}"),
                            at: start,
                            dir: Vec2::X,
                            human: i,
                            kit: kit(i),
                            runes: 500,
                            skills: skills.clone(),
                        })
                        .collect();
                    let mut s = Server::river(&people);
                    let mut bots = Bots::default();
                    for i in 0..count {
                        let a = &mut s.stage().0[i];
                        a.at = start + Vec2::from_angle(i as f32 * 1.57) * 0.9;
                        a.lift = WORLD.stand(a.at, floor);
                        assert!(WORLD.room(a.at, a.lift), "{}", a.at);
                        s.stage().1.fighters[i].party = 1;
                        let text = GO
                            .replace("CASTS", if i == 3 { "true" } else { "false" })
                            .replace("GOAL", &format!("{}, {}", goal.x, goal.y));
                        let mut mind = Mind::new(u64::from(seed) * 31 + i as u64);
                        mind.change(Draft::new(&text).unwrap(), "", 0.);
                        let script = Script::new(Shared::new(mind, 0.));
                        bots.add(i, Temper::default(), seed * 9 + i as u32, Box::new(script));
                    }
                    let (mut fell, mut dead, mut done) = (BTreeSet::new(), BTreeSet::new(), false);
                    for _ in 0..90 * 60 {
                        let pads = bots.pads(s.snapshot());
                        s.play_step(&pads);
                        for (i, a) in s.snapshot().actors.iter().enumerate() {
                            if a.hp <= 0. && i < count {
                                fell.insert(i);
                            } else if a.hp <= 0. && a.kind == Body::Beast(Beast::Spider) {
                                dead.insert(i);
                            }
                        }
                        let there = |i: usize| s.snapshot().actors[i].at.distance(goal) < 6.;
                        done = (0..count).any(|i| !fell.contains(&i))
                            && (0..count).all(|i| fell.contains(&i) || there(i));
                        if done || fell.len() == count {
                            break;
                        }
                    }
                    sum.push((fell.len(), dead.len(), usize::from(done)));
                }
                let mean = |f: &dyn Fn(&(usize, usize, usize)) -> usize| {
                    sum.iter().map(f).sum::<usize>() as f32 / sum.len() as f32
                };
                let (fell, dead) = (mean(&|s| s.0), mean(&|s| s.1));
                let through = sum.iter().filter(|s| s.2 > 0).count();
                println!(
                    "PARTY {place}, {name} {level}, {count} people: {fell:.1} fell, {dead:.1} spiders fell, got through {through} of {}",
                    sum.len()
                );
            }
        }
    }
}
