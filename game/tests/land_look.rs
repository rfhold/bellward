//! Checks and timings for the drawn land of the world.
mod fixed;
use bellward_effects::{Frame, LIVE, sim::Server};
use glam::{Vec2, vec2};
use std::time::Instant;

fn stand(server: &mut Server, at: Vec2) {
    let (actors, _) = server.stage();
    actors[0].at = at;
}
fn look(server: &Server, zoom: f32, yaw: f32) -> Frame {
    let mut frame = Frame::default();
    frame.cam.zoom = zoom;
    frame.cam.yaw = yaw;
    frame.cam.ratio = 16. / 9.;
    frame.cam.update(LIVE, server.snapshot());
    frame.paint(server.snapshot());
    frame
}
/// Run with `--ignored --nocapture`: milliseconds for one whole picture on the processor.
#[test]
#[ignore]
fn report_frame_times() {
    for (name, at) in [
        ("village", vec2(44., 6.)),
        ("start", vec2(33.5, -4.6)),
        ("pond", vec2(1., -1.)),
        ("dense wood", vec2(-128., 74.)),
        ("river", vec2(-50., 36.)),
        ("stone bridge", vec2(29., 52.)),
        ("harbor", vec2(94., 98.)),
        ("farms", vec2(-28., 104.)),
        ("mine", vec2(-120., -2.)),
    ] {
        let mut server = fixed::world();
        for zoom in [0.79, 1.4] {
            stand(&mut server, at);
            let begin = Instant::now();
            let mut frame = look(&server, zoom, 0.4);
            let first = begin.elapsed().as_secs_f32() * 1000.;
            let mut runs = [0.; 41];
            for run in &mut runs {
                stand(&mut server, at);
                let start = Instant::now();
                frame.cam.update(LIVE, server.snapshot());
                frame.paint(server.snapshot());
                *run = start.elapsed().as_secs_f32() * 1000.;
            }
            runs.sort_by(f32::total_cmp);
            // Walking at sprint speed plants new ground all the time.
            let mut walk = [0.; 60];
            for (i, run) in walk.iter_mut().enumerate() {
                stand(&mut server, at + vec2(0.12, 0.05) * i as f32);
                let start = Instant::now();
                frame.cam.update(LIVE, server.snapshot());
                frame.paint(server.snapshot());
                *run = start.elapsed().as_secs_f32() * 1000.;
            }
            walk.sort_by(f32::total_cmp);
            println!(
                "{name:13} zoom {zoom:4}: solid {:7} fx {:6} median {:5.2} ms, walking {:5.2} worst {:5.2}, first {:6.1}",
                frame.solid.len(),
                frame.fx.len(),
                runs[20],
                walk[30],
                walk[59],
                first
            );
        }
    }
}

/// The game reads a model when it is first seen, so a file it cannot read would stop it far from the start.
#[test]
fn every_landmark_can_be_drawn() {
    use bellward_effects::terrain::{Site, TERRAIN};
    let mut server = fixed::world();
    let mut seen = std::collections::HashSet::new();
    for m in &TERRAIN.landmarks {
        let Site::Local(id, _) = m.site else { continue };
        if seen.insert(id) {
            println!("{}", TERRAIN.models[id].name);
            stand(&mut server, m.at);
            look(&server, 1., 0.);
        }
    }
    assert!(seen.len() > 100, "{}", seen.len());
}
#[test]
fn lamps_and_benches_stand_clear_of_houses_and_water() {
    use bellward_effects::{build::land::LAND, terrain::TERRAIN};
    let t = &*TERRAIN;
    let mut bad = vec![];
    let mut check = |what: &str, p: glam::Vec2| {
        let wall = LAND.at(p)[3];
        // At the edge of a dock a lamp leaves room to walk past.
        let deck = t.deck(p).map(|(d, _)| d.width / 2. - d.along(p).y.abs());
        let wet = t.shore(p) > -0.3 && deck.is_none();
        let field = t.field(p).is_some();
        if wall < 0.45 || deck.is_some_and(|d| d > 0.3) || wet || field || t.cliff(p).is_some() {
            bad.push(format!("{what} {p} wall {wall} shore {}", t.shore(p)));
        }
    };
    t.lanterns.iter().for_each(|p| check("lantern", *p));
    t.benches.iter().for_each(|(p, _)| check("bench", *p));
    for line in &t.fences {
        for w in line.windows(2) {
            let n = w[0].distance(w[1]).ceil() as usize;
            (0..=n).for_each(|k| check("fence", w[0].lerp(w[1], k as f32 / n as f32)));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
#[ignore = "prints which decks run into a building"]
fn report_houses_on_decks() {
    use bellward_effects::{build::land::LAND, terrain::TERRAIN};
    for (i, d) in TERRAIN.decks.iter().enumerate() {
        let way = (d.b - d.a).normalize();
        for k in 0..=(d.length() * 2.) as usize {
            let p = d.a + way * k as f32 * 0.5;
            let wall = [-1.1f32, 0., 1.1].map(|s| LAND.at(p + way.perp() * s)[3]);
            if wall.iter().any(|w| *w < 0.3) {
                println!("deck {i} at {p}: walls {wall:?}");
            }
        }
    }
}
