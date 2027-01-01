use super::*;
use crate::sim::{
    Action, BOOK, Beast, Pad, Part, Server, Spell,
    items::{self, PAGES, Page},
    start::START,
};

const GAP: f32 = 2.4;

fn person(at: Vec2) -> Part {
    Part {
        name: "One".into(),
        at,
        dir: Vec2::X,
        human: 1,
        kit: vec![],
        runes: 0,
        skills: Default::default(),
    }
}
/// A mage and somebody in front of him.
fn two() -> Server {
    let mut s = Server::river_with(&[person(START), person(START + Vec2::X * GAP)], |_| false);
    let f = &mut s.stage().1.fighters[0];
    f.endless = true;
    f.gear.equip(items::index("G02").unwrap());
    f.gear.book = PAGES.map(Page::new).to_vec();
    s
}
fn casts(s: &Server, spell: Spell, on: bool) -> Pad {
    let aim = s.snapshot().actors[0].at + Vec2::X * GAP;
    Pad {
        aim,
        ground: aim,
        power: 1,
        action: on.then_some(Action::Cast(spell)),
        ..Pad::default()
    }
}
fn joints(s: &Snapshot, id: usize) -> [Vec3; 17] {
    s.play.as_ref().unwrap().fighters[id].joints(&s.actors[id], s.tick)
}
fn apart(a: &[Vec3; 17], b: &[Vec3; 17]) -> f32 {
    (a.iter().zip(b)).fold(0., |far: f32, (a, b)| far.max(a.distance(*b)))
}
/// How far the picture bends somebody in this tick.
fn bent(s: &Snapshot, id: usize) -> f32 {
    s.recoiled()
        .map_or(0., |r| apart(&joints(&r, id), &joints(s, id)))
}
/// The bend in every tick of one cast.
fn course(s: &mut Server, spell: Spell, hold: u32, ticks: u32) -> Vec<f32> {
    (0..ticks)
        .map(|t| {
            s.play_step([casts(s, spell, t < hold), Pad::default()]);
            bent(s.snapshot(), 1)
        })
        .collect()
}
/// How often it starts anew out of rest.
fn starts(all: &[f32]) -> usize {
    (all.windows(2)).filter(|w| w[0] == 0. && w[1] > 0.).count()
}
fn most(all: &[f32]) -> f32 {
    all.iter().copied().fold(0., f32::max)
}

#[test]
fn each_ice_spell_bends_who_it_hits_once() {
    let [lance, ice, frost] = [(Lance, 22), (Ice, 80), (Flash, 12)].map(|(spell, hold)| {
        let mut s = two();
        let all = course(&mut s, spell, hold, 200);
        assert_eq!(starts(&all), 1, "{spell:?}: {all:?}");
        assert_eq!(all[199], 0., "{spell:?} ends");
        assert_eq!(bent(s.snapshot(), 0), 0., "{spell:?}: not the mage");
        all
    });
    assert!(most(&lance) > 0.35, "{}", most(&lance));
    assert!(most(&ice) > 0.12, "{}", most(&ice));
    assert!(most(&frost) > 0.10, "{}", most(&frost));
    assert!(most(&lance) > most(&ice) && most(&lance) > most(&frost));
    let long = |all: &[f32]| all.iter().filter(|b| **b > 0.).count();
    assert!((18..=27).contains(&long(&lance)), "{}", long(&lance));
    assert!(long(&ice) > 60, "as long as it hits: {}", long(&ice));
    assert!(long(&frost) <= 20, "{}", long(&frost));
    // Held against the stream he stays as he is: no shiver.
    let first = ice.iter().position(|b| *b > 0.).unwrap();
    for w in ice[first + 20..first + 55].windows(2) {
        assert!((w[0] - w[1]).abs() < 0.012, "{w:?}");
    }
}

#[test]
fn a_blow_throws_him_away_from_where_it_came() {
    for turn in [0., FRAC_PI_2, PI, -FRAC_PI_2] {
        let mut s = two();
        s.stage().0[1].dir = Vec2::from_angle(turn);
        let mut far = 0_f32;
        for t in 0..90 {
            let him = s.snapshot().actors[1].at;
            let look = Pad {
                aim: him + Vec2::from_angle(turn) * 4.,
                ..Pad::default()
            };
            s.play_step([casts(&s, Lance, t < 22), look]);
            let now = s.snapshot();
            if let Some(r) = now.recoiled() {
                let (a, b) = (joints(&r, 1), joints(now, 1));
                far = far.max(a[3].x - b[3].x);
                assert!(a[3].x > b[3].x - 0.06, "{turn}: {} {}", a[3], b[3]);
                // No limb grows, and no foot goes through the ground.
                for root in [5, 8, 11, 14] {
                    for k in [root, root + 1] {
                        let long = |j: &[Vec3; 17]| j[k].distance(j[k + 1]);
                        assert!((long(&a) - long(&b)).abs() < 0.01, "{turn} {k}");
                    }
                }
                assert!(a[7].y.min(a[13].y) > b[7].y.min(b[13].y) - 0.02);
            }
        }
        assert!(far > 0.2, "{turn}: {far}");
    }
}

#[test]
fn nobody_flinches_inside_the_ice() {
    for (spell, hold) in [(Lance, 22), (Ice, 80), (Flash, 12)] {
        // Ice takes who is wet at once.
        let mut s = two();
        s.stage().1.fighters[1].wet = 5.;
        let mut iced = 0;
        for t in 0..100 {
            s.play_step([casts(&s, spell, t < hold), Pad::default()]);
            let now = s.snapshot();
            if now.play.as_ref().unwrap().fighters[1].frozen > 0. {
                iced += 1;
                // What had begun before ends at once.
                let most = if iced < 9 { 0.03 } else { 0. };
                assert!(bent(now, 1) <= most, "{spell:?} {t}: {}", bent(now, 1));
            }
        }
        assert!(iced > 20, "{spell:?}: {iced}");

        // Whoever it closes round in the middle of a flinch comes to rest without a jump.
        let mut s = two();
        let (mut closed, mut before) = (None, None);
        for t in 0..100_u32 {
            s.play_step([casts(&s, spell, t < hold), Pad::default()]);
            if closed.is_none() && bent(s.snapshot(), 1) > 0.08 {
                s.stage().1.fighters[1].frozen = 1.25;
                closed = Some(t);
            }
            let now = s.snapshot();
            let drawn = now.recoiled();
            let pose = joints(drawn.as_ref().unwrap_or(now), 1);
            if let Some(since) = closed {
                let moved = before.map_or(0., |b| apart(&pose, &b));
                assert!(moved < 0.16, "{spell:?} {t}: {moved}");
                if t > since + 8 && t < since + 60 {
                    assert_eq!(bent(now, 1), 0., "{spell:?} {t}");
                }
            }
            before = Some(pose);
        }
        assert!(closed.is_some(), "{spell:?}");
    }
}

#[test]
fn other_elements_show_what_they_showed() {
    for spell in BOOK.into_iter().chain([Vortex, Breath]) {
        if matches!(spell, Ice | Flash) {
            continue;
        }
        let mut s = two();
        for t in 0..120 {
            s.play_step([casts(&s, spell, t < 70), Pad::default()]);
            assert!(s.snapshot().recoiled().is_none(), "{spell:?} {t}");
        }
    }
}

#[test]
fn the_world_goes_on_as_if_nobody_looked() {
    for (spell, hold) in [(Lance, 22), (Ice, 80), (Flash, 12)] {
        let [seen, unseen] = [true, false].map(|look| {
            let mut s = two();
            let mut all = vec![];
            for t in 0..120 {
                // He walks, then strikes back.
                let he = Pad {
                    movement: if t < 60 { Vec2::Y } else { Vec2::ZERO },
                    aim: START,
                    action: (t >= 60).then_some(Action::Cast(Spell::Push)),
                    ..Pad::default()
                };
                s.play_step([casts(&s, spell, t < hold), he]);
                if look {
                    let _ = s.snapshot().recoiled();
                }
                let now = s.snapshot();
                let f = &now.play.as_ref().unwrap().fighters[1];
                // The pose for a picture never gets into the world.
                assert!(f.shown.is_none());
                all.push(format!("{:?} {:?} {}", now.actors, now.effects, f.stamina));
            }
            all
        });
        assert!(seen == unseen, "{spell:?}");
    }
}

#[test]
fn none_where_a_pose_could_break() {
    let mut s = two();
    let mut hit = None;
    for t in 0..90 {
        s.play_step([casts(&s, Lance, t < 22), Pad::default()]);
        if bent(s.snapshot(), 1) > 0.3 {
            hit = Some(s.snapshot().clone());
            break;
        }
    }
    let hit = hit.expect("a hit");
    let with = |change: &dyn Fn(&mut Fighter, &mut Actor)| {
        let mut s = hit.clone();
        change(&mut s.play.as_mut().unwrap().fighters[1], &mut s.actors[1]);
        bent(&s, 1)
    };
    assert!(with(&|_, _| ()) > 0.3);
    assert_eq!(with(&|_, a| a.hp = 0.), 0., "dead");
    assert_eq!(with(&|f, _| f.depth = 1.2), 0., "a swimmer");
    let fall = |f: &mut Fighter, _: &mut Actor| f.leap = Some(Default::default());
    assert_eq!(with(&fall), 0., "who falls from the island in the sky");
}

#[test]
fn an_animal_keeps_its_own_clip() {
    for (spell, hold, hurts) in [(Lance, 22, true), (Ice, 80, false), (Flash, 12, false)] {
        let people = [person(START), person(START - Vec2::X * 6.)];
        let mut s = Server::river_with(&people, |b| b == Beast::Wolf);
        let f = &mut s.stage().1.fighters[0];
        f.endless = true;
        f.gear.equip(items::index("G02").unwrap());
        f.gear.book = PAGES.map(Page::new).to_vec();
        let (actors, play) = s.stage();
        (actors[2].at, actors[2].lift) = (START + Vec2::X * GAP, actors[0].lift);
        play.fighters[2].previous_at = actors[2].at;
        let (mut hurt, mut met) = (false, false);
        for t in 0..100 {
            s.play_step([casts(&s, spell, t < hold), Pad::default()]);
            let now = s.snapshot();
            assert_eq!(bent(now, 2), 0.);
            met |= now.actors[2].chill > 0.;
            let f = &now.play.as_ref().unwrap().fighters[2];
            hurt |= format!("{:?}", f.beast).contains("hurt: Some");
        }
        assert!(met, "{spell:?}");
        assert_eq!(hurt, hurts, "{spell:?}");
    }
}
