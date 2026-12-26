//! How long a tick of the rules takes with many characters on a land of the island's size:
//! `cargo test --release --no-default-features --features minds --test scale -- --ignored --nocapture`
//! `SCALE=12,250,1000` chooses how many people, `MODES=wide,dense,crowd` where they stand: all over
//! the land, all in River road, or in one heap round the start. Only the first has a goal.
use bellward_effects::{
    sim::{Spell::*, *},
    terrain::{OTHER, TERRAIN},
};
use glam::{Vec2, vec2};
use std::{fmt::Write, time::Instant};

/// Milliseconds that 99 of 100 ticks have to stay under.
const GOAL: f64 = 14.;
const PEOPLE: usize = 1000;
const MOBS: usize = 600;

/// River road in the corner of a land as large as the island, with woods and herds everywhere.
fn wide() -> String {
    let mut out = String::new();
    for line in include_str!("../assets/world.txt").lines() {
        if line.starts_with("bounds") {
            out.push_str("bounds -620,-420 265,234\nwood 0.24 pine,oak,gold -660,-460 300,-460 300,270 -660,270\n");
        } else if !line.starts_with("herd") {
            writeln!(out, "{line}").unwrap();
        }
    }
    let kinds = ["stag 6", "sheep 6", "chicken 6"];
    for i in 0..MOBS / 6 {
        let at = vec2(-600. + (i % 10) as f32 * 44., -400. + (i / 10) as f32 * 32.);
        writeln!(out, "herd {} {},{} 14", kinds[i % 3], at.x, at.y).unwrap();
    }
    out
}
fn dice(k: usize) -> f32 {
    let mut x = (k as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x1234_5678_9abc_def1;
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    (x >> 40) as f32 / (1u64 << 24) as f32
}
/// Mean, middle and 99 of 100.
fn sum(mut v: Vec<f64>) -> [f64; 3] {
    v.sort_by(f64::total_cmp);
    let mean = v.iter().sum::<f64>() / v.len() as f64;
    [mean, v[v.len() / 2], v[v.len() * 99 / 100]]
}

#[test]
#[ignore = "a measurement of half a minute"]
fn many_people_fit_in_a_tick() {
    OTHER.set(wide()).unwrap();
    let spells = [
        Fire, Shield, Orb, Ice, Wall, Beam, Nova, Spark, Push, Dome, Gust, Lance,
    ];
    let t = Instant::now();
    let (low, high) = (WORLD.low, WORLD.high);
    println!("walls {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
    let t = Instant::now();
    let trees = start::GROWN.len();
    println!(
        "{trees} trees and rocks {:.0} ms",
        t.elapsed().as_secs_f64() * 1e3
    );
    let mobs: usize = TERRAIN.herds.iter().map(|h| h.1).sum();
    println!("land {low} to {high}, {mobs} mobs");
    let want = std::env::var("SCALE").unwrap_or(format!("100,{PEOPLE}"));
    let modes = std::env::var("MODES").unwrap_or("wide,dense,crowd".into());
    for mode in modes.split(',') {
        for n in want.split(',').map(|n| n.parse::<usize>().unwrap()) {
            for fight in [false, true] {
                let at = |i: usize| match mode {
                    "wide" => low + (high - low) * vec2(dice(i * 2), dice(i * 2 + 1)),
                    "dense" => {
                        vec2(-140., -38.) + vec2(260., 162.) * vec2(dice(i * 2), dice(i * 2 + 1))
                    }
                    _ => {
                        start::START + Vec2::from_angle(i as f32 * 2.4) * (1.1 * (i as f32).sqrt())
                    }
                };
                let people: Vec<Part> = (0..n)
                    .map(|i| Part {
                        name: format!("P{i}"),
                        at: foot::nearest(at(i), |_| true).unwrap().0,
                        ..part()
                    })
                    .collect();
                let mut s = Server::river(&people);
                (0..n).for_each(|i| s.endless(i, true));
                let mut took = vec![];
                for t in 0..460_usize {
                    let pads: Vec<Pad> = (0..n)
                        .map(|i| {
                            let way = Vec2::from_angle(t as f32 * 0.013 + i as f32);
                            let at = s.snapshot().actors[i].at;
                            let cast = fight && i % 3 == 0 && (t + i * 7) % 60 < 40;
                            Pad {
                                movement: way,
                                aim: at + way * 6.,
                                ground: at + way * 4.,
                                action: cast
                                    .then(|| Action::Cast(spells[(t / 60 + i) % spells.len()])),
                                power: 1,
                                ..Default::default()
                            }
                        })
                        .collect();
                    let start = Instant::now();
                    s.play_step(pads);
                    if t >= 60 {
                        took.push(start.elapsed().as_secs_f64() * 1e3);
                    }
                    let (a, p) = s.stage();
                    for (a, f) in a.iter_mut().zip(&mut p.fighters).take(n) {
                        a.hp = a.hp.max(60.);
                        f.stamina = 100.;
                    }
                }
                let [mean, middle, most] = sum(took);
                let effects = s.snapshot().effects.len();
                let play = s.snapshot().play.as_ref().unwrap();
                let lie = play.fighters.iter().filter(|f| f.doll.is_some()).count();
                println!(
                    "{mode:5} {n:4} people, a third casts: {fight:5}: mean {mean:7.3} ms, middle {middle:7.3}, 99 of 100 {most:7.3}, {effects} effects, {lie} lie"
                );
                if mode == "wide" && n == PEOPLE {
                    assert!(most < GOAL, "{most:.2} ms");
                }
            }
        }
    }
}
fn part() -> Part {
    Part {
        name: String::new(),
        at: Vec2::ZERO,
        dir: Vec2::X,
        human: 0,
        kit: vec![],
        runes: Default::default(),
        skills: Default::default(),
    }
}
