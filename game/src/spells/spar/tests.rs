use super::*;

fn pieces() -> Vec<Shard> {
    let roll = 97.;
    let seed = (97, roll);
    spar_pieces(
        pos(glam::Vec2::ZERO, 1.12),
        Vec3::X,
        -Vec3::X,
        3.3,
        1.7,
        seed,
    )
}

#[test]
fn the_large_pieces_make_up_the_whole_lance() {
    let mut next = 0;
    for p in &pieces()[..5] {
        let Cut::Spar(from, to) = p.ice.cut else {
            panic!("not cut out of the lance")
        };
        assert_eq!(from, next);
        assert!((p.ice.at.x - (-3.3 + 0.033 * f32::from(from))).abs() < 1e-4);
        next = to;
    }
    assert_eq!(next, 100);
}

#[test]
fn every_piece_falls_at_once_and_lies_its_own_way() {
    let frame = Frame::default();
    let all = pieces();
    for p in &all {
        let high = |age: f32| {
            let c = frame.lying(p, age);
            c.at.y + 0.5 * c.long * c.axis.y
        };
        assert!(high(0.45) < 0.25, "it hangs at {}", high(0.45));
    }
    let ways: Vec<f32> = (all[..5].iter())
        .map(|p| frame.lying(p, 0.9).axis)
        .map(|a| (a.z / a.x).atan())
        .collect();
    let spread = ways.iter().copied().fold(f32::MIN, f32::max)
        - ways.iter().copied().fold(f32::MAX, f32::min);
    assert!(spread > 0.8, "{ways:?}");
}

#[test]
fn a_held_lance_passes_the_head_from_every_side() {
    let mut frame = Frame::default();
    frame.cam.eye = vec3(0.3, 0.8, 0.52).normalize();
    for hand in 0..2 {
        let mut free = 0;
        for i in 0..72 {
            let dir = pos(circle(TAU * i as f32 / 72.), 0.);
            let arm = if hand == 0 { -0.145 } else { 0.145 };
            let line = pos(flat(dir).perp() * arm, 1.12) + frame.beside(dir, hand);
            let across = frame.cam.eye.cross(dir).normalize();
            let apart = (line - UP * 1.64).dot(across).abs();
            free += usize::from(apart > 0.4);
        }
        // It changes sides twice on the way round.
        assert!(free >= 70, "{free}");
    }
}
