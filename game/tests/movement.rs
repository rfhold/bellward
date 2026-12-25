//! How the character answers the movement keys: pace, turns, rolls, dashes and what is pressed early.
mod fixed;
use bellward_effects::sim::{Action::*, Spell::*, rules::*, *};
use fixed::{DASH_COST, ROLL_COST, STAMINA};
use glam::{Vec2, vec2};

const WALK: f32 = 4.3;
const SPRINT: f32 = 7.15;

struct Run {
    s: Server,
    pad: Pad,
}
impl Run {
    fn new() -> Self {
        let mut s = fixed::grounds(35);
        let actors = s.stage().0;
        actors.truncate(8);
        for (i, a) in actors.iter_mut().enumerate() {
            a.at = vec2(-18., i as f32 * 2. - 14.);
        }
        actors[0].at = vec2(-2., 14.);
        Self {
            s,
            pad: Pad::default(),
        }
    }
    fn me(&self) -> (Actor, &Fighter) {
        let s = self.s.snapshot();
        (s.actors[0], &s.play.as_ref().unwrap().fighters[0])
    }
    /// One tick. Gives the way made, as a velocity.
    fn tick(&mut self) -> Vec2 {
        let at = self.me().0.at;
        self.pad.aim = at + vec2(4., 1.);
        self.pad.ground = self.pad.aim;
        let away = Pad {
            aim: vec2(-30., 0.),
            ..Pad::default()
        };
        self.s.play_step([self.pad, away]);
        self.pad.roll = false;
        (self.me().0.at - at) / DT
    }
    fn go(&mut self, movement: Vec2, sprint: bool, ticks: usize) -> Vec<Vec2> {
        (self.pad.movement, self.pad.sprint) = (movement, sprint);
        (0..ticks).map(|_| self.tick()).collect()
    }
    fn roll(&mut self, movement: Vec2, sprint: bool, ticks: usize) -> Vec<Vec2> {
        self.pad.roll = true;
        self.go(movement, sprint, ticks)
    }
}
fn ticks_until(v: &[Vec2], done: impl Fn(Vec2) -> bool) -> usize {
    v.iter().position(|&v| done(v)).unwrap() + 1
}

#[test]
fn starting_stopping_and_turning_are_quick() {
    let mut r = Run::new();
    let start = r.go(Vec2::X, false, 20);
    assert!(ticks_until(&start, |v| v.x > WALK - 0.02) <= 6);
    let back = r.go(Vec2::NEG_X, false, 20);
    assert!(ticks_until(&back, |v| v.x < 0.02 - WALK) <= 9);
    // A turn to the side leaves nothing of the old way and never comes near a standstill.
    let side = r.go(Vec2::Y, false, 20);
    assert!(ticks_until(&side, |v| v.x.abs() < 0.02) <= 4);
    assert!(side.iter().all(|v| v.length() > 0.65 * WALK), "{side:?}");
    let stop = r.go(Vec2::ZERO, false, 20);
    assert!(ticks_until(&stop, |v| v.length() < 0.02) <= 5);
    r.go(Vec2::X, true, 20);
    let stop = r.go(Vec2::ZERO, false, 20);
    assert!(ticks_until(&stop, |v| v.length() < 0.02) <= 8);
}

#[test]
fn a_roll_joins_the_pace_before_it_to_the_pace_after_it() {
    for (sprint, pace) in [(false, WALK), (true, SPRINT)] {
        let mut r = Run::new();
        r.go(Vec2::X, sprint, 25);
        let v = r.roll(Vec2::X, sprint, 40);
        assert!(r.me().1.roll == 0);
        let speed: Vec<_> = v.iter().map(|v| v.length()).collect();
        assert!(speed.iter().all(|v| *v > pace - 0.02), "{speed:?}");
        let top = speed.iter().copied().fold(0., f32::max);
        assert!(top > pace + 1.2, "{top}");
        // One arc: up, then down.
        let peak = speed.iter().position(|v| *v == top).unwrap();
        assert!(speed[..peak].is_sorted_by(|a, b| *a <= b + 0.01));
        assert!(speed[peak..].is_sorted_by(|a, b| *a >= b - 0.01));
        let gone = v[..25].iter().map(|v| v.x).sum::<f32>() * DT;
        assert!((gone / 3.12 - 1.).abs() < 0.1, "{gone}");
    }
    // From standing it ends standing, with the old length.
    let mut r = Run::new();
    let v = r.roll(Vec2::ZERO, false, 40);
    let gone = v.iter().map(|v| v.length()).sum::<f32>() * DT;
    assert!((gone / 3.12 - 1.).abs() < 0.03, "{gone}");
    assert!(v[25..].iter().all(|v| v.length() < 0.01));
}

#[test]
fn a_roll_runs_out_into_whatever_is_wanted_by_then() {
    let mut r = Run::new();
    r.roll(Vec2::X, false, 8);
    let v = r.go(Vec2::X, true, 30);
    assert!(v.iter().all(|v| v.x > 5.), "{v:?}");
    assert!((v[17].x - SPRINT).abs() < 0.7);
    let mut r = Run::new();
    r.go(Vec2::X, true, 20);
    r.roll(Vec2::X, true, 8);
    let v = r.go(Vec2::ZERO, false, 25);
    assert!(v[17].length() < 0.7, "{v:?}");
}

#[test]
fn an_action_pressed_during_a_roll_starts_as_it_ends() {
    let mut r = Run::new();
    r.roll(Vec2::X, false, 10);
    r.pad.action = Some(Cast(Spark));
    r.tick();
    r.pad.action = None;
    while r.me().1.roll != 0 {
        assert_eq!(r.me().1.gesture.action, None);
        r.tick();
    }
    assert_eq!(r.me().1.gesture.action, Some(Cast(Spark)));
    // What was held before the roll does not come back by itself.
    let mut r = Run::new();
    r.pad.action = Some(Cast(Beam));
    r.go(Vec2::ZERO, false, 10);
    r.roll(Vec2::X, false, 1);
    r.pad.action = None;
    r.go(Vec2::X, false, 40);
    assert_eq!(r.me().1.gesture.action, None);
}

#[test]
fn a_roll_pressed_a_little_early_is_kept() {
    for (early, rolls) in [(11, true), (16, false)] {
        let mut r = Run::new();
        r.roll(Vec2::X, false, 1);
        while r.me().1.roll_cd != early + 1 {
            r.tick();
        }
        r.roll(Vec2::X, false, early as usize + 6);
        assert_eq!(r.me().1.roll != 0, rolls, "{early} ticks early");
    }
}

#[test]
fn a_tap_dashes_and_a_hold_sprints() {
    for (held, dashes) in [(1, true), (6, true), (11, true), (12, false), (30, false)] {
        for way in [Vec2::ZERO, Vec2::X] {
            let mut r = Run::new();
            r.go(way, true, held);
            assert_eq!(r.me().1.dash, 0);
            if way != Vec2::ZERO && held > 8 {
                // The sprint began on the press.
                assert!(r.me().0.locomotion.length() > WALK);
            }
            r.go(way, false, 1);
            assert_eq!(r.me().1.dash == 1, dashes, "held for {held} ticks");
        }
    }
}

#[test]
fn a_dash_is_short_and_offers_no_safety() {
    for way in [Vec2::ZERO, Vec2::NEG_X] {
        let mut r = Run::new();
        r.go(way, false, 20);
        r.go(way, true, 3);
        let aim = vec2(4., 1.).normalize();
        let v = r.go(way, false, 20);
        let ticks = v.iter().position(|v| v.length() < WALK + 0.01).unwrap();
        assert!((9..=10).contains(&ticks), "{ticks}");
        let gone = v[..10].iter().map(|v| v.length()).sum::<f32>() * DT;
        assert!((gone - 1.5).abs() < 0.08, "{gone}");
        let to = way.normalize_or(aim);
        assert!(v[..10].iter().all(|v| v.normalize().dot(to) > 0.999));
    }
    let mut r = Run::new();
    r.go(Vec2::ZERO, true, 3);
    r.go(Vec2::ZERO, false, 1);
    while r.me().1.dash != 0 {
        assert!(!r.me().1.evading());
        r.tick();
    }
}

#[test]
fn a_dash_goes_on_into_a_sprint() {
    let mut r = Run::new();
    r.go(Vec2::X, false, 10);
    r.go(Vec2::X, true, 4);
    r.go(Vec2::X, false, 4);
    let v = r.go(Vec2::X, true, 25);
    assert!(v.iter().all(|v| v.x > SPRINT - 0.7), "{v:?}");
    assert!((v[24].x - SPRINT).abs() < 0.01);
}

fn refused(r: &Run) -> usize {
    let tired = Event::Refused(Refusal::Tired);
    r.me().1.events.iter().filter(|e| **e == tired).count()
}
fn stamina(r: &mut Run, points: f32) {
    let f = &mut r.s.stage().1.fighters[0];
    (f.stamina, f.winded) = (points, 9.);
}
#[test]
fn an_empty_bar_ends_the_sprint_until_the_key_comes_up() {
    let mut r = Run::new();
    stamina(&mut r, 10.);
    r.go(Vec2::X, true, 60);
    assert!(r.me().1.tired);
    let walk = |v: &[Vec2]| v.iter().all(|v| (v.length() - WALK).abs() < 0.01);
    // Holding on does not start again, even with enough points.
    assert!(walk(&r.go(Vec2::X, true, 130)));
    assert!(!r.me().1.tired);
    r.go(Vec2::X, false, 13);
    r.go(Vec2::X, true, 20);
    assert!((r.me().0.locomotion.length() - SPRINT).abs() < 0.01);
    // Letting go does not help before enough points are back.
    let mut r = Run::new();
    stamina(&mut r, 1.);
    r.go(Vec2::X, true, 20);
    r.go(Vec2::X, false, 1);
    assert!(walk(&r.go(Vec2::X, true, 20)[2..]));
}
#[test]
fn rolls_and_dashes_pay_once_and_are_refused_once() {
    let mut r = Run::new();
    r.roll(Vec2::X, false, 1);
    assert_eq!(r.me().1.stamina, STAMINA - ROLL_COST);
    r.go(Vec2::X, false, 30);
    r.s.stage().1.fighters[0].winded = 9.;
    // Pressed again and again before it is possible: one roll, one price.
    let before = r.me().1.stamina;
    let mut rolls = 0;
    for _ in 0..14 {
        r.roll(Vec2::X, false, 1);
        rolls += usize::from(r.me().1.roll == 1);
        assert_eq!(refused(&r), 0);
    }
    assert_eq!(rolls, 1);
    assert_eq!(r.me().1.stamina, before - ROLL_COST);

    let mut r = Run::new();
    r.go(Vec2::ZERO, true, 3);
    r.go(Vec2::ZERO, false, 30);
    assert_eq!(STAMINA - r.me().1.stamina, DASH_COST);
    for dash in [false, true] {
        let mut r = Run::new();
        stamina(&mut r, 14.);
        let mut told = 0;
        if dash {
            r.go(Vec2::ZERO, true, 3);
        }
        r.pad.roll = !dash;
        for _ in 0..30 {
            r.go(Vec2::ZERO, false, 1);
            told += refused(&r);
            assert!(!r.me().1.bursting());
        }
        assert_eq!((told, r.me().1.stamina), (1, 14.));
    }
}
/// Start a roll or a dash out of whatever the hands do.
fn burst(r: &mut Run, dash: bool, action: Option<Action>) {
    r.pad.action = action;
    if dash {
        r.go(Vec2::ZERO, true, 3);
        r.go(Vec2::ZERO, false, 1);
    } else {
        r.roll(Vec2::ZERO, false, 1);
    }
    assert!(r.me().1.bursting());
}
fn runes(r: &Run) -> [u16; 7] {
    r.me().1.gear.runes()
}
#[test]
fn a_cast_cut_short_by_a_roll_or_dash_spends_nothing_and_can_start_again() {
    for dash in [false, true] {
        for spell in [Orb, Spark] {
            let mut r = Run::new();
            let full = runes(&r);
            r.pad.power = 3;
            r.pad.action = Some(Cast(spell));
            r.go(Vec2::ZERO, false, 30);
            burst(&mut r, dash, Some(Cast(spell)));
            // The same spell pressed anew on the way.
            r.pad.action = None;
            r.go(Vec2::ZERO, false, 3);
            r.pad.action = Some(Cast(spell));
            r.go(Vec2::ZERO, false, 1);
            r.pad.action = None;
            while r.me().1.bursting() {
                assert_eq!(runes(&r), full);
                r.go(Vec2::ZERO, false, 1);
            }
            assert!(r.s.snapshot().effects.is_empty());
            let h = r.me().1.gesture;
            assert_eq!((h.action, h.age), (Some(Cast(spell)), 1), "{dash}");
            r.go(Vec2::ZERO, false, 160);
            assert_eq!(full[spell.element()] - runes(&r)[spell.element()], 7);
        }
    }
}
#[test]
fn a_roll_or_dash_lets_go_of_held_shields_and_area_spells() {
    for dash in [false, true] {
        for spell in [Shield, Dome, Nova, Mend, Gust, Push] {
            let mut r = Run::new();
            r.s.endless(0, spell == Dome);
            r.pad.action = Some(Cast(spell));
            r.go(Vec2::ZERO, false, 50);
            let paid = runes(&r);
            burst(&mut r, dash, Some(Cast(spell)));
            assert_eq!(r.me().1.sustains(), None);
            r.pad.action = None;
            r.go(Vec2::ZERO, false, 140);
            assert_eq!(runes(&r), paid, "{spell:?} {dash}");
            assert_eq!(r.me().1.gesture.action, None);
            let fx = &r.s.snapshot().effects;
            assert!(!fx.iter().any(|e| e.kind == Kind::Ward(spell)));
        }
    }
}
#[test]
fn a_held_spell_keeps_its_slower_pace() {
    for (spell, pace) in [(Nova, WALK), (Mend, WALK), (Gust, WALK), (Push, WALK)] {
        for sprint in [false, true] {
            let mut r = Run::new();
            r.s.endless(0, true);
            r.pad.action = Some(Cast(spell));
            r.go(Vec2::ZERO, false, 20);
            let v = r.go(Vec2::X, sprint, 15);
            assert!(
                (v[14].length() - pace * HOLD_PACE).abs() < 0.01,
                "{spell:?}"
            );
            assert_eq!(r.me().1.stamina, STAMINA);
        }
    }
}
#[test]
fn each_blink_ring_has_its_own_rest() {
    let mut r = Run::new();
    let gear = &mut r.s.stage().1.fighters[0].gear;
    gear.equip(items::index("P08").unwrap());
    gear.equip(items::index("P08").unwrap());
    let blink = |r: &mut Run, ring| {
        let at = r.me().0.at;
        r.pad.ring = Some(ring);
        r.tick();
        r.pad.ring = None;
        r.me().0.at.distance(at) > 0.4
    };
    let left = |r: &Run, ring| r.me().1.ring_cooldown(ring).unwrap().0;
    assert!(blink(&mut r, 0));
    assert_eq!((left(&r, 0), left(&r, 1)), (BLINK_TICKS, 0));
    r.go(Vec2::ZERO, false, 50);
    assert!(!blink(&mut r, 0) && blink(&mut r, 1));
    assert_eq!((left(&r, 0), left(&r, 1)), (BLINK_TICKS - 52, BLINK_TICKS));
    // In the pack and on the ground a ring rests on, but it does not come back fresh.
    let pick = |r: &mut Run, pick| {
        r.pad.pick = Some(pick);
        r.tick();
        r.pad.pick = None;
    };
    pick(&mut r, items::Pick::Stow(items::RING));
    assert_eq!(r.me().1.ring_cooldown(0), None);
    r.go(Vec2::ZERO, false, 30);
    let place = r.me().1.gear.pack.len() - 1;
    pick(&mut r, items::Pick::Wear(place));
    assert_eq!(left(&r, 0), BLINK_TICKS - 84);
    r.s.stage().1.items.clear();
    pick(&mut r, items::Pick::DropWorn(items::RING2));
    r.go(Vec2::ZERO, false, 20);
    r.pad.pickup = true;
    r.tick();
    r.pad.pickup = false;
    assert_eq!(left(&r, 1), BLINK_TICKS - 54);
    assert!(!blink(&mut r, 0) && !blink(&mut r, 1));
    r.go(Vec2::ZERO, false, BLINK_TICKS as usize);
    assert!(blink(&mut r, 0) && blink(&mut r, 1));
}

#[test]
fn free_hands_turn_with_the_sprint_and_an_action_turns_back_at_once() {
    let mut r = Run::new();
    r.go(Vec2::NEG_X, true, 20);
    assert!(r.me().0.dir.dot(Vec2::NEG_X) > 0.999);
    r.pad.action = Some(Cast(Spark));
    r.tick();
    let aim = vec2(4., 1.).normalize();
    assert!(r.me().0.dir.dot(aim) > 0.99, "{}", r.me().0.dir);
    // Without an action it comes round with the walk.
    r.pad.action = None;
    r.go(Vec2::NEG_X, true, 60);
    r.go(Vec2::NEG_X, false, 14);
    assert!(r.me().0.dir.dot(aim) > 0.99);
}

#[test]
fn a_rock_is_passed_without_getting_stuck() {
    let mut r = Run::new();
    let rock = r.s.stage().0.iter_mut().find(|a| a.kind == Body::Rock);
    rock.unwrap().at = vec2(0.6, 14.35);
    let v = r.go(Vec2::X, false, 60);
    let slowest = v[8..].iter().map(|v| v.length()).fold(9., f32::min);
    assert!(slowest > 0.4 * WALK, "{slowest}");
    assert!(v.iter().all(|v| v.length() < WALK * 1.08));
    assert!(r.me().0.at.x > 1.5, "{}", r.me().0.at);
}

#[test]
fn the_same_inputs_give_the_same_state() {
    let play = || {
        let mut r = Run::new();
        for i in 0..400u32 {
            let way = Vec2::from_angle((i / 23) as f32 * 1.9);
            r.pad.movement = if i % 90 < 70 { way } else { Vec2::ZERO };
            r.pad.sprint = i % 50 > 40 || i % 130 < 40;
            r.pad.roll = i % 77 == 0;
            r.pad.action = (i % 60 > 52).then_some(Cast(Spark));
            r.tick();
        }
        format!("{:?}", r.s.snapshot())
    };
    assert_eq!(play(), play());
}
