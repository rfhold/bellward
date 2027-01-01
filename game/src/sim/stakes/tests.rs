use super::*;
use crate::sim::{
    Action, Numbers, Pad, Part, Server, WORLD,
    ails::{Ail, Bout},
    ghost,
    items::{Page, index},
    teleport::Why,
};

fn gear() -> Gear {
    let mut g = Gear::default();
    for id in ["A01", "G05", "K02", "Q08", "P01"] {
        g.equip(index(id).unwrap());
    }
    g.book.push(Page {
        item: index("X07").unwrap(),
        uses: 2,
    });
    g.belt[items::PICKAXE] = index("I10");
    for id in [
        "Y16", "Y17", "S90", "S91", "Y18", "A04", "G04", "I07", "P08", "L02", "Y08", "Y05", "D05",
        "R08", "J04", "A05", "T01", "Y06", "K07", "L01",
    ] {
        let mut thing = Thing::new(index(id).unwrap());
        match id {
            "D05" => thing.count = 22,
            "R08" => thing.runes = [7; 7],
            "G04" => thing.pages.push(Page::new("X01")),
            _ => {}
        }
        g.stow(thing).unwrap();
    }
    g
}

fn pair(at: Vec2) -> Server {
    let part = |at| Part {
        name: String::new(),
        at,
        dir: Vec2::X,
        human: 0,
        kit: vec![],
        runes: 0,
        skills: Default::default(),
    };
    let mut s = Server::crowd(5, &[part(at), part(at + Vec2::Y * 2.)]);
    let (actors, play) = s.stage();
    play.land.solid = Some(&WORLD);
    play.items.clear();
    for a in &mut actors[..2] {
        a.lift = WORLD.stand(a.at, 0.);
    }
    play.fighters[0].gear = gear();
    s
}

fn clearing(distance: f32) -> Vec2 {
    (0..64)
        .map(|j| CRATER + Vec2::from_angle(j as f32 * 2.4) * distance)
        .find(|&p| {
            (0..16).all(|k| {
                let q = p + Vec2::from_angle(k as f32 * 2.4) * 2.;
                WORLD.room(q, WORLD.stand(q, 0.)) && WORLD.clear(p, q, WORLD.stand(p, 0.))
            })
        })
        .unwrap()
}

#[test]
fn a_fatal_raw_meal_drops_the_stakes_but_not_the_food_already_eaten() {
    let mut s = pair(clearing(18.));
    let (actors, play) = s.stage();
    actors[0].hp = 4.;
    let mut kept = play.fighters[0].gear.clone();
    let lost = play.stakes(0, &actors[0]).take(&mut kept);
    play.fighters[0]
        .gear
        .stow(Thing::new(index("T10").unwrap()))
        .unwrap();
    s.play_step([Pad {
        pick: Some(Pick::Drink(index("T10").unwrap())),
        ..Default::default()
    }]);
    let (actors, play) = s.stage();
    assert_eq!(actors[0].hp, 0.);
    assert_eq!(play.fighters[0].gear, kept);
    assert_eq!(play.items.len(), lost.len());
}

#[test]
fn a_revive_on_the_fatal_tick_still_costs_exactly_one_set_of_stakes() {
    use crate::sim::{Command, REVIVE_TICKS, Spell::Revive};
    for distance in [86., 18.] {
        let at = clearing(distance);
        let mut s = pair(at);
        let (actors, play) = s.stage();
        actors[0].hp = 0.1;
        actors[1].at = at + Vec2::X;
        actors[1].lift = actors[0].lift;
        actors[1].dir = Vec2::NEG_X;
        let mut kept = play.fighters[0].gear.clone();
        let lost = play.stakes(0, &actors[0]).take(&mut kept);
        s.cast(1, Command::idle(Revive, at), 0., 0, 1);
        for t in 0..REVIVE_TICKS {
            let punch = Pad {
                aim: at,
                action: (t >= REVIVE_TICKS - Action::Punch.delay()).then_some(Action::Punch),
                ..Pad::default()
            };
            s.play_step([Pad::default(), punch]);
        }
        let (actors, play) = s.stage();
        assert!(
            play.touches
                .iter()
                .any(|t| t.id == 0 && t.with == Action::Punch)
        );
        assert!(
            play.touches
                .iter()
                .any(|t| t.id == 0 && t.with == Action::Cast(Revive))
        );
        assert_eq!(actors[0].hp, play.balance.healing.risen);
        assert_eq!(play.items.len(), lost.len());
        assert_eq!(play.fighters[0].gear, kept);
        s.play_step([Pad::default(); 2]);
        assert_eq!(s.stage().1.items.len(), lost.len());
    }
}

#[test]
fn death_in_each_ring_loses_exactly_the_marked_things_to_the_ground() {
    for (i, distance) in [109., 86., 70., 44., 18.].into_iter().enumerate() {
        let at = clearing(distance);
        let mut s = pair(at);
        let (actors, play) = s.stage();
        assert_eq!(ring(at, actors[0].lift), Some(i));
        let marked = play.stakes(0, &actors[0]);
        assert_eq!(
            play.risk(0, &actors[0]),
            Some((i as u8 + 1, marked.clone()))
        );
        let count = |m: &[bool]| m.iter().filter(|&&v| v).count();
        assert_eq!(count(&marked.pack), [3, 6, 10, 15, 18][i]);
        assert_eq!(count(&marked.worn), [0, 0, 0, 1, 4][i]);
        assert_eq!(count(&marked.belt), usize::from(i == 4));
        assert!(!marked.worn[items::NECKLACE] && !marked.pack[2] && !marked.pack[3]);
        assert!(!marked.pack[0] || i == 4);
        if i == 3 {
            assert!(marked.worn[OFF]);
        }
        let mut kept = play.fighters[0].gear.clone();
        let mut shown = marked.marked(&kept);
        let mut expected = marked.take(&mut kept);
        shown.sort_unstable();
        let mut lost: Vec<_> = expected.iter().map(|t| t.item).collect();
        lost.sort_unstable();
        assert_eq!(shown, lost);
        let f = &mut play.fighters[0];
        f.ails
            .give(Ail::Poison, Bout::new(40, i % 2, Action::Knife, 1000.));
        for _ in 0..29 {
            s.play_step([Pad::default(); 2]);
        }
        assert!(s.stage().1.items.is_empty());
        s.play_step([Pad::default(); 2]);
        let (actors, play) = s.stage();
        assert_eq!(actors[0].hp, 0.);
        assert_eq!(play.fighters[0].gear, kept);
        let mut actual: Vec<_> = play.items.iter().map(|l| l.thing.clone()).collect();
        for list in [&mut expected, &mut actual] {
            list.sort_by_key(|t| t.item);
        }
        assert_eq!(actual, expected, "ring {i}");
        actors[1].at = play.items[0].at;
        actors[1].lift = play.items[0].lift;
        let pickup = Pad {
            pickup: true,
            ..Default::default()
        };
        s.play_step([Pad::default(), pickup]);
        assert_eq!(s.stage().1.items.len(), actual.len() - 1);
        s.bury(0);
        let grave = s.stage().1.grave_of(0).unwrap();
        assert_eq!(kept, grave.gear);
        assert!(!ghost::may_take(grave, 1, index("Q08").unwrap()));
    }
}

#[test]
fn the_seal_of_the_watch_is_lost_in_no_ring_and_by_no_outlaw() {
    let seal = index(items::SEAL).unwrap();
    for (distance, outlaw) in [109., 86., 70., 44., 18., 18.]
        .into_iter()
        .zip([false, false, false, false, false, true])
    {
        let mut s = pair(clearing(distance));
        let (actors, play) = s.stage();
        play.seal(0);
        play.fighters[0].outlaw = outlaw;
        let actors = actors.to_vec();
        play.forfeit(0, &actors);
        assert!(!play.items.is_empty());
        assert!(play.items.iter().all(|l| l.thing.item != seal));
        assert_eq!(play.fighters[0].gear.count(seal), 1, "{distance} {outlaw}");
    }
}
#[test]
fn stone_cannot_protect_a_tool_and_two_hands_hold_only_one_weapon() {
    let mut g = Gear::default();
    let n = Numbers::default();
    for _ in 0..PACK_SLOTS - 3 {
        g.stow(Thing::new(index("U06").unwrap())).unwrap();
    }
    for id in ["I10", "Y08", "A05"] {
        g.stow(Thing::new(index(id).unwrap())).unwrap();
    }
    g.equip(index("A08").unwrap());
    let mask = Stakes::select(&g, &n, 0);
    assert!(mask.pack[PACK_SLOTS - 3..].iter().all(|&m| m));
    assert_eq!(mask.take(&mut g).len(), 3);
    let marked = Stakes::select(&g, &n, 3);
    assert!(marked.worn[MAIN] && marked.worn[OFF]);
    assert_eq!(marked.take(&mut g).len(), 16);
    assert_eq!(g.worn[MAIN], None);
    assert_eq!(g.worn[OFF], None);
}

#[test]
fn a_teleport_cannot_collect_a_party_member_in_the_waste() {
    let inside = (0..160)
        .map(|i| CRATER + Vec2::Y * i as f32)
        .take_while(|&p| ring(p, 0.).is_some())
        .last()
        .unwrap();
    let mut s = pair(inside + Vec2::Y);
    let (a, p) = s.stage();
    a[1].at = inside;
    for i in 0..2 {
        p.fighters[i].party = 1;
        p.fighters[i].gear.equip(index("S01").unwrap());
        p.fighters[i].circles = 1;
        p.fighters[i].endless = true;
        a[i].lift = 0.;
    }
    assert_eq!(p.can_travel(1, &a[1], 0, true), Err(Why::Waste));
    assert!(p.company(0, a).is_empty());
    a[1].at = a[0].at;
    assert_eq!(p.company(0, a), [1]);
    assert_eq!(p.can_travel(1, &a[1], 0, false), Ok(()));
    assert_eq!(p.stakes(0, &a[0]), Stakes::default());
    a[0].at = Vec2::new(-215., -105.);
    a[0].lift = cave::FLOOR;
    assert!(cave::PLAN.under(a[0].at));
    assert_eq!(p.stakes(0, &a[0]), Stakes::default());
    assert_eq!(p.can_travel(0, &a[0], 0, true), Ok(()));
}
