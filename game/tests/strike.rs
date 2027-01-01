//! A Strike marks its place at the press and falls there a moment later, whoever stands in it then.
mod fixed;
use bellward_effects::sim::{Action::*, Kind::*, Spell::*, items::*, *};
use glam::{Vec2, vec2};

/// Ticks from the press to the hit.
const WARNING: u32 = 24;

/// The caster at the origin, number 1 at `at`, everybody else far off.
fn yard(at: Vec2) -> Server {
    let mut s = fixed::grounds(35);
    let (actors, play) = s.stage();
    for (i, a) in actors.iter_mut().enumerate().skip(2) {
        a.at = vec2(-20., 20.) - vec2(0., i as f32 * 0.6);
    }
    actors[0].at = Vec2::ZERO;
    actors[1].at = at;
    play.fighters[1].gear = Gear::default();
    play.items.clear();
    let gear = &mut play.fighters[0].gear;
    gear.equip(index("G02").unwrap());
    gear.book = vec![Page::new("X02")];
    s
}
fn aim(at: Vec2, power: u8) -> Pad {
    Pad {
        aim: at,
        ground: at,
        action: Some(Cast(Strike)),
        power,
        ..Default::default()
    }
}
fn look(at: Vec2) -> Pad {
    Pad {
        aim: at,
        ground: at,
        ..Default::default()
    }
}
fn hand(s: &Server) -> &Hand {
    &s.snapshot().play.as_ref().unwrap().fighters[0].gesture
}
fn bolt(s: &Server) -> Option<Effect> {
    let fx = &s.snapshot().effects;
    fx.iter().copied().find(|e| e.kind == Hit(Strike))
}
fn runes(s: &Server) -> u16 {
    s.snapshot().play.as_ref().unwrap().fighters[0].gear.runes()[Strike.element()]
}
/// Ticks until the bolt falls after one tap, and where.
fn tap(s: &mut Server, at: Vec2, power: u8, after: Pad) -> Option<(u32, Vec2)> {
    s.play_step([aim(at, power), Pad::default()]);
    for t in 1..90 {
        if let Some(v) = bolt(s) {
            return Some((t - 1, v.a));
        }
        s.play_step([after, Pad::default()]);
    }
    None
}

#[test]
fn a_tap_falls_after_the_warning_at_every_power() {
    for power in 1..=3 {
        let at = vec2(5., 0.);
        let mut s = yard(at);
        let hp = s.snapshot().actors[1].hp;
        let (t, place) = tap(&mut s, at, power, look(at)).unwrap();
        println!("power {power}: {t} ticks");
        assert!(t.abs_diff(WARNING) <= 1, "{t}");
        assert!(place.distance(at) < 0.01);
        assert!(s.snapshot().actors[1].hp < hp);
    }
}
#[test]
fn the_mark_follows_neither_cursor_nor_caster_and_shows_from_the_press() {
    let at = vec2(5., 0.);
    let mut s = yard(vec2(0., 6.));
    s.play_step([aim(at, 1), Pad::default()]);
    let mut last = 0.;
    let mut shown = 0;
    while bolt(&s).is_none() {
        let (place, _, share) = hand(&s).warns().expect("no mark");
        assert!(place.distance(at) < 0.01 && share >= last);
        (last, shown) = (share, shown + 1);
        let away = Pad {
            movement: -Vec2::X,
            ..look(vec2(0., 6.))
        };
        s.play_step([away, Pad::default()]);
        assert!(shown < 60);
    }
    assert!(shown >= WARNING - 1 && last > 0.9);
    assert!(s.snapshot().actors[0].at.x < -0.3);
    assert!(bolt(&s).unwrap().a.distance(at) < 0.01);
    assert!(hand(&s).warns().is_none());
}
#[test]
fn a_place_too_far_off_is_drawn_in_at_the_press() {
    let mut s = yard(vec2(0., 6.));
    s.play_step([aim(vec2(0., -30.), 1), Pad::default()]);
    let (place, ..) = hand(&s).warns().unwrap();
    assert!(place.length() < 10.01);
}
#[test]
fn what_stops_the_caster_puts_the_mark_out_and_costs_nothing() {
    for case in 0..3 {
        let at = vec2(5., 0.);
        let mut s = yard(at);
        let (hp, had) = (s.snapshot().actors[1].hp, runes(&s));
        s.play_step([aim(at, 1), Pad::default()]);
        for _ in 0..8 {
            s.play_step([look(at), Pad::default()]);
        }
        assert!(hand(&s).warns().is_some());
        let mut pad = look(at);
        match case {
            0 => s.stage().0[0].hp = 0.,
            1 => s.stage().1.fighters[0].stagger = 30,
            _ => (pad.roll, pad.movement) = (true, Vec2::Y),
        }
        s.play_step([pad, Pad::default()]);
        s.play_step([look(at), Pad::default()]);
        assert!(hand(&s).warns().is_none(), "case {case}");
        for _ in 0..60 {
            s.play_step([look(at), Pad::default()]);
            assert!(bolt(&s).is_none(), "case {case}");
        }
        assert_eq!(s.snapshot().actors[1].hp, hp);
        assert_eq!(runes(&s), had);
    }
}
#[test]
fn the_hands_stay_bound_until_the_bolt_falls() {
    let at = vec2(5., 0.);
    let mut s = yard(vec2(0., 6.));
    s.play_step([aim(at, 1), Pad::default()]);
    let other = Pad {
        action: Some(Cast(Beam)),
        ..look(at)
    };
    while bolt(&s).is_none() {
        assert_eq!(hand(&s).action, Some(Cast(Strike)));
        s.play_step([other, Pad::default()]);
    }
}

/// How somebody in the mark behaves. All but the first already move across the caster's view.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Stands,
    Walks,
    Sprints,
    /// Stands and rolls so many ticks after the press.
    Rolls(u32),
    /// Stands and sprints off so many ticks after the press.
    Leaves(u32),
}
/// Whether the bolt hits, and how far from its middle they were.
fn trial(way: Way, power: u8, ahead: bool) -> (bool, f32) {
    let mut s = yard(vec2(5., -4.));
    let moves = |since: Option<u32>| {
        let go = match way {
            Way::Stands => false,
            Way::Walks | Way::Sprints => true,
            Way::Rolls(on) | Way::Leaves(on) => since.is_some_and(|t| t >= on),
        };
        Pad {
            movement: if go { Vec2::Y } else { Vec2::ZERO },
            sprint: go && matches!(way, Way::Sprints | Way::Leaves(_)),
            roll: matches!(way, Way::Rolls(on) if since == Some(on)),
            ..look(Vec2::ZERO)
        }
    };
    s.stage().0[1].hp = 10_000.;
    let mut seen = [Vec2::ZERO; 2];
    for _ in 0..40 {
        s.play_step([look(vec2(5., 0.)), moves(None)]);
        seen = [seen[1], s.snapshot().actors[1].at];
    }
    let lead = if ahead { WARNING as f32 } else { 0. };
    let at = seen[1] + (seen[1] - seen[0]) * lead;
    let hp = s.snapshot().actors[1].hp;
    for t in 0..60 {
        let pad = if t == 0 { aim(at, power) } else { look(at) };
        s.play_step([pad, moves(Some(t))]);
        if let Some(v) = bolt(&s) {
            let foe = s.snapshot().actors[1];
            return (foe.hp < hp, foe.at.distance(v.a));
        }
    }
    panic!("no bolt");
}
#[test]
fn who_leaves_the_mark_in_time_gets_away() {
    use Way::*;
    println!("| who | aim | power 1 | power 2 | power 3 |");
    for way in [Stands, Walks, Sprints] {
        for ahead in [false, true] {
            let r = [1, 2, 3].map(|p| trial(way, p, ahead));
            let [a, b, c] =
                r.map(|(hit, d)| format!("{} {d:.2} m", if hit { "hit" } else { "out" }));
            println!(
                "| {way:?} | {} | {a} | {b} | {c} |",
                if ahead { "ahead" } else { "place" }
            );
        }
    }
    for on in [0, 3, 6, 9, 12, 15, 18, 21] {
        for way in [Rolls(on), Leaves(on)] {
            let r = [1, 2, 3].map(|p| trial(way, p, false));
            let [a, b, c] =
                r.map(|(hit, d)| format!("{} {d:.2} m", if hit { "hit" } else { "out" }));
            println!("| {way:?} | {a} | {b} | {c} |");
        }
    }
    for power in 1..=3 {
        assert!(trial(Stands, power, false).0);
        assert!(trial(Walks, power, true).0);
        assert!(trial(Sprints, power, true).0);
    }
    assert!(!trial(Sprints, 1, false).0);
    for on in [0, 6, 12, 18] {
        assert!(!trial(Rolls(on), 1, false).0, "roll after {on}");
    }
}
