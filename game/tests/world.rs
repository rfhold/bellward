//! Checks for the painted world of the training grounds.
//! Run with `--nocapture` for vertices and paint time.
mod fixed;
use bellward_effects::{
    Frame,
    sim::{Action::Cast, Kind, LIVE, Pad, Server, Snapshot, Spell},
};
use std::time::Instant;

fn look(server: &Server, zoom: f32, yaw: f32) -> Frame {
    let mut frame = Frame::default();
    frame.cam.zoom = zoom;
    frame.cam.yaw = yaw;
    frame.cam.ratio = 1280. / 780.;
    frame.cam.update(LIVE, server.snapshot());
    frame.paint(server.snapshot());
    frame
}

#[test]
fn the_world_is_deterministic_and_finite() {
    let server = fixed::sandbox(35);
    for (zoom, yaw) in [(1., 0.), (0.79, 1.57), (1.8, 3.14)] {
        let (a, b) = (look(&server, zoom, yaw), look(&server, zoom, yaw));
        assert_eq!(a.solid.len(), b.solid.len());
        for (v, w) in a.solid.iter().chain(&a.fx).zip(b.solid.iter().chain(&b.fx)) {
            assert_eq!((v.position, v.color, v.ink), (w.position, w.color, w.ink));
            assert!(v.position.iter().chain(&v.color).all(|x| x.is_finite()));
        }
    }
}

#[test]
fn water_is_the_first_transparent_layer() {
    let frame = look(&fixed::sandbox(35), 1., 0.);
    let kinds: Vec<f32> = frame.fx.iter().map(|v| v.ink[2]).collect();
    let end = kinds.iter().position(|&k| k != 141.).unwrap();
    assert!(end > 0 && kinds[end..].iter().all(|&k| k != 141.));
}

/// Seconds from the start of a Gust until all its grass stands again, as `SETTLED` in spells/gale.rs.
const SETTLED: f32 = 2.8;
/// How far rising grass may be from where a fresh frame puts it, in metres. The most in this test is 0.052,
/// a corner of a plant 1.8 seconds after the start of the first Gust.
const BENT: f32 = 0.06;
/// Gusts by owner and first tick, with the tick when they were last seen.
#[derive(Default)]
struct Gusts(Vec<(usize, u32, u32)>);
impl Gusts {
    fn watch(&mut self, state: &Snapshot) {
        let all = state.effects.iter();
        for v in all.filter(|v| matches!(v.kind, Kind::Wave(Spell::Gust))) {
            let first = state.tick - (v.age * 60.).round() as u32;
            self.0.retain(|w| (w.0, w.1) != (v.owner, first));
            self.0.push((v.owner, first, state.tick));
        }
    }
    /// One is over and its grass still rises. A fresh frame can not know of it.
    fn settling(&self, tick: u32) -> bool {
        let rises = |w: &(usize, u32, u32)| w.2 < tick && ((tick - w.1) as f32) < SETTLED * 60.;
        self.0.iter().any(rises)
    }
}

/// A frame that has cached the world must draw what a fresh one draws. Only plants may be up to `bent` away.
fn same(kept: &mut Frame, server: &Server, when: &str, bent: f32) {
    kept.cam.update(LIVE, server.snapshot());
    kept.paint(server.snapshot());
    let fresh = look(server, kept.cam.zoom, kept.cam.yaw);
    assert_eq!(kept.solid.len(), fresh.solid.len(), "{when}");
    for (a, b) in kept.solid.iter().zip(&fresh.solid) {
        assert_eq!((a.color, a.ink[2]), (b.color, b.ink[2]), "{when}");
        let off = (0..3).map(|i| (a.position[i] - b.position[i]).abs());
        let most = if a.ink[2] == 146. { bent } else { 0.02 };
        // Shadows cross the pond bank in steps, so leave them out.
        assert!(a.ink[2] == 14. || off.fold(0., f32::max) < most, "{when}");
    }
}

#[test]
fn cached_trees_rocks_and_items_follow_the_simulation() {
    use Spell::*;
    let mut kept = look(&fixed::sandbox(35), 1., 0.);
    let mut seen = vec![];
    for (name, target, spell) in [
        ("burn", 6, Fire),
        ("cut", 6, Beam),
        ("melt", 7, Fire),
        ("quarry", 7, Beam),
        ("chill", 6, Ice),
        ("wind", 6, Gust),
    ] {
        let mut server = fixed::sandbox(35);
        let start = server.snapshot().actors[target];
        let mut now = start;
        let mut gusts = Gusts::default();
        // Long enough for the grass to stand again after the last Gust.
        for t in 0..if spell == Gust { 420 } else { 300 } {
            let pad = Pad {
                aim: start.at,
                ground: start.at,
                action: (t < 200).then_some(Cast(spell)),
                // Walk off afterwards, so everything drawn before it changes size.
                movement: if t < 200 {
                    glam::Vec2::ZERO
                } else {
                    glam::Vec2::Y
                },
                ..Pad::default()
            };
            server.play_step([pad, Pad::default()]);
            if t == 199 {
                now = server.snapshot().actors[target];
            }
            let state = server.snapshot();
            gusts.watch(state);
            if t % 3 != 2 {
                kept.paint(state);
            } else {
                let bent = if gusts.settling(state.tick) {
                    BENT
                } else {
                    0.02
                };
                same(&mut kept, &server, &format!("{name} {t}"), bent);
            }
        }
        assert!(!gusts.settling(server.snapshot().tick), "{name}");
        seen.push((name, now.hp < start.hp || now.chill > 0. || now.heat > 0.));
        // A new layout moves every tree and rock at once.
        same(&mut kept, &fixed::sandbox(77), "new layout", 0.02);
    }
    assert!(seen[..5].iter().all(|s| s.1), "{seen:?}");
}

#[test]
fn an_item_dropped_in_the_grass_stays_clear() {
    let mut server = fixed::sandbox(35);
    let mut frame = look(&server, 1., 0.);
    let leaves = |f: &Frame| f.solid.iter().filter(|v| v.ink[2] == 146.).count();
    let before = leaves(&frame);
    // Walk off with a sword and drop it in the grass.
    server.equip(0, "A03");
    let mut hidden = false;
    for t in 0..400 {
        let pad = Pad {
            movement: glam::vec2(-0.6, 1.),
            drop: t % 20 == 10,
            pickup: t % 20 == 0,
            ..Pad::default()
        };
        server.play_step([pad, Pad::default()]);
        frame.cam.update(LIVE, server.snapshot());
        frame.paint(server.snapshot());
        let items = &server.snapshot().play.as_ref().unwrap().items;
        for v in frame.solid.iter().filter(|v| v.ink[2] == 146.) {
            let p = glam::vec2(v.position[0], v.position[2]);
            hidden |= v.position[1] > 0.02 && items.iter().any(|l| l.at.distance(p) < 0.1);
        }
    }
    assert!(before > 0 && !hidden);
}

#[test]
fn report_vertices_and_paint_time() {
    let server = fixed::sandbox(35);
    for zoom in [0.79, 1., 1.8] {
        let mut frame = look(&server, zoom, 0.);
        let mut runs = [0.; 9];
        for run in &mut runs {
            let start = Instant::now();
            for _ in 0..40 {
                frame.paint(server.snapshot());
            }
            *run = start.elapsed().as_secs_f32() * 1000. / 40.;
        }
        runs.sort_by(f32::total_cmp);
        println!(
            "zoom {zoom}: solid {} fx {} paint {:.2} ms",
            frame.solid.len(),
            frame.fx.len(),
            runs[4]
        );
    }
}
