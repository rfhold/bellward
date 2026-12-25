//! What steps and machines cost: `cargo run --release --example speed`.
#[path = "../tests/common/mod.rs"]
mod common;
use bellward_mind::{Draft, Mind};
use common::*;
use std::time::{Duration, Instant};

/// Time this thread really ran, without waiting for a core.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn worked() -> Duration {
    unsafe extern "C" {
        fn clock_gettime(clock: i32, spec: *mut [i64; 2]) -> i32;
    }
    let mut spec = [0; 2];
    // SAFETY: this is the timespec of 64 bit Linux, 3 is the clock of the thread.
    unsafe { clock_gettime(3, &mut spec) };
    Duration::new(spec[0] as u64, spec[1] as u32)
}
#[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
fn worked() -> Duration {
    Duration::ZERO
}

/// The script of the design, busy with a foe.
const FIGHTER: &str = r#"
on("hurt", function(e) foe = e.by end)
every(20, function() say("Quiet night.") end)
when(function() return me.health < 35 end, function()
  roll_away(foe)
  cast("mend", me, { hold = 1.5 })
end)
while true do
  foe = nearest("foe")
  local ball = danger(0.5)
  if ball then roll_away(ball) end
  if foe then
    keep_distance(foe, 7)
    cast("bolt", foe, { runes = 2 })
  end
  wait(0.1)
end"#;

fn main() {
    let draft = Draft::new(FIGHTER).unwrap();
    let mut world = World::new();
    for i in 0..5 {
        let mut b = world.bodies[1 + i % 2].clone();
        b.at = p(3. + i as f64, 5.);
        world.bodies.push(b);
    }
    world.fierce = 0.4;
    for n in world.runes.values_mut() {
        *n = 9999.into();
    }
    let mut minds: Vec<_> = (0..32).map(Mind::new).collect();
    let begun = Instant::now();
    for m in &mut minds {
        m.change(draft.clone(), "", 0.);
    }
    println!("a new machine: {:?}", begun.elapsed() / 32);
    let mut each = vec![];
    let mut busy = vec![];
    let mut ticks = vec![Duration::ZERO; 3600];
    let mut worlds: Vec<_> = (0..32).map(|_| world.clone()).collect();
    for (tick, spent) in ticks.iter_mut().enumerate() {
        for (i, (mind, world)) in minds.iter_mut().zip(&mut worlds).enumerate() {
            world.bodies[ME].health = world.bodies[ME].health.max(20.);
            world.bodies[FOE].health = 100.;
            if (tick + i) % 6 == 0 {
                let view = world.view();
                let events = std::mem::take(&mut world.events);
                let (begun, work) = (Instant::now(), worked());
                let t = mind.think::<_, _, Change>(world.now(), &view, &events);
                busy.push(worked() - work);
                let took = begun.elapsed();
                *spent += took;
                each.push(took);
                if let Some(f) = t.failures.first() {
                    eprintln!("FAIL {f}");
                }
                if let Some(c) = t.orders {
                    world.change(c);
                }
            }
            world.step();
        }
    }
    each.sort();
    busy.sort();
    let sum: Duration = ticks.iter().sum();
    println!("a tick with 32 characters: {:?}", sum / 3600);
    println!("the worst tick: {:?}", ticks.iter().max().unwrap());
    println!(
        "one think: {:?}, 99 % under {:?}, worst {:?}",
        sum / each.len() as u32,
        each[each.len() * 99 / 100],
        each.last().unwrap()
    );
    let work: Duration = busy.iter().sum();
    println!(
        "time on the core: a tick {:?}, one think {:?}, 99 % under {:?}, worst {:?}",
        work / 3600,
        work / busy.len() as u32,
        busy[busy.len() * 99 / 100],
        busy.last().unwrap()
    );

    let empty = Draft::new("local n = 0 while true do n += 1 end").unwrap();
    let mut mind = Mind::new(1);
    mind.change(empty, "", 0.);
    let view = world.view();
    let begun = Instant::now();
    let t = mind.think::<_, serde_json::Value, Change>(0., &view, &[]);
    println!(
        "an endless loop: {:?}, {}",
        begun.elapsed(),
        t.failures[0].message
    );
}
