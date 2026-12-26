//! What a tick of the world costs with twelve characters. Run by hand:
//! `cargo test --release --test tick_cost -- --ignored --nocapture`
use bellward_effects::sim::{Action, Spell, *};
use glam::{Vec2, vec2};
use std::time::Instant;

/// Four stand at the mine, four in the village and four at the timber camp.
const PLACES: [Vec2; 3] = [vec2(-120., -2.), vec2(37.4, -5.6), vec2(-88., 46.)];

fn run() -> Vec<f64> {
    let people: Vec<_> = (0..12)
        .map(|i| Part {
            name: format!("P{i}"),
            at: PLACES[i % 3] + Vec2::from_angle(i as f32) * 3.,
            dir: Vec2::X,
            human: i % 6,
            kit: vec![if i % 4 == 0 { "I02" } else { "I01" }],
            runes: 5000,
            skills: Default::default(),
        })
        .collect();
    let mut s = Server::river(&people);
    let mut took = vec![];
    for t in 0..2400_usize {
        let pads: Vec<_> = (0..12)
            .map(|i| {
                let at = s.snapshot().actors[i].at;
                let way = Vec2::from_angle(t as f32 * 0.02 + i as f32);
                Pad {
                    aim: at + way * 4.,
                    ground: at + way * 3.,
                    movement: way,
                    sprint: (t + i * 40) % 400 > 200,
                    action: (t >= 1200 && (t + i * 7) % 60 < 40).then(|| match i % 4 {
                        0 => Action::Pick,
                        1 => Action::Cast(Spell::Orb),
                        2 => Action::Cast(Spell::Beam),
                        _ => Action::Axe,
                    }),
                    power: 1,
                    ..Default::default()
                }
            })
            .collect();
        let start = Instant::now();
        s.play_step(&pads);
        took.push(start.elapsed().as_secs_f64() * 1000.);
    }
    took
}

#[test]
#[ignore = "a measurement"]
fn twelve_characters() {
    // The fastest of each tick counts, so that other work on the machine does not.
    let runs: Vec<_> = (0..7).map(|_| run()).collect();
    let ticks: Vec<f64> = (0..runs[0].len())
        .map(|t| runs.iter().map(|r| r[t]).fold(f64::MAX, f64::min))
        .collect();
    for (name, part) in [("walking", &ticks[..1200]), ("acting", &ticks[1200..])] {
        let mut v = part.to_vec();
        v.sort_by(f64::total_cmp);
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        println!(
            "{name}: mean {mean:.3} ms, 99% {:.3} ms, longest {:.3} ms",
            v[v.len() * 99 / 100],
            v[v.len() - 1]
        );
    }
}

/// Twelve work at the stations of the smithy and the smelter, the dearest that a tick can be here.
fn at_work(busy: bool) -> Vec<f64> {
    let item = |name| items::named(name).unwrap();
    let kinds = [
        (Station::Furnace, item("Bronze bar")),
        (Station::Anvil, item("Bronze knife")),
    ];
    let places: Vec<_> = (BENCHES.iter())
        .filter_map(|b| Some((b, kinds.iter().find(|k| k.0 == b.station)?.1)))
        .collect();
    let people: Vec<_> = (0..12)
        .map(|i| {
            let b = places[i % places.len()].0;
            Part {
                name: format!("P{i}"),
                at: b.stands[i / places.len() % b.stands.len()],
                dir: Vec2::X,
                human: i % 6,
                kit: vec!["I16"],
                runes: 100,
                skills: Default::default(),
            }
        })
        .collect();
    let mut s = Server::river(&people);
    for f in &mut s.stage().1.fighters[..12] {
        let ore = ["Log", "Copper ore", "Tin ore", "Bronze bar"];
        let all = ore
            .iter()
            .flat_map(|name| vec![items::Thing::new(item(name)); 6]);
        f.gear.pack = all.collect();
    }
    let mut took = vec![];
    let mut works = 0;
    for t in 0..1200_usize {
        let pads: Vec<_> = (0..12)
            .map(|i| {
                let (b, item) = places[i % places.len()];
                let at = Vec2::new(b.at.x, b.at.z);
                Pad {
                    aim: at,
                    ground: at,
                    make: (busy && t % 600 == 0).then_some(Make::Begin { item, count: 6, at }),
                    ..Default::default()
                }
            })
            .collect();
        let start = Instant::now();
        s.play_step(&pads);
        took.push(start.elapsed().as_secs_f64() * 1000.);
        let all = &s.snapshot().play.as_ref().unwrap().fighters[..12];
        works += all.iter().filter(|f| f.making.is_some()).count();
    }
    assert!(!busy || works > 12 * 400, "they work: {works}");
    took
}
#[test]
#[ignore = "a measurement"]
fn twelve_at_the_stations() {
    for busy in [false, true] {
        let runs: Vec<_> = (0..7).map(|_| at_work(busy)).collect();
        let fastest = |t: usize| runs.iter().map(|r| r[t]).fold(f64::MAX, f64::min);
        let mut v: Vec<f64> = (0..runs[0].len()).map(fastest).collect();
        v.sort_by(f64::total_cmp);
        println!(
            "{}: mean {:.3} ms, 99% {:.3} ms",
            if busy { "making" } else { "standing there" },
            v.iter().sum::<f64>() / v.len() as f64,
            v[v.len() * 99 / 100]
        );
    }
}
