//! How long a tick takes with many characters on a land of the island's size:
//! `cargo test --release --no-default-features --features minds --test scale -- --ignored --nocapture`
//! The first test measures the rules alone. `SCALE=12,250,1000` chooses how many people, and
//! `MODES=wide,dense,crowd` where they stand: all over the land, all in River road, or in one heap
//! round the start. Only the first has a goal. The second test runs a saved world with scripts.
//! `TICKS=7200` lets both go on for longer.
use bellward_effects::{
    sim::{Spell::*, *},
    terrain::{OTHER, TERRAIN},
};
use glam::{Vec2, vec2};
use std::{
    fmt::Write,
    sync::{Mutex, MutexGuard},
    time::Instant,
};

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
/// One measurement at a time, and all of them on that land.
fn alone() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    let one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    OTHER.get_or_init(wide);
    one
}
/// The first second does not count. Long enough to burn woods, so that what they leave shows.
fn ticks() -> usize {
    std::env::var("TICKS").map_or(1260, |t| t.parse().unwrap())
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
fn dry(at: Vec2) -> Vec2 {
    foot::nearest(at, |_| true).unwrap().0
}
fn anywhere(i: usize) -> Vec2 {
    let (low, high) = (WORLD.low, WORLD.high);
    dry(low + (high - low) * vec2(dice(i * 2), dice(i * 2 + 1)))
}
fn part(i: usize, at: Vec2) -> Part {
    Part {
        name: format!("P{i}"),
        at,
        dir: Vec2::X,
        human: 0,
        kit: vec![],
        runes: 0,
        skills: Default::default(),
    }
}
/// Everybody walks in circles, and every third casts.
fn pad(s: &Server, id: usize, i: usize, t: usize, fight: bool) -> Pad {
    let spells = [
        Fire, Shield, Orb, Ice, Wall, Beam, Nova, Spark, Push, Dome, Gust, Lance,
    ];
    let way = Vec2::from_angle(t as f32 * 0.013 + i as f32);
    let at = s.snapshot().actors[id].at;
    let cast = fight && i % 3 == 0 && (t + i * 7) % 60 < 40;
    Pad {
        movement: way,
        aim: at + way * 6.,
        ground: at + way * 4.,
        action: cast.then(|| Action::Cast(spells[(t / 60 + i) % spells.len()])),
        power: 1,
        ..Default::default()
    }
}
fn lying(s: &Server) -> usize {
    let play = s.snapshot().play.as_ref().unwrap();
    play.fighters.iter().filter(|f| f.doll.is_some()).count()
}

#[test]
#[ignore = "a measurement of half a minute"]
fn many_people_fit_in_a_tick() {
    let _one = alone();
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
                    "wide" => anywhere(i),
                    "dense" => {
                        let share = vec2(dice(i * 2), dice(i * 2 + 1));
                        dry(vec2(-140., -38.) + vec2(260., 162.) * share)
                    }
                    _ => {
                        let round = Vec2::from_angle(i as f32 * 2.4) * (1.1 * (i as f32).sqrt());
                        dry(start::START + round)
                    }
                };
                let people: Vec<Part> = (0..n).map(|i| part(i, at(i))).collect();
                let mut s = Server::river(&people);
                (0..n).for_each(|i| s.endless(i, true));
                let mut took = vec![];
                for t in 0..ticks() {
                    let pads: Vec<Pad> = (0..n).map(|i| pad(&s, i, i, t, fight)).collect();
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
                let (effects, lie) = (s.snapshot().effects.len(), lying(&s));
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

/// The data folder belongs to a process, so this runs a test again in one of its own, and there
/// gives true.
#[cfg(feature = "minds")]
fn apart(name: &str) -> bool {
    if std::env::var_os("SCALE_APART").is_some() {
        return true;
    }
    let data = format!("/tmp/opencode/bellward-scale-{}", std::process::id());
    std::fs::create_dir_all(&data).unwrap();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture", "--include-ignored"])
        .env("SCALE_APART", "1")
        .env("XDG_DATA_HOME", &data)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&data).unwrap();
    print!("{}", String::from_utf8_lossy(&out.stdout));
    let wrong = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{wrong}");
    false
}
/// The whole loop of `world run`: what the scripts want, the rules, and what is told and kept. A
/// tenth of the people are characters with scripts, the others came in to play.
#[cfg(feature = "minds")]
#[test]
#[ignore = "a measurement of half a minute"]
fn a_saved_world_keeps_up_with_as_many() {
    use bellward_effects::{
        bots::arena,
        link::{
            World,
            sheet::{Folder, Ground, Sheet, peek, peek_ground},
        },
    };
    use bellward_mind::{Draft, Mind, guide};
    const LED: usize = PEOPLE / 10;

    let _one = alone();
    if !apart("a_saved_world_keeps_up_with_as_many") {
        return;
    }
    // The handbook's fighter, for whom everybody is a foe.
    let text = (guide("examples").unwrap().split("```lua").skip(1))
        .filter_map(|p| p.split_once('\n')?.1.split("```").next())
        .find(|t| t.contains("state.fight"))
        .unwrap()
        .replace("[\"THEIR NAME\"] = true", "")
        .replace("p == sparring()", "not p.friend");
    let folder = Folder::open("wide", "test", true).unwrap();
    let ground = Ground {
        seed: 77,
        ..Ground::default()
    };
    folder.save_ground(&ground).unwrap();
    for i in 0..LED {
        let mut mind = Mind::new(i as u64);
        mind.change(Draft::new(&text).unwrap(), "", 0.);
        let kit = arena::kit("fighter").into_iter().map(String::from);
        let mut one = Sheet::new(&format!("P{i}"), 0, kit.collect());
        one.start = Some(anywhere(i));
        one.script = Some(mind.save(0.));
        folder.save(&one).unwrap();
    }
    drop(folder);

    let began = Instant::now();
    let (mut world, mut server) = World::open_to("wide", "test", 0, false, Some(PEOPLE)).unwrap();
    assert!(world.news.is_empty(), "{:?}", world.news);
    let opened = began.elapsed().as_secs_f64();
    let began = Instant::now();
    let guests: Vec<_> = (LED..PEOPLE)
        .map(|i| {
            let id = world.join(&mut server, &part(i, anywhere(i)));
            (id.unwrap(), i)
        })
        .collect();
    let came = began.elapsed().as_secs_f64() * 1e3 / guests.len() as f64;
    println!("a world with {LED} scripts opened in {opened:.1} s, each guest came in {came:.2} ms");
    // Nobody falls, so that the work stays the same. Once, because `stage` makes the world forget
    // who is near whom.
    for id in 0..PEOPLE {
        server.endless(id, true);
        server.stage().0[id].hp = 1e6;
    }
    let mut took: [Vec<f64>; 4] = Default::default();
    let mut cast = 0;
    for t in 0..ticks() {
        let mut since = Instant::now();
        let mut lap = || {
            let ms = since.elapsed().as_secs_f64() * 1e3;
            since = Instant::now();
            ms
        };
        let mut pads = world.before(&server);
        let minds = lap();
        for &(id, i) in &guests {
            pads[id] = pad(&server, id, i, t, true);
        }
        lap();
        server.play_step(pads);
        let rules = lap();
        world.after(&mut server);
        let told = lap();
        if t >= 60 {
            let all = [minds, rules, told, minds + rules + told];
            (took.iter_mut().zip(all)).for_each(|(took, ms)| took.push(ms));
        }
        let effects = server.snapshot().effects.iter();
        cast += effects.filter(|e| e.owner < LED).count();
    }
    let (effects, lie) = (server.snapshot().effects.len(), lying(&server));
    println!(
        "{effects} effects, {lie} lie, {:.0} effects of scripts in a tick",
        cast as f64 / ticks() as f64
    );
    let mut most = 0.;
    for (what, all) in ["minds", "rules", "told", "whole"].iter().zip(took) {
        let longest = all.iter().copied().fold(0., f64::max);
        let [mean, middle, late] = sum(all);
        println!(
            "{what}: mean {mean:6.2} ms, middle {middle:6.2}, 99 of 100 {late:6.2}, longest {longest:6.2}"
        );
        most = late;
    }
    assert!(cast > 0, "no script has cast anything");
    world.close(&server);
    assert_eq!(peek("wide").unwrap().len(), LED);
    let moment = peek_ground("wide").unwrap().unwrap().moment.unwrap();
    assert_eq!(moment.people.len(), PEOPLE);
    assert!(most < GOAL, "{most:.2} ms");
}
