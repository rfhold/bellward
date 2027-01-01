use super::minds::bare;
use super::{keys::Led, *};
use crate::sim::ails::Ail;

#[cfg(feature = "native")]
#[test]
fn summoned_models_hatch_and_move_on_their_floor() {
    use crate::{
        draw::Frame,
        dress::{NOBODY, Shape},
        models::skin,
    };

    let mut s = Server::grounds(35);
    let paint = |s: &Server| {
        let mut frame = Frame::default();
        frame.cam.update(crate::LIVE, s.snapshot());
        frame.paint(s.snapshot());
        frame.figures
    };
    let baseline = paint(&s);
    let (actors, play) = s.stage();
    play.brood_staff(0, &actors[0]);
    let staff = paint(&s);
    assert_eq!(staff.owners, baseline.owners);
    assert_eq!(
        staff
            .draws
            .iter()
            .filter(|d| d.shape == Shape::Spiderling && d.owner == NOBODY)
            .count(),
        2
    );
    let mut draw = |kind, age, shape, mesh: &crate::models::Mesh, triangles: usize| {
        let (_, play) = s.stage();
        play.summons.truncate(1);
        let h = &mut play.summons[0];
        h.kind = kind;
        h.age = age;
        h.lift = 2.;
        let at = crate::draw::pos(h.at, h.lift);
        let figs = paint(&s);
        assert_eq!(figs.owners, baseline.owners);
        let d = figs
            .draws
            .iter()
            .find(|d| d.shape == shape && d.owner == NOBODY)
            .unwrap();
        assert_eq!(figs.draws.len(), baseline.draws.len() + 1);
        assert_eq!(mesh.indices.len(), triangles * 3);
        mesh.indices
            .iter()
            .map(|&i| {
                let p = skin(&mesh.corners[i as usize], &figs.mats[d.first as usize..]) - at;
                let y = if kind == Boss::Bats { 1.5 } else { 0. };
                assert!(p.distance(Vec3::Y * y) < 0.6, "{shape:?} {p}");
                p
            })
            .collect::<Vec<_>>()
    };
    for (age, broken, triangles) in [(89, false, 614), (90, true, 288)] {
        draw(
            Boss::Eggs,
            age,
            Shape::Egg { broken },
            &Beast::egg_look(broken).mesh,
            triangles,
        );
    }
    for (kind, shape, mesh, triangles) in [
        (
            Boss::Eggs,
            Shape::Spiderling,
            &Beast::spiderling_look().mesh,
            636,
        ),
        (Boss::Bats, Shape::Bat, &Beast::bat_look().mesh, 456),
    ] {
        let a = draw(kind, 96, shape, mesh, triangles);
        let b = draw(kind, 100, shape, mesh, triangles);
        assert!(
            a.iter()
                .zip(&b)
                .any(|(x, y)| (*x - a[0]).distance(*y - b[0]) > 0.01)
        );
    }
}

#[test]
fn wild_bosses_reveal_two_buttons_at_a_time() {
    for kind in [Beast::SpiderQueen, Beast::Dracula, Beast::Troll] {
        let Temper::Fierce(how) = kind.row().temper else {
            panic!()
        };
        for (phase, share) in [1., 0.6, 0.3].into_iter().enumerate() {
            let at = vec2(0., 11.);
            let mut s = Server::crowd(
                5,
                &[part("One", at + Vec2::X * 4., &[]), part("Two", at, &[])],
            );
            bare(&mut s, None);
            s.loose(kind, &[1]);
            let mut seen = std::collections::BTreeSet::new();
            let mut expected = std::collections::BTreeSet::new();
            for m in kind.row().moves {
                if !how.later[phase..]
                    .iter()
                    .any(|later| later.contains(&m.name))
                {
                    expected.insert(m.name);
                }
            }
            let health = whole(kind) * share;
            for tick in 0..60 * 240 {
                let actors = &mut s.state.actors;
                let play = s.state.play.as_mut().unwrap();
                play.land.crowd = None;
                actors[1].hp = health;
                actors[0].hp = 100.;
                actors[0].at = actors[1].at + actors[1].dir * [1.6, 4., 6., -1.6][tick / 240 % 4];
                play.fighters[0].previous_at = actors[0].at;
                s.play_step([Pad::default()]);
                let b = s.snapshot().play.as_ref().unwrap().fighters[1]
                    .beast
                    .as_ref()
                    .unwrap();
                if b.place == Place::Thread {
                    seen.insert("climb");
                }
                seen.extend(b.current().map(|m| m.name));
                if seen == expected {
                    break;
                }
            }
            assert_eq!(seen, expected, "{kind:?} phase {}", phase + 1);
        }
    }
}

#[test]
fn troll_heals_only_when_not_burning() {
    let mut t = Led::possessed(Beast::Troll, &[]);
    t.s.stage().0[0].hp = 5000.;
    t.wait(60);
    let hp = t.me().hp;
    assert!(hp > 5000.);
    for _ in 0..60 {
        t.s.state.actors[0].heat = 1.;
        t.tick();
    }
    assert!(t.me().hp <= hp);
}

#[test]
fn staff_helpers_expire_and_are_bounded() {
    let mut t = Led::possessed(Beast::SpiderQueen, &[]);
    let p = t.me();
    let (_, play) = t.s.stage();
    play.brood_staff(0, &p);
    assert_eq!(play.summons.len(), 2);
    for _ in 0..10 {
        play.brood_staff(0, &p);
    }
    assert_eq!(play.summons.len(), 2);
    t.wait(481);
    assert!(t.play().summons.is_empty());
}

#[test]
#[cfg(feature = "minds")]
fn boss_controllers_choose_in_every_phase_and_reload() {
    use super::super::boss::{Brain, Controllers};
    use super::super::mind::{Me, Scene};
    use Button::*;
    for (kind, expected) in [
        (Beast::Dragon, [Right, Two, Space]),
        (Beast::Dracula, [Right, Space, Three]),
        (Beast::SpiderQueen, [Right, One, Two]),
        (Beast::Troll, [Left, Space, Two]),
    ] {
        let mut s = Server::sandbox(35);
        s.loose(kind, &[1]);
        let brains = Controllers::default();
        for (i, button) in expected.into_iter().enumerate() {
            let (actors, play) = s.stage();
            actors[1].hp = play.most_health(1) * [1., 0.6, 0.2][i];
            let scene = Scene::of(s.snapshot());
            let f = &scene.play.fighters[1];
            let b = f.beast.as_ref().unwrap();
            let me = Me {
                id: 1,
                p: &scene.s.actors[1],
                f,
                b,
                row: kind.row(),
                herd: &scene.play.herds[b.mind.as_ref().unwrap().home],
                ground: ground::Ground::of(kind, &scene.play.land),
                scene: &scene,
            };
            let choices: Vec<_> = me
                .row
                .moves
                .iter()
                .enumerate()
                .filter(|(_, m)| m.from == Place::Ground)
                .map(|(i, _)| i)
                .collect();
            let picked = brains.pick(&me, &choices).map(|j| me.row.moves[j].button);
            assert_eq!(picked, Some(button), "{kind:?} phase {}", i + 1);
            s.play_step(vec![Pad::default()]);
        }
    }
    let mut brain = Brain::new(5);
    let view = serde_json::json!({"time":0,"lag":0,"me":{"at":{"x":0,"y":0},"facing":{"x":1,"y":0},"animal":"troll","belt":{},"skills":{},"runes":{},"most_runes":{}}});
    assert_eq!(brain.choose("press('left') wait(0)", 0., &view), Some(Left));
    assert_eq!(brain.choose("press('2') wait(0)", 1., &view), Some(Two));
    assert_eq!(brain.choose("press(", 2., &view), None);
    assert_eq!(brain.choose("error('oops')", 3., &view), None);
    assert_eq!(
        brain.choose("press('right') wait(0)", 4., &view),
        Some(Right)
    );
}

pub(super) fn try_skill(mut t: Led, key: Button, skill: Boss) {
    let at = t.me().at;
    let gap = match skill {
        Boss::Drink => 1.8,
        Boss::Charge => 5.,
        Boss::Mist => 7.,
        _ => 3.5,
    };
    t.aim = at + Vec2::X * gap;
    t.put(t.aim);
    if skill == Boss::Drink {
        t.s.stage().0[0].hp -= 100.;
    }
    let before = t.me().hp;
    let other = t.other().hp;
    t.tap(key);
    let works = t.until(300, |t| match skill {
        Boss::Field | Boss::Gaze => t.play().fighters[1].ails.has(Ail::Hold),
        Boss::Ice => t.play().fighters[1].ails.has(Ail::Slow),
        Boss::Spray => t.play().fighters[1].ails.has(Ail::Poison),
        Boss::Drink => t.other().hp < other && t.me().hp > before,
        Boss::Mist => t.play().fighters[0].evading() && t.me().at.distance(at) > 1.,
        Boss::Stone => t.play().fighters[0].stone_skin() < 1.,
        Boss::Charge => t.other().hp < other && t.me().at.distance(at) > 2.,
        Boss::Bats | Boss::Dead | Boss::Eggs | Boss::Brood => {
            t.other().hp < other && !t.play().summons.is_empty()
        }
        Boss::Roar | Boss::Slam => t.other().hp < other && t.other().velocity.length() > 1.,
    });
    assert!(works, "{skill:?} at {:?}, target {:?}", t.me(), t.other());
}

#[test]
fn bosses_answer_every_button() {
    for kind in [
        Beast::Troll,
        Beast::Dracula,
        Beast::SpiderQueen,
        Beast::Dragon,
    ] {
        for (i, m) in kind.row().moves.iter().enumerate() {
            println!("{kind:?} {}", m.name);
            keys::try_it(kind, i);
        }
    }
}
