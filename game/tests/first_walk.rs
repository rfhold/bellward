//! The first press of the key that walks to the cursor. The map of the world is made once in each
//! process, so this test has one of its own.
use bellward_effects::{
    Frame, LIVE,
    bots::way::Walk,
    sim::{Pad, Server},
};
use glam::Vec2;
use std::time::{Duration, Instant};

#[test]
fn nobody_waits_for_the_map() {
    // The map alone takes longer.
    let soon = Duration::from_millis(300);
    for mut s in [Server::sandbox(35), Server::world()] {
        s.play_step([Pad::default()]);
        let mut frame = Frame::default();
        frame.cam.update(LIVE, s.snapshot());
        frame.paint(s.snapshot());
        let mut walk = Walk::default();
        let begun = Instant::now();
        walk.prepare(s.snapshot());
        walk.press();
        let way = walk.step(&frame, Vec2::new(0.1, 0.1), s.snapshot(), true, false);
        let took = begun.elapsed();
        assert!(way.is_some_and(|way| way != Vec2::ZERO), "{way:?}");
        assert!(took < soon, "{took:?}");
    }
}
