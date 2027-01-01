use super::{keys::Led, *};

#[cfg(feature = "native")]
#[test]
fn the_mesh_changes_with_the_move() {
    use crate::dress::Shape;
    let drawn = |t: &Led| {
        let mut frame = crate::Frame::default();
        frame.moon_shadows = true;
        frame.cam.update(crate::LIVE, t.s.snapshot());
        assert!(frame.cam.eye.y > 0.5);
        frame.paint(t.s.snapshot());
        let figures = &frame.figures;
        assert!(figures.mats.iter().all(|pair| pair[0].is_finite()));
        figures
            .draws
            .iter()
            .filter(|d| figures.owners.get(d.owner as usize) == Some(&0))
            .map(|d| d.shape)
            .collect::<Vec<_>>()
    };
    let mut t = Led::new(Beast::Werewolf, &[]);
    assert!(drawn(&t).iter().any(|m| matches!(m, Shape::Body { .. })));
    assert!(drawn(&t).contains(&Shape::WolfShadow));
    t.tap(Button::One);
    assert_eq!(drawn(&t), [Shape::Beast(Beast::Werewolf)]);
    let mut t = Led::new(Beast::Goblin, &[]);
    t.tap(Button::Right);
    t.wait(40);
    assert_eq!(drawn(&t), [Shape::BareGoblin]);
    assert_eq!(
        Beast::Goblin.look().mesh.indices.len() - Beast::bare_goblin().mesh.indices.len(),
        112 * 3
    );
    t.wait(50);
    assert_eq!(drawn(&t), [Shape::Beast(Beast::Goblin)]);
    let mut t = Led::new(Beast::Vampire, &[]);
    t.bring(Place::Air);
    assert_eq!(drawn(&t), [Shape::Bat]);
    assert!(!Beast::bat_look().mesh.indices.is_empty());
    t.wait(30);
    t.tap(Button::One);
    assert!(t.until(200, |t| t.is_at(Place::Ground)));
    assert_eq!(drawn(&t), [Shape::Beast(Beast::Vampire)]);
}

pub(super) fn try_it(t: &mut Led, m: &Move, u: Upright, damage: f32) {
    let from = t.me().at;
    let at = from + Vec2::X * 4.;
    t.aim = at;
    match u {
        Upright::Knife | Upright::Dart | Upright::Boulder => {
            t.put(at);
            #[cfg(feature = "minds")]
            t.s.trace(true);
            t.tap(m.button);
            assert!(t.until(150, |t| !t.play().missiles.is_empty()));
            assert_eq!(t.other().hp, 100.);
            assert_eq!(t.body().knife_away(), u == Upright::Knife);
            assert!(t.until(40, |t| t.other().hp < 100.));
            assert_eq!(100. - t.other().hp, damage);
            #[cfg(feature = "minds")]
            assert!(t.play().trace.changes().iter().any(|c|matches!(c,
                crate::sim::trace::Change::Health{id:1,by:0,before,after,via:crate::sim::trace::Via::Blow(Action::Natural(with),None)}
                if Some(*with)==u.strike() && before-after==damage)));
            assert_eq!(t.other().heat > 0., u == Upright::Dart);
            assert!(t.until(150, |t| t.body().free()));
            assert!(!t.body().knife_away());
        }
        Upright::Arrow => {
            t.put(at);
            t.tap(m.button);
            assert!(t.until(90, |t| !t.play().arrows.is_empty()));
            assert_eq!(t.other().hp, 100.);
            assert!(t.until(40, |t| t.other().hp < 100.));
            assert!((100. - t.other().hp - damage).abs() < 0.01);
            assert!(t.until(150, |t| t.body().free()));
        }
        Upright::Wail => {
            t.put(at);
            t.tap(m.button);
            assert!(t.until(60, |t| t.play().fighters[1].stamina < 70.));
            assert_eq!(t.other().hp, 100.);
        }
        Upright::Blink | Upright::Pass | Upright::Mist => {
            t.tap(m.button);
            let [start, end] = u.step(t.body()).unwrap();
            assert!(t.until(60, |t| t.me().at.distance(from) > 3.));
            assert!((start..=end).contains(&t.body().act.unwrap().time));
        }
        Upright::Change => {
            assert!(t.body().human_shape());
            t.tap(m.button);
            assert!(!t.body().human_shape());
            t.wait(190);
            assert!(!t.body().human_shape());
            t.tap(m.button);
            assert!(t.until(150, |t| t.body().human_shape()));
        }
    }
}

#[test]
fn a_zombie_rises_once_unless_burned() {
    for burn in [false, true] {
        let mut t = Led::new(Beast::Zombie, &[]);
        if burn {
            t.s.stage().0[0].heat = 0.7;
            t.wait(60);
        }
        t.s.stage().0[0].hp = 0.;
        assert_eq!(t.until(240, |t| t.me().hp > 0.), !burn);
        if !burn {
            assert_eq!(t.me().hp, whole(Beast::Zombie) * 0.25);
            t.wait(180);
            t.s.stage().0[0].hp = 0.;
            assert!(!t.until(300, |t| t.me().hp > 0.));
        }
    }
}

#[test]
fn drink_returns_only_health_actually_taken() {
    let mut t = Led::possessed(Beast::Vampire, &[]);
    t.s.stage().0[0].hp = 100.;
    t.s.stage().0[1].hp = 6.;
    t.aim = t.me().at + Vec2::X;
    t.put(t.aim);
    t.tap(Button::Right);
    assert!(t.until(80, |t| t.other().hp == 0.));
    assert_eq!(t.me().hp, 106.);
}

#[test]
fn both_claws_strike_on_their_own_beat() {
    let mut t = Led::possessed(Beast::Werewolf, &[]);
    t.aim = t.me().at + Vec2::X;
    t.put(t.aim);
    t.tap(Button::Left);
    let mut hits = vec![];
    for _ in 0..110 {
        let old = t.other().hp;
        t.tick();
        if t.other().hp < old {
            hits.push(t.body().act.unwrap().time);
        }
    }
    assert_eq!(hits.len(), 2);
    for (time, want) in hits.iter().zip([0.7333, 1.1333]) {
        assert!((time - want).abs() < DT * 1.1);
    }
}

#[test]
fn only_pass_crosses_a_wall() {
    let (p, q) = places::walls(0.85, 1., 0.6)
        .into_iter()
        .find(|(p, q)| WORLD.room(*q, 0.) && !WORLD.clear(*p, *q, 0.))
        .unwrap();
    for kind in [Beast::Ghost, Beast::Vampire, Beast::Imp] {
        let mut t = Led::outside(kind);
        t.stand(p);
        t.put(START);
        t.aim = q;
        t.tap(Button::Space);
        t.wait(52);
        assert_eq!(
            t.me().at.distance(q) < 0.2,
            kind == Beast::Ghost,
            "{kind:?} {p} {q} {}",
            t.me().at
        );
        assert!(WORLD.room(t.me().at, t.me().lift));
    }
}

#[test]
fn a_ghost_haunts_through_a_wall() {
    let (p, q) = places::walls(0.85, 1., 0.6)
        .into_iter()
        .find(|(p, q)| WORLD.room(*q, 0.) && !WORLD.clear(*p, *q, 0.))
        .unwrap();
    let mut t = Led::outside(Beast::Ghost);
    t.stand(p);
    t.put(START);
    t.aim = q;
    t.tap(Button::One);
    t.wait(36);
    assert!(!WORLD.clear(p, t.me().at, 0.), "{p} {q} {}", t.me().at);
    assert!(WORLD.room(t.me().at, t.me().lift));
}
/// The long way through walls is for wild ones.
#[test]
fn a_ghost_that_somebody_leads_haunts_no_farther_than_it_passes() {
    let mut t = Led::new(Beast::Ghost, &[]);
    t.aim = t.me().at + Vec2::X * 10.;
    t.seat(1, vec2(-18., -18.), 0.);
    t.tap(Button::One);
    let mut most = 0_f32;
    for _ in 0..60 {
        let at = t.me().at;
        t.tick();
        most = most.max(t.me().at.distance(at));
    }
    assert!((3. ..3.6).contains(&most), "{most} m at once");
}
#[test]
fn projectiles_and_wails_stop_at_walls_and_floors() {
    let (p, q) = places::walls(0.85, 1., 0.6)
        .into_iter()
        .find(|(p, q)| WORLD.room(*q, 0.) && !WORLD.clear(*p, *q, 0.))
        .unwrap();
    for (kind, key) in [
        (Beast::Ghost, Button::Right),
        (Beast::Goblin, Button::Right),
        (Beast::Ogre, Button::Right),
        (Beast::Imp, Button::Left),
    ] {
        let mut t = Led::outside(kind);
        t.stand(p);
        t.put(q);
        t.s.stage().0[0].dir = (q - p).normalize();
        t.aim = q;
        t.tap(key);
        assert!(t.body().act.is_some());
        for _ in 0..165 {
            t.tick();
            assert_eq!(t.other().hp, 100., "{kind:?}");
            assert_eq!(t.play().fighters[1].stamina, 100., "{kind:?}");
        }
        let mut t = Led::new(kind, &[]);
        t.aim = t.me().at + Vec2::X * 4.;
        t.seat(1, t.aim, 4.);
        t.tap(key);
        for _ in 0..165 {
            t.seat(1, t.aim, 4.);
            t.tick();
            assert_eq!(t.other().hp, 100., "{kind:?}");
            assert_eq!(t.play().fighters[1].stamina, 100., "{kind:?}");
        }
    }
}
