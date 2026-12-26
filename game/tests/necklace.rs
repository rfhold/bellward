//! The Threefold pendant: every damage of its wearer counts three times, once, and nothing else.
mod fixed;
use bellward_effects::sim::{Action::*, Spell::*, items::*, *};
use glam::{Vec2, vec2};

const AT: Vec2 = Vec2::new(-1., 1.2);
/// So much that no stroke comes near the end of it, and little enough for fine steps.
const HEALTH: f32 = 2000.;
/// All but Link, Mend and Revive, which heal and would cut that health down to what is allowed.
const SPELLS: [Spell; 18] = [
    Beam, Orb, Nova, Fire, Spark, Inferno, Chain, Burst, Strike, Shield, Wall, Dome, Push, Gust,
    Vortex, Ice, Flash, Lance,
];
/// These have to hurt, or the test would compare nothing with nothing.
const HURTS: [Spell; 9] = [Beam, Orb, Nova, Fire, Spark, Inferno, Chain, Burst, Strike];

fn part(name: &str, at: Vec2, kit: &[&'static str]) -> Part {
    Part {
        name: name.into(),
        at,
        dir: Vec2::X,
        human: 0,
        kit: kit.to_vec(),
        runes: 0,
        skills: Default::default(),
    }
}
/// Two people on open grass. The first has all pages and endless runes.
fn pair(a: Vec2, b: Vec2, kit: &[&'static str], worn: bool) -> Server {
    fixed::numbers();
    let mut s = Server::crowd(5, &[part("One", a, kit), part("Two", b, &[])]);
    s.endless(0, true);
    if worn {
        s.equip(0, THREEFOLD);
    }
    let (actors, play) = s.stage();
    play.items.clear();
    for a in actors.iter_mut().filter(|a| a.kind.rooted()) {
        (a.kind, a.hp) = (Body::Gone, 0.);
    }
    actors[1].hp = HEALTH;
    if play.fighters[0]
        .gear
        .item(OFF)
        .is_some_and(|i| i.kind == items::Kind::Book)
    {
        play.fighters[0].gear.book = PAGES.map(Page::new).to_vec();
    }
    s
}
fn pad(action: Action, power: u8, aim: Vec2) -> Pad {
    Pad {
        aim,
        ground: aim,
        action: Some(action),
        power,
        ..Pad::default()
    }
}
/// Holds something for so many ticks, and gives the world some time after that. Tells where the
/// other one is in the moments after the first hit.
fn act(s: &mut Server, pad: Pad, held: u32, all: u32) -> Vec<Vec2> {
    let mut way = vec![];
    for t in 0..all {
        let action = pad.action.filter(|_| t < held);
        s.play_step([Pad { action, ..pad }, Pad::default()]);
        let other = &s.snapshot().actors[1];
        if other.hp < HEALTH && way.len() < 20 {
            way.push(other.at);
        }
    }
    way
}
fn lost(s: &Server) -> f32 {
    HEALTH - s.snapshot().actors[1].hp
}
fn threefold(plain: f32, worn: f32, what: &str) {
    assert!(
        (worn - 3. * plain).abs() < 0.03 + plain * 0.0001,
        "{what}: {plain} and {worn}"
    );
}
/// The pushes were the same. A body that tumbles for long makes more of the last digit.
fn same_push(a: &(Server, Vec<Vec2>), b: &(Server, Vec<Vec2>), what: &str) {
    assert_eq!(a.1.len(), b.1.len(), "{what}");
    for (p, q) in a.1.iter().zip(&b.1) {
        assert!(p.distance(*q) < 1e-5, "{what}: {p} and {q}");
    }
    for (p, q) in a.0.snapshot().actors.iter().zip(&b.0.snapshot().actors) {
        assert!(p.at.distance(q.at) < 0.05, "{what}: {} and {}", p.at, q.at);
    }
}

#[test]
fn every_weapon_hits_three_times_as_hard() {
    let arms: [(Action, &[&str]); 9] = [
        (Sword, &["A03"]),
        (Knife, &["B02"]),
        (Knife, &["B02", "B04"]),
        (Axe, &["I05"]),
        (Pick, &["I02"]),
        (Punch, &[]),
        (Punch, &["I16"]),
        (Staff, &["E03"]),
        (Wand, &["F02"]),
    ];
    for (action, kit) in arms {
        // Long enough for every stroke of a row.
        let run = |worn| {
            let mut s = pair(AT, AT + Vec2::X * 0.9, kit, worn);
            let way = act(&mut s, pad(action, 1, AT + Vec2::X * 5.), 100, 130);
            (s, way)
        };
        let (plain, worn) = (run(false), run(true));
        let what = format!("{action:?} with {kit:?}");
        assert!(lost(&plain.0) > 1., "{what} never hit");
        threefold(lost(&plain.0), lost(&worn.0), &what);
        same_push(&plain, &worn, &what);
    }
}
#[test]
fn arrows_take_it_along_when_they_are_loosed() {
    for held in [4, 90] {
        let run = |worn| {
            let mut s = pair(AT, AT + Vec2::X * 3., &["C02", "D03"], worn);
            let way = act(&mut s, pad(Bow, 1, AT + Vec2::X * 3.), held, held + 60);
            (s, way)
        };
        let (plain, worn) = (run(false), run(true));
        assert!(lost(&plain.0) > 1.);
        threefold(lost(&plain.0), lost(&worn.0), "an arrow");
        same_push(&plain, &worn, "an arrow");
    }
}
#[test]
fn every_spell_in_every_form_hurts_three_times_as_much() {
    for spell in SPELLS {
        let mut most = 0_f32;
        for (power, held, gap) in [1, 2, 3]
            .into_iter()
            .flat_map(|p| [1, 40, 150].map(|h| (p, h)))
            .flat_map(|(p, h)| [1.6, 3.4].map(|g| (p, h, g)))
        {
            let run = |worn| {
                let mut s = pair(AT, AT + Vec2::X * gap, &["F02", "G02"], worn);
                let way = act(
                    &mut s,
                    pad(Cast(spell), power, AT + Vec2::X * gap),
                    held,
                    held + 120,
                );
                (s, way)
            };
            let (plain, worn) = (run(false), run(true));
            let what = format!("{spell:?}*{power} held for {held} at {gap}");
            threefold(lost(&plain.0), lost(&worn.0), &what);
            same_push(&plain, &worn, &what);
            most = most.max(lost(&plain.0));
        }
        println!("{spell:?} took {most:.1}");
        assert!(most > 1. || !HURTS.contains(&spell), "{spell:?} never hurt");
    }
}
/// The pond carries lightning to those the spell does not reach, and back to its caster.
#[test]
fn water_carries_the_threefold_damage_to_others_only() {
    let pond = vec2(1., -6.);
    let run = |worn| {
        let mut s = pair(pond, pond + Vec2::X * 1.6, &["F02", "G02"], worn);
        s.stage().0[0].hp = HEALTH;
        act(&mut s, pad(Cast(Burst), 1, pond + Vec2::X * 1.6), 1, 60);
        let own = HEALTH - s.snapshot().actors[0].hp;
        (own, lost(&s))
    };
    let ((own, other), (own_worn, other_worn)) = (run(false), run(true));
    println!("in the water {own} {other}, with the pendant {own_worn} {other_worn}");
    assert!(own > 0.);
    assert_eq!(own, own_worn);
    threefold(other, other_worn, "in the water");
}
#[test]
fn healing_stays_as_it_is() {
    let run = |worn, spell, hp| {
        let mut s = pair(AT, AT + Vec2::X * 1.4, &["F02", "G02"], worn);
        let actors = s.stage().0;
        (actors[0].hp, actors[1].hp) = (20., hp);
        let mut all = vec![];
        for t in 0..160 {
            let cast = pad(Cast(spell), 2, AT + Vec2::X * 1.4);
            let action = cast.action.filter(|_| t < 90);
            let own = (t == 100).then_some(4);
            s.play_step([
                Pad {
                    action,
                    own,
                    ..cast
                },
                Pad::default(),
            ]);
            all.push([0, 1].map(|i| s.snapshot().actors[i].hp.to_bits()));
        }
        all
    };
    for (spell, hp) in [(Mend, 20.), (Link, 20.), (Revive, 0.)] {
        let plain = run(false, spell, hp);
        assert_eq!(plain, run(true, spell, hp), "{spell:?}");
        assert!(f32::from_bits(plain.last().unwrap()[1]) > hp, "{spell:?}");
    }
}
#[test]
fn trees_and_rocks_fall_no_sooner() {
    let run = |worn, kit: &[&'static str], action, rock: bool| {
        fixed::numbers();
        let mut s = Server::crowd(5, &[part("One", AT, kit), part("Two", vec2(12., 12.), &[])]);
        s.endless(0, true);
        if worn {
            s.equip(0, THREEFOLD);
        }
        let of = |b: Body| b.rooted() && (b == Body::Rock) == rock;
        let near = |a: &&Actor| a.at.distance(AT);
        let rooted = s.snapshot().actors.iter().filter(|a| of(a.kind));
        let target = *rooted.min_by(|a, b| near(a).total_cmp(&near(b))).unwrap();
        let gap = target.radius() + if kit.contains(&"F02") { 1.6 } else { 0.7 };
        s.stage().0[0].at = target.at - Vec2::X * gap;
        act(&mut s, pad(action, 1, target.at), 100, 130);
        let left = (s.snapshot().actors.iter()).map(|a| (a.hp.to_bits(), a.kind));
        let left: Vec<_> = left.skip(2).collect();
        let whole = Server::crowd(5, &[part("One", AT, kit), part("Two", vec2(12., 12.), &[])]);
        let touched =
            (whole.snapshot().actors.iter().skip(2).zip(&left)).any(|(a, b)| a.hp.to_bits() != b.0);
        assert!(touched, "{action:?} did nothing");
        left
    };
    let axe: &[&str] = &["I04"];
    let works = [
        (axe, Axe, false),
        (&["I08"], Pick, true),
        (&["F02"], Cast(Beam), false),
        (&["F02"], Cast(Orb), true),
    ];
    for (kit, action, rock) in works {
        let plain = run(false, kit, action, rock);
        assert!(plain == run(true, kit, action, rock), "{action:?}");
    }
}
#[test]
fn a_shield_bears_three_times_as_much() {
    let run = |worn, action, kit: &[&'static str]| {
        let mut s = pair(AT, AT + Vec2::X, kit, worn);
        s.equip(1, "H02");
        s.stage().0[1].dir = -Vec2::X;
        let guard = pad(Block, 1, AT - Vec2::X * 3.);
        let mut least = fixed::STAMINA;
        for t in 0..70 {
            let mut blow = pad(action, 1, AT + Vec2::X * 3.);
            blow.action = blow.action.filter(|_| t == 30);
            s.play_step([blow, guard]);
            least = least.min(s.snapshot().play.as_ref().unwrap().fighters[1].stamina);
        }
        fixed::STAMINA - least
    };
    for (action, kit) in [(Punch, &[][..]), (Knife, &["B01"])] {
        let plain = run(false, action, kit);
        assert!(plain > 0., "{action:?} was not stopped");
        threefold(plain, run(true, action, kit), "on a shield");
    }
}
#[test]
fn it_ends_with_the_pendant_and_follows_its_number() {
    let slash = pad(Sword, 1, AT + Vec2::X * 5.);
    let start = |worn| pair(AT, AT + Vec2::X * 0.9, &["A03"], worn);
    let mut plain = start(false);
    let mut off = start(true);
    let stow = Pad {
        pick: Some(items::Pick::Stow(NECKLACE)),
        ..Pad::default()
    };
    for (s, first) in [(&mut plain, Pad::default()), (&mut off, stow)] {
        s.play_step([first, Pad::default()]);
        act(s, slash, 100, 130);
    }
    let gear = |s: &Server| s.snapshot().play.as_ref().unwrap().fighters[0].gear.clone();
    assert!(gear(&off).item(NECKLACE).is_none());
    assert_eq!(gear(&off).count(index(THREEFOLD).unwrap()), 1);
    assert_eq!(lost(&plain).to_bits(), lost(&off).to_bits());

    let text = include_str!("data/balance.txt");
    let five = text.replace("Threefold pendant | 3", "Threefold pendant | 5");
    let mut s = start(true);
    s.rebalance(Numbers::from(Balance::read(&five).unwrap()));
    s.play_step([Pad::default(); 2]);
    // New numbers cut the health down to what is allowed.
    s.stage().0[1].hp = HEALTH;
    act(&mut s, slash, 100, 130);
    assert!((lost(&s) - 5. * lost(&plain)).abs() < 0.03);
}
#[test]
fn dropped_it_serves_whoever_takes_it() {
    let mut s = pair(AT, AT + Vec2::X * 0.9, &[], true);
    let let_go = Pad {
        pick: Some(items::Pick::DropWorn(NECKLACE)),
        ..Pad::default()
    };
    let take = Pad {
        pickup: true,
        ..Pad::default()
    };
    s.play_step([let_go, Pad::default()]);
    s.play_step([Pad::default(), take]);
    let worn = |id: usize| {
        let play = s.snapshot().play.as_ref().unwrap();
        play.fighters[id].gear.item(NECKLACE).map(|i| i.id)
    };
    assert_eq!([worn(0), worn(1)], [None, Some(THREEFOLD)]);
    let blow = pad(Punch, 1, AT - Vec2::X * 3.);
    for t in 0..30 {
        let action = blow.action.filter(|_| t == 0);
        s.play_step([Pad::default(), Pad { action, ..blow }]);
    }
    let punch = fixed::numbers().strike(Punch).unwrap();
    assert_eq!(s.snapshot().actors[0].hp, 100. - 3. * punch);
}
