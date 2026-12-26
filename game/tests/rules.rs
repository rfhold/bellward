//! What spells, pages, packs and guards cost, on a server alone.
mod fixed;
use bellward_effects::sim;
use bellward_effects::sim::{
    Action::*, Kind::*, Spell::*, items::Pick as Choice, items::*, rules::*, *,
};
use fixed::*;
use glam::{Vec2, vec2};

const SPELLS: [Spell; 21] = [
    Beam, Orb, Nova, Fire, Spark, Inferno, Chain, Burst, Strike, Shield, Wall, Dome, Link, Mend,
    Revive, Push, Gust, Vortex, Ice, Flash, Lance,
];

/// The first character alone with an Herbal that holds every page. Number 1 stands at `x`.
fn yard(x: f32) -> Server {
    let mut s = fixed::grounds(35);
    let (actors, play) = s.stage();
    for (i, a) in actors.iter_mut().enumerate().skip(1) {
        a.at = vec2(-20., 20.) - vec2(0., i as f32 * 0.6);
    }
    actors[1].at = Vec2::X * x;
    play.fighters[1].gear = Gear::default();
    play.items.clear();
    let gear = &mut play.fighters[0].gear;
    gear.equip(index("G02").unwrap());
    gear.book = PAGES.map(Page::new).to_vec();
    s
}
fn at(action: Action, power: u8) -> Pad {
    Pad {
        aim: Vec2::X * 6.,
        ground: Vec2::X * 6.,
        action: Some(action),
        power,
        ..Default::default()
    }
}
fn cast(spell: Spell, power: u8) -> Pad {
    at(Cast(spell), power)
}
fn off(pad: Pad) -> Pad {
    Pad {
        action: None,
        ..pad
    }
}
/// Play and collect every event of the first character.
fn run(s: &mut Server, pad: Pad, n: u32) -> Vec<Event> {
    let mut all = vec![];
    for _ in 0..n {
        s.play_step([pad, Pad::default()]);
        all.extend(me(s).events.iter().copied());
    }
    all
}
fn me(s: &Server) -> &Fighter {
    &s.snapshot().play.as_ref().unwrap().fighters[0]
}
fn gear(s: &mut Server) -> &mut Gear {
    &mut s.stage().1.fighters[0].gear
}
fn left(s: &Server, spell: Spell) -> u16 {
    me(s).gear.runes()[spell.element()]
}
fn set(s: &mut Server, spell: Spell, n: u16) {
    gear(s).pack[0].runes[spell.element()] = n;
}
fn hp(s: &Server, id: usize) -> f32 {
    s.snapshot().actors[id].hp
}
fn count(s: &Server, kind: sim::Kind) -> usize {
    let fx = &s.snapshot().effects;
    fx.iter().filter(|e| e.kind == kind && e.owner == 0).count()
}
fn pick(s: &mut Server, pick: Choice) -> Vec<Event> {
    let pad = Pad {
        pick: Some(pick),
        ..Default::default()
    };
    run(s, pad, 1)
}
/// Put things on the ground right here and press the pickup key once for each.
fn take(s: &mut Server, thing: Thing) -> Vec<Event> {
    let here = s.snapshot().actors[0].at;
    let lift = 0.;
    s.stage().1.items.push(Loose {
        thing,
        at: here,
        lift,
    });
    let pad = Pad {
        pickup: true,
        ..Default::default()
    };
    run(s, pad, 1)
}
fn thing(id: &str) -> Thing {
    Thing::new(index(id).unwrap())
}

#[test]
fn every_form_costs_1_3_or_7_runes_of_its_element() {
    for spell in SPELLS {
        for (power, cost) in [(1, 1), (2, 3), (3, 7)] {
            let mut s = yard(9.);
            let pad = cast(spell, power);
            // Long enough to act once, short enough not to pay again.
            let hold = if spell.stream() || matches!(spell, Push | Inferno) {
                12
            } else {
                1
            };
            run(&mut s, pad, hold);
            run(&mut s, off(pad), 90);
            let mut expected = [100; 7];
            expected[spell.element()] -= cost;
            assert_eq!(me(&s).gear.runes(), expected, "{spell:?} {power}");
        }
    }
}
#[test]
fn a_refused_cast_spends_nothing_and_says_why_once() {
    for spell in SPELLS {
        for (power, have) in [(1, 0), (2, 2), (3, 6)] {
            let mut s = yard(9.);
            set(&mut s, spell, have);
            let pages = me(&s).gear.book.clone();
            let why = Refusal::Runes(spell.element());
            assert_eq!(me(&s).can_cast(spell, power, numbers()), Err(why));
            let said = run(&mut s, cast(spell, power), 80);
            assert_eq!(said, [Event::Refused(why)], "{spell:?} {power}");
            assert_eq!(left(&s, spell), have);
            assert_eq!(me(&s).gear.book, pages);
            assert!(s.snapshot().effects.iter().all(|e| e.owner != 0));
            // Letting go and asking again says it again.
            run(&mut s, Pad::default(), 1);
            assert_eq!(run(&mut s, cast(spell, power), 3).len(), 1);
        }
    }
}
#[test]
fn streams_pay_every_second_and_stop_when_the_runes_run_out() {
    for spell in [Beam, Fire, Chain, Link, Ice] {
        for (power, cost) in [(1, 1), (2, 3), (3, 7)] {
            let mut s = yard(9.);
            run(&mut s, cast(spell, power), 7 + 5 * STREAM_TICKS - 1);
            assert_eq!(left(&s, spell), 100 - 5 * cost, "{spell:?} {power}");
            run(&mut s, cast(spell, power), 1);
            assert_eq!(left(&s, spell), 100 - 6 * cost, "{spell:?} {power}");
        }
        let mut s = yard(9.);
        set(&mut s, spell, 2);
        let said = run(&mut s, cast(spell, 1), 240);
        assert_eq!(said, [Event::RanOut(spell.element())]);
        assert_eq!((left(&s, spell), count(&s, Ray(spell))), (0, 0));
    }
}
#[test]
fn held_area_spells_and_shields_pay_every_two_seconds() {
    for spell in SPELLS.into_iter().filter(|s| s.lasting()) {
        let start = cast_ticks(spell, 2);
        let mut s = yard(12.);
        run(&mut s, cast(spell, 2), start + 2 * UPKEEP_TICKS - 1);
        assert_eq!(left(&s, spell), 100 - 6, "{spell:?}");
        assert_eq!(me(&s).sustains(), Some(spell));
        run(&mut s, cast(spell, 2), 1);
        assert_eq!(left(&s, spell), 100 - 9, "{spell:?}");
        // One page use however long it lasts.
        if let Some(page) = spell.page() {
            let now = me(&s).gear.book.iter().find(|p| p.item == page).unwrap();
            let id = ITEMS[usize::from(page)].id;
            assert_eq!(now.uses, Page::new(id).uses - 1);
        }
        let mut s = yard(12.);
        set(&mut s, spell, 1);
        let said = run(&mut s, cast(spell, 1), start + UPKEEP_TICKS + 40);
        assert_eq!(said, [Event::RanOut(spell.element())], "{spell:?}");
        assert!(me(&s).sustains().is_none());
        assert_eq!(count(&s, Ward(spell)), 0);
    }
}
#[test]
fn a_held_burst_goes_on_with_a_third_of_its_strength() {
    for (spell, full) in [(Nova, 25.), (Burst, 22.)] {
        let mut s = yard(1.2);
        s.stage().0[1].hp = 1000.;
        run(&mut s, cast(spell, 1), 40);
        assert!((hp(&s, 1) - (1000. - full)).abs() < 0.01, "{spell:?}");
        for n in 1..=3 {
            s.stage().0[1].at = Vec2::X * 1.2;
            run(&mut s, cast(spell, 1), ECHO_TICKS);
            let lost = 1000. - hp(&s, 1);
            let expected = full * (1. + ECHO_MIGHT * n as f32);
            assert!((lost - expected).abs() < 0.05, "{spell:?} {n}: {lost}");
        }
        // Out of the smaller reach, within the first.
        let mut s = yard(3.8);
        run(&mut s, cast(spell, 1), 240);
        assert!((hp(&s, 1) - (100. - full)).abs() < 0.01, "{spell:?}");
    }
}
#[test]
fn a_held_revive_heals_slowly_and_raises_nobody_again() {
    let mut s = yard(1.5);
    s.stage().0[1].hp = 0.;
    run(&mut s, cast(Revive, 1), 60);
    assert_eq!(hp(&s, 1), 50.);
    run(&mut s, cast(Revive, 1), 180);
    let slow = hp(&s, 1) - 50.;
    assert!(slow > 10. && slow < 30., "{slow}");
    s.stage().0[1].hp = 0.;
    run(&mut s, cast(Revive, 1), 200);
    assert_eq!(hp(&s, 1), 0.);
}
#[test]
fn walls_and_domes_last_while_held_and_their_old_time_when_tapped() {
    for spell in [Wall, Dome] {
        let mut s = yard(12.);
        run(&mut s, cast(spell, 1), 1);
        run(&mut s, off(cast(spell, 1)), 130);
        assert_eq!(count(&s, Ward(spell)), 1);
        run(&mut s, off(cast(spell, 1)), 30);
        assert_eq!(count(&s, Ward(spell)), 0);
        let mut s = yard(12.);
        run(&mut s, cast(spell, 1), 600);
        assert_eq!(count(&s, Ward(spell)), 1);
        run(&mut s, off(cast(spell, 1)), 24);
        assert_eq!(count(&s, Ward(spell)), 0);
        // Let go early: it ends soon, but not at once.
        let mut s = yard(12.);
        run(&mut s, cast(spell, 1), 50);
        run(&mut s, off(cast(spell, 1)), 24);
        assert_eq!(count(&s, Ward(spell)), 0);
    }
    let mut s = yard(9.);
    run(&mut s, cast(Vortex, 1), 600);
    assert_eq!(count(&s, Wave(Vortex)), 1);
    run(&mut s, off(cast(Vortex, 1)), 24);
    assert_eq!(count(&s, Wave(Vortex)), 0);
}
#[test]
fn hits_on_a_held_shield_or_its_caster_cost_runes_but_not_too_often() {
    for (spell, power) in [(Shield, 3), (Wall, 1), (Dome, 1), (Mend, 1)] {
        let mut s = yard(5.);
        let hold = Pad {
            ground: Vec2::X * 2.5,
            ..cast(spell, power)
        };
        run(&mut s, hold, 30);
        let before = left(&s, spell);
        let beam = Pad {
            aim: Vec2::ZERO,
            ..cast(Beam, 1)
        };
        // One second of beam after its start, within the first paid two seconds.
        for _ in 0..67 {
            s.play_step([hold, beam]);
        }
        let spent = before - left(&s, spell);
        assert!((3..=5).contains(&spent), "{spell:?}: {spent}");
    }
    // One arrow or blow is one rune.
    let mut s = yard(1.6);
    s.equip(1, "A01");
    let hold = cast(Shield, 1);
    run(&mut s, hold, 10);
    let before = left(&s, Shield);
    for t in 0..20 {
        let mut swing = at(Sword, 1);
        swing.aim = Vec2::ZERO;
        swing.action = swing.action.filter(|_| t == 0);
        s.play_step([hold, swing]);
    }
    assert_eq!(before - left(&s, Shield), 1);
    assert!((me(&s).stamina - (STAMINA - 24.)).abs() < 0.01);
}
#[test]
fn orb_bolt_and_lance_take_their_time_by_level_and_repeat() {
    for spell in [Orb, Spark, Lance] {
        for (power, ticks) in [(1, 18), (2, 42), (3, 72)] {
            let mut s = yard(-9.);
            // A tap finishes its cast.
            run(&mut s, cast(spell, power), 1);
            run(&mut s, off(cast(spell, power)), ticks - 2);
            assert_eq!(count(&s, Shot(spell)), 0, "{spell:?} {power}");
            assert_eq!(left(&s, spell), 100);
            let part = me(&s).progress().unwrap();
            assert!((part - (ticks - 1) as f32 / ticks as f32).abs() < 0.001);
            run(&mut s, off(cast(spell, power)), 1);
            assert_eq!(count(&s, Shot(spell)), 1, "{spell:?} {power}");
            assert_eq!(left(&s, spell), 100 - rune_cost(power));
            run(&mut s, off(cast(spell, power)), 200);
            assert_eq!(left(&s, spell), 100 - rune_cost(power));

            let mut s = yard(-9.);
            run(&mut s, cast(spell, power), 3 * ticks + 2 * CAST_REST);
            assert_eq!(left(&s, spell), 100 - 3 * rune_cost(power));
        }
    }
}
#[test]
fn an_interrupted_cast_spends_nothing() {
    for spell in [Orb, Spark, Lance, Gust, Push, Inferno] {
        for case in 0..3 {
            let mut s = yard(-9.);
            let pages = me(&s).gear.book.clone();
            run(&mut s, cast(spell, 2), 15);
            match case {
                0 => {
                    let roll = Pad {
                        roll: true,
                        ..cast(spell, 2)
                    };
                    run(&mut s, roll, 1);
                }
                1 => s.shove(0, glam::Vec3::X * 300.),
                _ => s.stage().1.fighters[0].frozen = 1.,
            }
            run(&mut s, cast(spell, 2), 3);
            run(&mut s, Pad::default(), 60);
            assert_eq!(left(&s, spell), 100, "{spell:?} {case}");
            assert_eq!(me(&s).gear.book, pages);
        }
    }
}
#[test]
fn push_gathers_while_held_and_a_tap_gives_two_fifths() {
    let reach = |hold: u32| {
        let mut s = yard(20.);
        run(&mut s, cast(Push, 1), hold);
        assert_eq!((count(&s, Ray(Push)), left(&s, Push)), (0, 100));
        let mut far = 0_f32;
        for _ in 0..50 {
            run(&mut s, off(cast(Push, 1)), 1);
            let rays = s.snapshot().effects.iter();
            let push = rays.filter(|e| e.kind == Ray(Push));
            far = push.map(|e| e.a.distance(e.b)).fold(far, f32::max);
        }
        assert_eq!(left(&s, Push), 99);
        far
    };
    let [tap, half, full, more] = [1, 27, PUSH_TICKS, 200].map(reach);
    assert!((tap / full - PUSH_TAP).abs() < 0.02, "{tap} {full}");
    assert!(tap < half && half < full && full == more);
}
#[test]
fn gust_gathers_before_it_bursts() {
    let mut s = yard(2.);
    run(&mut s, cast(Gust, 1), GUST_TICKS - 1);
    assert_eq!((count(&s, Wave(Gust)), left(&s, Gust)), (0, 100));
    run(&mut s, cast(Gust, 1), 1);
    assert_eq!((count(&s, Wave(Gust)), left(&s, Gust)), (1, 99));
}
#[test]
fn a_page_loses_one_use_per_cast_and_crumbles_after_the_last() {
    for (id, uses) in PAGES.into_iter().zip(numbers().pages) {
        let mut s = yard(9.);
        let page = index(id).unwrap();
        let spell = *SPELLS.iter().find(|s| s.page() == Some(page)).unwrap();
        gear(&mut s).book = vec![Page::new(id)];
        let mut said = vec![];
        for n in 1..=uses {
            run(&mut s, cast(spell, 1), 1);
            said.extend(run(&mut s, off(cast(spell, 1)), 60));
            let now = me(&s).gear.book.first().map_or(0, |p| p.uses);
            assert_eq!(now, uses - n, "{id}");
        }
        assert_eq!(said, [Event::Crumbled(page)]);
        assert!(me(&s).gear.book.is_empty());
        let why = Refusal::Page(spell);
        assert_eq!(run(&mut s, cast(spell, 1), 5), [Event::Refused(why)]);
        assert_eq!(left(&s, spell), 100 - u16::from(uses));
        // A page in the pack is not in the book.
        gear(&mut s).pack.push(thing(id));
        assert_eq!(me(&s).can_cast(spell, 1, numbers()), Err(why));
    }
}
#[test]
fn the_most_worn_page_goes_first_and_a_spell_needs_the_held_book() {
    let mut s = yard(9.);
    let mut worn = Page::new("X06");
    worn.uses = 2;
    gear(&mut s).book = vec![Page::new("X06"), worn, Page::new("X06")];
    run(&mut s, cast(Lance, 1), 1);
    run(&mut s, off(cast(Lance, 1)), 40);
    let uses: Vec<_> = me(&s).gear.book.iter().map(|p| p.uses).collect();
    assert_eq!(uses, [12, 1, 12]);
    pick(&mut s, Choice::Stow(OFF));
    assert_eq!(
        me(&s).can_cast(Lance, 1, numbers()),
        Err(Refusal::Page(Lance))
    );
    assert_eq!(me(&s).can_cast(Nova, 1, numbers()), Ok(()));
}
#[test]
fn books_hold_their_number_of_pages_and_the_travel_book_is_never_held() {
    for (id, limit) in BOOKS {
        let mut s = yard(9.);
        *gear(&mut s) = Gear::default();
        take(&mut s, thing(id));
        let held = id != "G04";
        assert_eq!(me(&s).gear.worn[OFF].is_some(), held, "{id}");
        let into = if held { Shelf::Held } else { Shelf::Packed(0) };
        for n in 0..=limit {
            let mut page = Page::new("X03");
            page.uses = 1 + (n % 6) as u8;
            let g = gear(&mut s);
            g.pack.push(Thing {
                uses: page.uses,
                ..thing("X03")
            });
            let place = g.pack.len() - 1;
            let said = pick(&mut s, Choice::Shelve { place, into });
            let full = [Event::Refused(Refusal::BookFull)];
            assert_eq!(said, if n < limit { &[][..] } else { &full }, "{id} {n}");
        }
        let g = &me(&s).gear;
        let pages = if held { &g.book } else { &g.pack[0].pages };
        assert_eq!(pages.len(), limit);
        assert!(
            pages
                .iter()
                .enumerate()
                .all(|(n, p)| p.uses == 1 + (n % 6) as u8)
        );
        if !held {
            pick(&mut s, Choice::Wear(0));
            assert!(me(&s).gear.worn[OFF].is_none());
        }
        pick(
            &mut s,
            Choice::Unshelve {
                from: into,
                page: 1,
            },
        );
        let g = &me(&s).gear;
        assert_eq!(g.pack.last().unwrap().uses, 2);
        let pages = if held { &g.book } else { &g.pack[0].pages };
        assert_eq!(pages.len(), limit - 1);
    }
}
#[test]
fn pages_and_runes_stay_inside_through_drop_take_and_pack() {
    let mut s = yard(9.);
    set(&mut s, Fire, 41);
    gear(&mut s).book[0].uses = 2;
    let pages = me(&s).gear.book.clone();
    let runes = me(&s).gear.runes();
    let grab = Pad {
        pickup: true,
        ..Default::default()
    };
    pick(&mut s, Choice::DropWorn(OFF));
    assert!(me(&s).gear.book.is_empty() && me(&s).gear.worn[OFF].is_none());
    run(&mut s, grab, 1);
    assert_eq!(me(&s).gear.book, pages);
    pick(&mut s, Choice::Stow(OFF));
    assert_eq!(me(&s).gear.pack[1].pages, pages);
    pick(&mut s, Choice::DropPack(1));
    run(&mut s, grab, 1);
    assert_eq!(me(&s).gear.book, pages);
    pick(&mut s, Choice::DropPack(0));
    assert_eq!(me(&s).gear.runes(), [0; 7]);
    run(&mut s, grab, 1);
    assert_eq!(me(&s).gear.runes(), runes);
    // Another book trades places, each with its own pages.
    let mut other = thing("G01");
    other.pages = vec![Page::new("X05")];
    take(&mut s, other);
    assert_eq!(me(&s).gear.book, [Page::new("X05")]);
    run(&mut s, grab, 1);
    assert_eq!(me(&s).gear.book, pages);
}
#[test]
fn a_page_from_the_ground_goes_into_the_held_book_first() {
    let mut s = yard(9.);
    gear(&mut s).book.truncate(5);
    take(&mut s, thing("X01"));
    assert_eq!((me(&s).gear.book.len(), me(&s).gear.pack.len()), (6, 1));
    take(&mut s, thing("X01"));
    assert_eq!((me(&s).gear.book.len(), me(&s).gear.pack.len()), (6, 2));
}
#[test]
fn runes_share_the_bag_or_take_one_place_per_kind() {
    let mut s = yard(9.);
    let pile = |id| Thing {
        count: RUNE_PILE,
        ..thing(id)
    };
    take(&mut s, pile("R06"));
    assert_eq!((left(&s, Chain), me(&s).gear.pack.len()), (125, 1));
    pick(&mut s, Choice::DropRunes(2));
    assert_eq!(left(&s, Chain), 100);
    gear(&mut s).pack.clear();
    for id in ["R01", "R02", "R01"] {
        take(&mut s, pile(id));
    }
    assert_eq!(me(&s).gear.pack.len(), 2);
    assert_eq!((left(&s, Beam), left(&s, Fire)), (50, 25));
    run(&mut s, cast(Nova, 3), 10);
    assert_eq!(left(&s, Beam), 43);
    take(&mut s, thing(RUNE_BAG));
    assert_eq!(me(&s).gear.pack.len(), 1);
    assert_eq!((left(&s, Beam), left(&s, Fire)), (43, 25));
}
#[test]
fn a_full_pack_refuses_and_leaves_the_item_where_it_is() {
    let mut s = yard(9.);
    gear(&mut s).pack.truncate(1);
    while me(&s).gear.pack.len() < PACK_SLOTS - 1 {
        gear(&mut s).pack.push(thing("U05"));
    }
    assert!(take(&mut s, thing("T01")).is_empty());
    let refused = [Event::Refused(Refusal::PackFull)];
    assert_eq!(take(&mut s, thing("W01")), refused);
    assert_eq!(me(&s).gear.pack.len(), PACK_SLOTS);
    assert_eq!(s.snapshot().play.as_ref().unwrap().items.len(), 1);
    assert_eq!(pick(&mut s, Choice::Stow(OFF)), refused);
    s.stage().1.items.clear();
    // Stacks still grow, and what is worn needs no place.
    assert!(take(&mut s, thing("T01")).is_empty());
    assert_eq!(me(&s).gear.count(index("T01").unwrap()), 2);
    assert!(take(&mut s, thing("A03")).is_empty());
    assert!(me(&s).gear.worn[MAIN].is_some());
}
#[test]
fn logs_and_stones_go_into_the_pack_one_per_place_and_fall_again() {
    for (target, tool, axe, id) in [(6, Axe, "I01", "U05"), (7, Action::Pick, "I02", "U06")] {
        let mut s = fixed::grounds(35);
        s.stage().1.items.clear();
        s.equip(0, axe);
        let aim = s.snapshot().actors[target].at;
        let work = Pad {
            aim,
            ground: aim,
            movement: aim.normalize(),
            action: Some(tool),
            ..Default::default()
        };
        run(&mut s, work, 330);
        assert_eq!(hp(&s, target), 0., "{id}");
        run(&mut s, Pad::default(), 200);
        let item = index(id).unwrap();
        let find = |s: &Server, at| s.snapshot().play.as_ref().unwrap().within_reach(at);
        // What a tool brings down does not lie about.
        assert_eq!(s.snapshot().play.as_ref().unwrap().chunks().count(), 0);
        let pack = &mut gear(&mut s).pack;
        assert_eq!(pack.len(), 5);
        // A piece of a boulder can hold ore.
        pack[1..].iter_mut().for_each(|t| t.item = item);
        assert!(pack[1..].iter().all(|t| t.count == 1));
        s.stage().0[0].at = Vec2::ZERO;
        pick(&mut s, Choice::DropPack(1));
        run(&mut s, Pad::default(), 60);
        // Not a catalog item on the ground, but the same log or stone as before.
        assert!(s.snapshot().play.as_ref().unwrap().items.is_empty());
        assert!(find(&s, Vec2::ZERO).is_some());
        assert_eq!(me(&s).gear.pack.len(), 4);
        let grab = Pad {
            pickup: true,
            ..Default::default()
        };
        run(&mut s, grab, 1);
        assert_eq!(me(&s).gear.pack.len(), 5);
        assert_eq!(s.snapshot().play.as_ref().unwrap().chunks().count(), 0);
    }
}
#[test]
fn rocks_and_trees_take_their_time_and_fire_never_wears_stone() {
    // Seconds of beam at level 1, for a tree and a rock.
    for (id, low, high) in [(6, 3.8, 4.4), (7, 7.8, 8.6)] {
        let mut s = fixed::sandbox(35);
        let aim = s.snapshot().actors[id].at;
        let pad = Pad {
            aim,
            ground: aim,
            action: Some(Cast(Beam)),
            ..Default::default()
        };
        let mut t = 0;
        while hp(&s, id) > 0. {
            run(&mut s, pad, 1);
            t += 1;
        }
        let seconds = t as f32 / 60.;
        assert!((low..high).contains(&seconds), "{id}: {seconds}");
    }
    // A first Nova counts as one and a half orbs. Another after 71 ticks has 71 of
    // the 180 back that a full one needs.
    for (id, orbs, novas) in [(6, 4, 6), (7, 8, 12)] {
        for (spell, casts) in [(Orb, orbs), (Nova, novas)] {
            let mut s = fixed::sandbox(35);
            let aim = s.snapshot().actors[id].at;
            s.stage().0[0].at = aim * 0.5;
            let pad = Pad {
                aim,
                ground: aim,
                action: Some(Cast(spell)),
                ..Default::default()
            };
            for n in 0..casts {
                assert!(hp(&s, id) > 0., "{spell:?} {n}");
                run(&mut s, pad, 1);
                run(&mut s, off(pad), 70);
            }
            assert_eq!(hp(&s, id), 0., "{spell:?}");
        }
    }
    for spell in [Fire, Spark, Inferno] {
        let mut s = fixed::sandbox(35);
        let aim = s.snapshot().actors[7].at;
        for _ in 0..12 {
            let pad = Pad {
                aim,
                ground: aim,
                power: 3,
                action: Some(Cast(spell)),
                ..Default::default()
            };
            run(&mut s, pad, 84);
            assert!(s.snapshot().actors[7].heat > 0. || spell == Inferno);
            run(&mut s, off(pad), 20);
        }
        assert_eq!(hp(&s, 7), 100., "{spell:?}");
    }
}
#[test]
fn a_burning_tree_falls_after_about_twelve_seconds() {
    let mut s = fixed::sandbox(35);
    let aim = s.snapshot().actors[6].at;
    let pad = Pad {
        aim,
        ground: aim,
        action: Some(Cast(Fire)),
        ..Default::default()
    };
    run(&mut s, pad, 90);
    let mut t = 90;
    while hp(&s, 6) > 0. {
        run(&mut s, off(pad), 1);
        t += 1;
        assert!(t < 1000);
    }
    let seconds = t as f32 / 60.;
    assert!((11.0..14.).contains(&seconds), "{seconds}");
}
#[test]
fn rolling_and_sprinting_cost_stamina_that_comes_back() {
    let mut s = yard(9.);
    let roll = Pad {
        roll: true,
        ..Default::default()
    };
    for n in 1..=3 {
        run(&mut s, roll, 1);
        assert_eq!(me(&s).stamina, STAMINA - 30. * n as f32);
        s.stage().1.fighters[0].winded = 9.;
        run(&mut s, Pad::default(), ROLL_GAP);
    }
    let tired = [Event::Refused(Refusal::Tired)];
    assert_eq!(run(&mut s, roll, 1), tired);
    assert_eq!((me(&s).stamina, me(&s).roll), (10., 0));
    s.stage().1.fighters[0].winded = WIND_DELAY;
    run(&mut s, Pad::default(), 41);
    assert_eq!(me(&s).stamina, 10.);
    run(&mut s, Pad::default(), 60);
    assert!((me(&s).stamina - 32.).abs() < 0.8, "{}", me(&s).stamina);

    let mut s = yard(9.);
    let sprint = Pad {
        sprint: true,
        movement: Vec2::Y,
        ..Default::default()
    };
    run(&mut s, sprint, 60);
    assert!((me(&s).stamina - 88.).abs() < 0.1);
    // Shift alone costs nothing.
    let still = Pad {
        movement: Vec2::ZERO,
        ..sprint
    };
    run(&mut s, still, 120);
    assert_eq!(me(&s).stamina, STAMINA);
    s.stage().1.fighters[0].stamina = 1.;
    s.stage().0[0].at = Vec2::ZERO;
    run(&mut s, sprint, 9);
    assert!(me(&s).tired && me(&s).stamina == 0.);
    run(&mut s, sprint, 40);
    assert!(s.snapshot().actors[0].speed < 1.1);
    run(&mut s, sprint, 90);
    // The points are back, but the key has to come up first.
    assert!(!me(&s).tired && s.snapshot().actors[0].speed < 1.1);
    run(&mut s, Pad::default(), 1);
    run(&mut s, sprint, 12);
    assert!(s.snapshot().actors[0].speed > 1.3);
    assert!(s.stage().1.fighters[0].exert(DASH_COST, numbers()));
}
#[test]
fn stamina_potions_fill_it_and_double_the_return() {
    let gained = |id: &str| {
        let mut s = yard(9.);
        gear(&mut s).equip(index(id).unwrap());
        s.stage().1.fighters[0].stamina = 5.;
        let sip = Pad {
            quaff: true,
            ..Default::default()
        };
        run(&mut s, sip, 1);
        let full = me(&s).stamina;
        s.stage().1.fighters[0].stamina = 0.;
        run(&mut s, Pad::default(), 60);
        (full, me(&s).stamina)
    };
    let (full, quick) = gained("T02");
    assert_eq!(full, STAMINA);
    assert!((quick - 2. * STAMINA_RETURN).abs() < 1., "{quick}");
}
#[test]
fn endurance_potions_halve_what_moving_takes() {
    let sprint = Pad {
        sprint: true,
        movement: Vec2::Y,
        ..Default::default()
    };
    let roll = Pad {
        roll: true,
        ..Default::default()
    };
    let sipped = || {
        let mut s = yard(9.);
        gear(&mut s).equip(index("T03").unwrap());
        s.stage().1.fighters[0].stamina = 60.;
        let sip = Pad {
            quaff: true,
            ..Default::default()
        };
        run(&mut s, sip, 1);
        // It fills nothing, and what comes back comes as fast as ever.
        assert!((me(&s).stamina - 60.).abs() < 1., "{}", me(&s).stamina);
        assert_eq!((me(&s).endurance, me(&s).haste), (180 * 60, 0));
        s.stage().1.fighters[0].stamina = STAMINA;
        s
    };
    let lasts = |mut s: Server| {
        let mut ticks = 0;
        while !me(&s).tired {
            s.stage().0[0].at = Vec2::ZERO;
            run(&mut s, sprint, 1);
            ticks += 1;
            assert!(ticks < 2000);
        }
        ticks as f32 / 60.
    };
    let (plain, long) = (lasts(yard(9.)), lasts(sipped()));
    assert!((long / plain - 2.).abs() < 0.01, "{plain} s and {long} s");

    let mut s = sipped();
    run(&mut s, roll, 1);
    assert_eq!(me(&s).stamina, STAMINA - 15.);
    let f = &mut s.stage().1.fighters[0];
    f.stamina = DASH_COST / 2.;
    assert!(f.exert(DASH_COST, numbers()) && f.stamina == 0.);
    // The last tick of it, then all is as before.
    (f.stamina, f.endurance, f.winded) = (STAMINA, 1, 9.);
    run(&mut s, Pad::default(), ROLL_GAP);
    run(&mut s, roll, 1);
    assert_eq!(me(&s).stamina, STAMINA - 30.);
}
#[test]
fn guards_break_stagger_and_need_a_second_wind() {
    for magic in [true, false] {
        let mut s = yard(1.4);
        let action = if magic {
            Cast(Shield)
        } else {
            s.equip(0, "H05");
            Block
        };
        s.equip(1, "A05");
        let guard = at(action, 1);
        let swing = Pad {
            aim: Vec2::ZERO,
            ..at(Sword, 1)
        };
        let mut said = vec![];
        let mut ticks = 0;
        while said.is_empty() {
            s.play_step([guard, swing]);
            said.extend(me(&s).events.iter().copied());
            ticks += 1;
            assert!(ticks < 300);
        }
        // 24 * 1.6 each: the third blow breaks it. Nothing came through.
        assert_eq!(said, [Event::GuardBroke]);
        assert_eq!(hp(&s, 0), 100.);
        assert!(me(&s).broken && me(&s).stamina == 0. && me(&s).stagger == STAGGER_TICKS);
        run(&mut s, guard, 3);
        assert_eq!(count(&s, Ward(Shield)), 0);
        assert!(!me(&s).blocking());
        run(&mut s, Pad::default(), 40);
        let why = [Event::Refused(Refusal::Guard)];
        assert_eq!(run(&mut s, guard, 5), why);
        assert_eq!(me(&s).can_cast(Shield, 1, numbers()), Err(Refusal::Guard));
        run(&mut s, Pad::default(), 90);
        assert!(run(&mut s, guard, 5).is_empty());
        assert!(if magic {
            count(&s, Ward(Shield)) == 1
        } else {
            me(&s).blocking()
        });
    }
}
#[test]
fn a_blink_ring_rests_five_seconds() {
    let mut s = yard(9.);
    s.equip(0, "P08");
    let mut blinks = vec![];
    for t in 0..700 {
        let to = s.snapshot().actors[0].at + if t % 2 == 0 { Vec2::Y } else { -Vec2::Y };
        let pad = Pad {
            ring: Some(0),
            ground: to,
            aim: to,
            ..Default::default()
        };
        let from = s.snapshot().actors[0].at;
        run(&mut s, pad, 1);
        if s.snapshot().actors[0].at.distance(from) > 0.5 {
            blinks.push(t);
            assert_eq!(me(&s).ring_cooldown(0), Some((BLINK_TICKS, BLINK_TICKS)));
            assert_eq!(me(&s).ring_cooldown(1), None);
        }
    }
    assert_eq!(blinks, [0, 300, 600]);
}
#[test]
fn an_element_cast_on_yourself_dries_warms_or_heals() {
    let own = |element, power| Pad {
        own: Some(element),
        power,
        ..Default::default()
    };
    for power in 1..=3 {
        let cost = rune_cost(power);
        for element in [1, 5] {
            let mut s = yard(9.);
            s.stage().1.fighters[0].wet = 4.;
            s.stage().0[0].chill = 3.;
            assert!(run(&mut s, own(element, power), 1).is_empty());
            assert_eq!(me(&s).wet, 0.);
            assert_eq!(s.snapshot().actors[0].chill == 0., element == 1);
            assert_eq!(me(&s).gear.runes()[element], 100 - cost);
        }
        let mut s = yard(9.);
        s.stage().0[0].hp = 20.;
        run(&mut s, own(4, power), 1);
        assert_eq!(hp(&s, 0), 20. + SELF_HEAL[usize::from(power) - 1]);
        assert_eq!(me(&s).gear.runes()[4], 100 - cost);
    }
    // Fire frees from ice, wind does not.
    let mut s = yard(9.);
    s.stage().1.fighters[0].frozen = 1.;
    run(&mut s, own(5, 1), 1);
    assert!(me(&s).frozen > 0.);
    run(&mut s, own(1, 1), 1);
    assert_eq!(me(&s).frozen, 0.);
    for (element, why) in [
        (0, Refusal::SelfCast(0)),
        (2, Refusal::SelfCast(2)),
        (3, Refusal::SelfCast(3)),
        (6, Refusal::SelfCast(6)),
        (4, Refusal::Needless(4)),
        (5, Refusal::Needless(5)),
    ] {
        let mut s = yard(9.);
        assert_eq!(run(&mut s, own(element, 1), 1), [Event::Refused(why)]);
        assert_eq!(me(&s).gear.runes(), [100; 7]);
    }
    let mut s = yard(9.);
    s.stage().0[0].hp = 20.;
    set(&mut s, Link, 2);
    let why = [Event::Refused(Refusal::Runes(4))];
    assert_eq!(run(&mut s, own(4, 2), 1), why);
    assert_eq!((hp(&s, 0), left(&s, Link)), (20., 2));
}
#[test]
fn a_lance_slows_for_four_seconds() {
    let mut s = yard(4.);
    run(&mut s, cast(Lance, 1), 1);
    let mut slow = 0;
    for _ in 0..400 {
        run(&mut s, off(cast(Lance, 1)), 1);
        slow += u32::from(s.snapshot().actors[1].chill > 0.);
    }
    assert!((238..=242).contains(&slow), "{slow}");
}
#[test]
fn others_never_run_out() {
    let mut s = yard(4.);
    let beam = Pad {
        aim: vec2(0., -9.),
        ..cast(Beam, 3)
    };
    for _ in 0..1500 {
        s.play_step([Pad::default(), beam]);
    }
    let fx = &s.snapshot().effects;
    assert!(fx.iter().any(|e| e.owner == 1 && e.kind == Ray(Beam)));
}
#[test]
fn the_training_grounds_start_with_runes_and_a_filled_herbal() {
    let s = fixed::grounds(35);
    assert_eq!(me(&s).gear.runes(), [START_RUNES; 7]);
    assert_eq!((me(&s).gear.pack.len(), me(&s).stamina), (1, STAMINA));
    let items = &s.snapshot().play.as_ref().unwrap().items;
    let of = |id| items.iter().find(|l| l.item == index(id).unwrap()).unwrap();
    let book = of("G02");
    let pages: Vec<_> = book
        .pages
        .iter()
        .map(|p| ITEMS[usize::from(p.item)].id)
        .collect();
    assert_eq!(pages, ["X01", "X02", "X04", "X06"]);
    assert!(book.at.length() < 2.5);
    assert!(RUNES.iter().all(|id| of(id).count == RUNE_PILE));
    assert!(
        PAGES
            .iter()
            .zip(numbers().pages)
            .all(|(id, uses)| of(id).uses == uses)
    );
}
#[test]
fn the_same_inputs_give_the_same_state() {
    let play = || {
        let mut s = fixed::grounds(35);
        let mut seen = vec![];
        for t in 0..1800_u32 {
            let i = (t / 45) as usize;
            let foe = s.snapshot().actors[1].at;
            let pad = Pad {
                aim: foe,
                ground: foe,
                movement: Vec2::from_angle(t as f32 * 0.05),
                sprint: i % 3 == 0,
                roll: t % 211 == 0,
                pickup: t % 97 == 0,
                own: (t % 301 == 0).then_some(i % 7),
                pick: (t % 173 == 0).then_some(Choice::DropRunes(i % 7)),
                power: 1 + (i % 3) as u8,
                action: (t % 45 < 40).then_some(Cast(SPELLS[i % 21])),
                ..Default::default()
            };
            let mut other = Pad {
                aim: s.snapshot().actors[0].at,
                ..pad
            };
            other.action = Some(Cast(SPELLS[(i + 8) % 21]));
            s.play_step([pad, other]);
            if t % 60 == 0 {
                seen.push(format!("{:?}", s.snapshot()));
            }
        }
        seen
    };
    assert!(play() == play());
}
#[test]
fn a_page_moves_from_book_to_book_with_a_full_pack() {
    let mut s = yard(9.);
    s.equip(0, "G02");
    let g = gear(&mut s);
    g.book = vec![Page::new("X01"), Page::new("X02")];
    g.pack.push(thing("G04"));
    let travel = g.pack.len() - 1;
    g.pack.resize(PACK_SLOTS, thing("U05"));
    let (from, into) = (Shelf::Held, Shelf::Packed(travel));
    let rebind = |from, page, into| Choice::Rebind { from, page, into };
    let books = |s: &Server| {
        let g = &me(s).gear;
        assert_eq!(g.pack.len(), PACK_SLOTS);
        (g.book.clone(), g.pack[travel].pages.clone())
    };
    assert_eq!(pick(&mut s, rebind(from, 0, into)), []);
    let moved = (vec![Page::new("X02")], vec![Page::new("X01")]);
    assert_eq!(books(&s), moved);
    // Nothing there, the same book, or no book: nothing moves.
    pick(&mut s, rebind(from, 7, into));
    pick(&mut s, rebind(into, 0, into));
    pick(&mut s, rebind(from, 0, Shelf::Packed(travel + 1)));
    assert_eq!(books(&s), moved);
    gear(&mut s).book = vec![Page::new("X03"); 6];
    let before = books(&s);
    let full = [Event::Refused(Refusal::BookFull)];
    assert_eq!(pick(&mut s, rebind(into, 0, from)), full);
    assert_eq!(books(&s), before);
}

/// Whatever stops a stream, its matter flies on as a tail that thins out and costs nothing.
/// Streams cost no stamina: an exhausted caster keeps one up.
#[test]
fn every_end_of_a_stream_leaves_a_free_tail() {
    let cases = [
        "let go",
        "runes",
        "roll",
        "dash",
        "blink",
        "knockdown",
        "guard",
        "frozen",
        "stamina",
    ];
    for spell in [Beam, Fire, Ice] {
        for why in cases {
            // Fire counts as a tail while it burns somebody.
            let mut s = yard(if spell == Fire { 5. } else { -9. });
            s.stage().0[1].hp = 100.;
            s.equip(0, "P08");
            let stun = |s: &mut Server| {
                // What a breaking guard does to its owner.
                s.cancel_hand(0);
                let f = &mut s.stage().1.fighters[0];
                (f.broken, f.stagger, f.stamina) = (true, STAGGER_TICKS, 0.);
            };
            if why == "runes" {
                set(&mut s, spell, rune_cost(2));
            }
            let hold = cast(spell, 2);
            run(&mut s, hold, 55);
            let mut next = hold;
            match why {
                "let go" => next = off(hold),
                "roll" => next.roll = true,
                "dash" => (next.sprint, next.movement) = (true, Vec2::Y),
                "blink" => {
                    next.ring = Some(0);
                    next.ground = s.snapshot().actors[0].at + Vec2::Y * 3.;
                }
                "knockdown" => s.shove(0, glam::Vec3::X * 300.),
                "guard" => stun(&mut s),
                "frozen" => s.stage().1.fighters[0].frozen = 1.,
                "stamina" => s.stage().1.fighters[0].stamina = 0.,
                _ => {}
            }
            let matter = |s: &Server, kind| -> f32 {
                let fx = s.snapshot().effects.iter();
                fx.filter(|e| e.kind == kind && e.owner == 0)
                    .map(|e| e.a.distance(e.b))
                    .sum()
            };
            let mut full = matter(&s, Ray(spell));
            let mut ended = None;
            let mut lengths = vec![];
            for t in 0..90 {
                run(&mut s, if ended.is_some() { off(hold) } else { next }, 1);
                (next.roll, next.ring, next.sprint) = (false, None, false);
                if ended.is_none() {
                    if count(&s, Ray(spell)) == 0 {
                        ended = Some((t, left(&s, spell)));
                    } else {
                        full = matter(&s, Ray(spell));
                    }
                }
                if ended.is_some() {
                    lengths.push(matter(&s, Tail(spell)));
                }
            }
            println!("{spell:?} {why}: ended {ended:?}, {full:.1} m, then {lengths:.1?}");
            if why == "stamina" {
                assert_eq!(ended, None);
                continue;
            }
            let (_, runes) = ended.unwrap_or_else(|| panic!("{spell:?} {why} goes on"));
            assert_eq!(left(&s, spell), runes, "{spell:?} {why}");
            let flying = lengths.iter().filter(|l| **l > 0.).count();
            assert!(flying >= 6, "{spell:?} {why}: {flying} ticks");
            assert_eq!(lengths.last(), Some(&0.));
            if spell != Fire {
                // Nothing is switched off: nearly all of it is still there a tick later.
                let cut = ["guard", "frozen"].contains(&why);
                assert!(cut || lengths[0] > 0.8 * full, "{spell:?} {why}");
            }
        }
    }
}
#[test]
fn a_staff_worn_from_a_full_pack_loses_neither_hand_item() {
    let mut s = yard(9.);
    s.equip(0, "A01");
    s.equip(0, "H01");
    gear(&mut s).pack.push(thing("E01"));
    while me(&s).gear.pack.len() < PACK_SLOTS {
        gear(&mut s).pack.push(thing("U05"));
    }
    pick(&mut s, Choice::Wear(1));
    let g = &me(&s).gear;
    assert!(g.two_handed() && g.pack.len() == PACK_SLOTS);
    let lies = &s.snapshot().play.as_ref().unwrap().items;
    let found: Vec<_> = (g.pack.iter().chain(lies.iter().map(|l| &l.thing)))
        .map(|t| t.info().id)
        .filter(|id| ["A01", "H01"].contains(id))
        .collect();
    assert_eq!((found, lies.len()), (vec!["A01", "H01"], 1));
}

#[test]
fn a_strike_leaves_the_hands_empty_for_a_while() {
    numbers();
    let slow = include_str!("data/balance.txt")
        .replace("to the next cast   | 0.28", "to the next cast   | 0.8");
    let slow = Numbers::from(Balance::read(&slow).unwrap());
    assert_eq!(slow.holding.strike, 48);
    for then in [Cast(Strike), Cast(Spark), Cast(Shield), Sword] {
        let mut s = yard(6.);
        s.rebalance(slow.clone());
        gear(&mut s).equip(index("A03").unwrap());
        gear(&mut s).equip(index("G02").unwrap());
        gear(&mut s).book = vec![Page::new("X02")];
        s.stage().0[1].hp = 10_000.;
        let mut began = vec![];
        for t in 0..90 {
            // Pressed again and again, as a Strike goes off once for each press.
            let what = if began.is_empty() { Cast(Strike) } else { then };
            let pad = at(what, 1);
            let pad = if then == Cast(Strike) && t % 2 == 1 {
                off(pad)
            } else {
                pad
            };
            s.play_step([pad, Pad::default()]);
            if me(&s).gesture.age == 1 {
                began.push((t, me(&s).gesture.action));
            }
        }
        assert_eq!(began[1].1, Some(then), "{began:?}");
        let pause = began[1].0 - began[0].0;
        assert!((48..=50).contains(&pause), "{then:?} {began:?}");
    }
}
