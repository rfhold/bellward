use super::*;

fn piece(cut: Cut, seed: usize) -> Shard {
    let ice = Crystal {
        at: Vec3::Y,
        axis: Vec3::X,
        long: 0.4,
        wide: 0.2,
        roll: 0.,
        cut,
        thin: Vec3::ZERO,
        seed,
        crack: 0.,
        hoar: 0.,
        cover: 1.,
    };
    Shard {
        ice,
        kick: Vec3::ZERO,
        spin: 0.,
        wait: 0.,
        life: 1.6,
        run: Vec3::ZERO,
        pull: PULL,
        melt: MELTS,
    }
}
fn broken(key: usize, tick: u32, at: Vec2) -> Rubble {
    let pieces = (0..35).map(|i| piece(if i < 5 { Cut::Block } else { Cut::Spike }, key * 50 + i));
    Rubble {
        key,
        tick,
        at,
        lift: 0.,
        pieces: pieces.collect(),
    }
}
fn left(r: &Rubble, age: f32) -> usize {
    r.pieces.iter().filter(|p| age < p.life).count()
}

#[test]
fn only_a_crowd_of_lances_leaves_less() {
    let mut far = vec![
        broken(1, 100, Vec2::ZERO),
        broken(2, 100, Vec2::X),
        broken(3, 100, Vec2::X * 40.),
        broken(4, 300, Vec2::ZERO),
    ];
    thin_out(&mut far);
    for r in &far {
        assert!(r.pieces.iter().all(|p| p.life == 1.6 && p.melt == MELTS));
    }
    let mut crowd: Vec<_> = (0..6).map(|i| broken(i, 100, Vec2::X * i as f32)).collect();
    thin_out(&mut crowd);
    for r in &crowd {
        let blocks = r.pieces[..5].iter().filter(|p| p.life > 0.4).count();
        assert_eq!(blocks, 2);
        assert!(left(r, 0.1) == 35 && left(r, 0.3) < 14 && left(r, 0.75) == 0);
    }
}

#[test]
fn a_crowd_looks_the_same_however_often_and_in_whatever_order_it_is_seen() {
    let all = || (0..6).map(|i| broken(i, 100 + 3 * i as u32, Vec2::X * i as f32));
    let mut once: Vec<_> = all().collect();
    thin_out(&mut once);
    let mut grown: Vec<Rubble> = vec![];
    for r in all() {
        grown.insert(0, r);
        thin_out(&mut grown);
        thin_out(&mut grown);
    }
    for r in &once {
        let other = grown.iter().find(|o| o.key == r.key).unwrap();
        for (a, b) in r.pieces.iter().zip(&other.pieces) {
            assert!((a.life - b.life).abs() < 1e-5, "{} {}", a.life, b.life);
        }
        // A piece never melts at a jump when a later lance joins.
        assert!(r.pieces.iter().all(|p| p.melt <= p.life));
    }
}
