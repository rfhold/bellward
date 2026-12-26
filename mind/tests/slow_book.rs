//! A busy computer can make our own verbs slow, which is no fault of the script.
//! The first book given stays, so this one has a test program of its own.
mod common;
use common::*;
use serde_json::{Value as Json, json};
use std::time::Duration;

fn worked() -> Duration {
    #[repr(C)]
    struct Spec(i64, i64);
    unsafe extern "C" {
        fn clock_gettime(clock: i32, spec: *mut Spec) -> i32;
    }
    let mut spec = Spec(0, 0);
    unsafe { clock_gettime(3, &mut spec) };
    Duration::new(spec.0 as u64, spec.1 as u32)
}
/// Twice as slow as the slowest look measured under load, and an iron bar as slow as the worst one
/// in a real game.
fn slow(name: &str) -> Option<Json> {
    let long = if name == "Iron bar" { 12_000 } else { 2500 };
    let began = worked();
    while worked() - began < Duration::from_micros(long) {
        std::hint::spin_loop();
    }
    Some(json!({"id": "V06", "name": "Bronze bar", "recipe": {"item": "V06"}}))
}
fn play(text: &str) -> Play {
    bellward_mind::know(slow);
    let mut play = Play::new(text);
    play.run(0.1);
    play
}

#[test]
fn one_slow_look_stops_nobody() {
    let play = play("print(recipe('Bronze bar').item) wait(99)");
    assert!(play.failures.is_empty(), "{}", play.failures[0]);
    assert_eq!(play.lines(), ["V06"]);
}
#[test]
fn a_step_held_up_for_long_stops_nobody() {
    let play = play("print(recipe('Iron bar').item) wait(99)");
    assert!(play.failures.is_empty(), "{}", play.failures[0]);
    assert_eq!(play.lines(), ["V06"]);
}
#[test]
fn a_loop_of_slow_looks_is_stopped() {
    for bar in ["Bronze bar", "Iron bar"] {
        let play = play(&format!("while true do recipe('{bar}') end"));
        assert!(play.guard, "{bar}");
        assert_eq!(play.failures[0].message, "Stopped: 4 ms without a `wait`.");
    }
}
