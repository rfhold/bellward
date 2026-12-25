//! The numbers that were asked for, measured by playing. Nothing here reads a constant
//! of the game: a changed number must be changed here too.
//! `--nocapture` prints what was measured.
mod fixed;
use bellward_effects::sim::{
    Action::{Axe, Block, Bow, Cast, Sword},
    Kind::*,
    Spell::*,
    items::{Page, Pick, Shelf, Thing, index},
    *,
};
use glam::{Vec2, vec2};

const TICKS: u32 = 60;

struct Yard(Server);
impl Yard {
    /// The first character with 100 runes of each kind and an Herbal of six pages.
    /// The second stands at `x`, everyone and everything else is far away.
    fn new(x: f32) -> Self {
        let mut s = fixed::grounds(35);
        let (actors, play) = s.stage();
        for (i, a) in actors.iter_mut().enumerate().skip(1) {
            a.at = vec2(-20., 20. - i as f32 * 0.6);
        }
        actors[1].at = Vec2::X * x;
        play.fighters[1].gear = Default::default();
        play.items.clear();
        let mut y = Self(s);
        y.gear().equip(index("G02").unwrap());
        let pages = ["X01", "X02", "X03", "X04", "X05", "X06"];
        y.gear().book = pages.map(Page::new).to_vec();
        y
    }
    fn gear(&mut self) -> &mut items::Gear {
        &mut self.0.stage().1.fighters[0].gear
    }
    fn me(&self) -> &Fighter {
        &self.0.snapshot().play.as_ref().unwrap().fighters[0]
    }
    fn body(&self, id: usize) -> &Actor {
        &self.0.snapshot().actors[id]
    }
    fn runes(&self, spell: Spell) -> u16 {
        self.me().gear.runes()[spell.element()]
    }
    fn step(&mut self, pad: Pad) {
        self.0.play_step([pad, Pad::default()]);
    }
    fn run(&mut self, pad: Pad, ticks: u32) {
        for _ in 0..ticks {
            self.step(pad);
        }
    }
    fn pick(&mut self, pick: Pick) {
        self.step(Pad {
            pick: Some(pick),
            ..Default::default()
        });
    }
}
fn at(action: Action, power: u8, at: Vec2) -> Pad {
    Pad {
        aim: at,
        ground: at,
        action: Some(action),
        power,
        ..Default::default()
    }
}
fn cast(spell: Spell, power: u8) -> Pad {
    at(Cast(spell), power, Vec2::X * 5.)
}
fn off(pad: Pad) -> Pad {
    Pad {
        action: None,
        ..pad
    }
}

#[test]
fn runes_paid_by_streams_and_held_spells() {
    for (level, cost) in [(1, 1), (2, 3), (3, 7)] {
        for spell in [Beam, Fire, Chain, Link, Ice] {
            let mut y = Yard::new(12.);
            let mut paid = vec![];
            for t in 0..5 * TICKS {
                let before = y.runes(spell);
                y.step(cast(spell, level));
                if y.runes(spell) != before {
                    assert_eq!(before - y.runes(spell), cost);
                    paid.push(t);
                }
            }
            let gaps: Vec<_> = paid.windows(2).map(|w| w[1] - w[0]).collect();
            assert!(paid[0] < 10, "{spell:?} pays at the start, {paid:?}");
            assert_eq!(gaps, [60; 4], "{spell:?} {level}");
        }
        for spell in [
            Nova, Burst, Flash, Mend, Gust, Vortex, Revive, Shield, Wall, Dome,
        ] {
            let mut y = Yard::new(12.);
            let mut paid = vec![];
            for t in 0..9 * TICKS {
                let before = y.runes(spell);
                y.step(cast(spell, level));
                if y.runes(spell) != before {
                    assert_eq!(before - y.runes(spell), cost);
                    paid.push(t);
                }
            }
            let gaps: Vec<_> = paid.windows(2).map(|w| w[1] - w[0]).collect();
            assert!(paid[0] < 40, "{spell:?} {paid:?}");
            assert_eq!(gaps, [120; 4], "{spell:?} {level}");
        }
    }
}
#[test]
fn seconds_a_cast_takes_by_level() {
    for spell in [Orb, Spark, Lance] {
        let seconds = [1, 2, 3].map(|level| {
            let mut y = Yard::new(12.);
            let mut t = 0;
            while !y.0.snapshot().effects.iter().any(|e| e.owner == 0) {
                y.step(cast(spell, level));
                t += 1;
            }
            t as f32 / TICKS as f32
        });
        println!("{spell:?} {seconds:?} s");
        assert_eq!(seconds, [0.3, 0.7, 1.2], "{spell:?}");
    }
}
#[test]
fn casts_from_one_fresh_page() {
    for (id, spell, uses) in [
        ("X01", Inferno, 5),
        ("X02", Strike, 8),
        ("X03", Dome, 6),
        ("X04", Revive, 3),
        ("X05", Vortex, 8),
        ("X06", Lance, 12),
    ] {
        let mut y = Yard::new(12.);
        y.gear().book.clear();
        // Taken from the ground like any other page.
        let thing = Thing::new(index(id).unwrap());
        y.0.stage().1.items.push(items::Loose {
            thing,
            at: Vec2::X,
            lift: 0.,
        });
        y.step(Pad {
            pickup: true,
            ..Default::default()
        });
        let mut casts = 0;
        for _ in 0..20 {
            let before = y.runes(spell);
            y.step(cast(spell, 1));
            y.run(off(cast(spell, 1)), 100);
            casts += before - y.runes(spell);
        }
        assert_eq!(casts, uses, "{id}");
        assert!(y.me().gear.book.is_empty());
    }
}
#[test]
fn pages_that_fit_in_each_book() {
    for (id, limit) in [("G01", 4), ("G02", 6), ("G03", 8), ("G04", 24)] {
        let mut y = Yard::new(12.);
        *y.gear() = Default::default();
        y.gear().pack.push(Thing::new(index(id).unwrap()));
        y.pick(Pick::Wear(0));
        let worn = y.me().gear.worn.contains(&index(id));
        assert_eq!(worn, id != "G04", "only the travel book stays in the pack");
        let into = if worn { Shelf::Held } else { Shelf::Packed(0) };
        let mut fits = 0;
        for _ in 0..30 {
            y.gear().pack.push(Thing::new(index("X02").unwrap()));
            let place = y.me().gear.pack.len() - 1;
            y.pick(Pick::Shelve { place, into });
            fits += usize::from(y.me().gear.pack.len() == place);
            y.gear().pack.truncate(place);
        }
        assert_eq!(fits, limit, "{id}");
        // What lies in the travel book cannot be cast.
        y.run(cast(Strike, 1), 60);
        assert_eq!(y.runes(Strike), 0);
        assert!(y.0.snapshot().effects.is_empty());
        if !worn {
            assert_eq!(y.me().gear.pack[0].pages.len(), 24);
        }
    }
}
#[test]
fn seconds_a_blink_ring_rests() {
    let mut y = Yard::new(12.);
    for _ in 0..2 {
        y.gear().equip(index("P08").unwrap());
    }
    let mut blinks = [vec![], vec![]];
    for t in 0..13 * TICKS {
        // The first ring at every even tick, the second at every odd one, from tick 61 on.
        let ring = (t % 2) as usize;
        let from = y.body(0).at;
        let to = from + if t / 2 % 2 == 0 { Vec2::Y } else { -Vec2::Y };
        y.step(Pad {
            aim: to,
            ground: to,
            ring: (ring == 0 || t > TICKS).then_some(ring),
            ..Default::default()
        });
        if y.body(0).at.distance(from) > 0.5 {
            blinks[ring].push(t);
        }
    }
    assert_eq!(blinks, [vec![0, 300, 600], vec![61, 361, 661]]);
}
#[test]
fn stamina_of_a_roll_a_dash_and_a_second_of_sprint() {
    let walk = Pad {
        movement: Vec2::Y,
        ..Default::default()
    };
    let sprint = Pad {
        sprint: true,
        ..walk
    };
    let mut y = Yard::new(12.);
    y.step(Pad { roll: true, ..walk });
    assert_eq!(y.me().stamina, 70.);
    let mut y = Yard::new(12.);
    // Shift tapped while standing.
    let tap = Pad {
        movement: Vec2::ZERO,
        ..sprint
    };
    y.run(tap, 4);
    y.run(Pad::default(), 2);
    assert_eq!(y.me().stamina, 85.);
    let mut y = Yard::new(12.);
    y.run(sprint, TICKS);
    let one = y.me().stamina;
    y.run(sprint, 2 * TICKS);
    println!(
        "sprint: {one} after a second, {} after three",
        y.me().stamina
    );
    assert!((one - 88.).abs() < 0.01 && (y.me().stamina - 64.).abs() < 0.01);
    // It comes back after 0.7 s, 22 points a second.
    let mut wait = 0;
    let low = y.me().stamina;
    while y.me().stamina == low {
        y.step(walk);
        wait += 1;
    }
    y.run(walk, TICKS);
    let back = y.me().stamina - low;
    println!("back after {wait} ticks, then {back} in a second");
    assert!((41..=43).contains(&wait) && (back - 22.).abs() < 0.8);
}
#[test]
fn a_shield_gives_the_stamina_of_the_damage_until_it_breaks() {
    for carried in [false, true] {
        // The same blow on a bare body.
        let swing = at(Sword, 1, Vec2::ZERO);
        let play = |guard: bool, blows: u32| {
            let mut y = Yard::new(1.4);
            y.0.equip(1, "A02");
            let mut hold = cast(Shield, 1);
            if carried {
                y.0.equip(0, "H01");
                hold.action = Some(Block);
            }
            if !guard {
                hold.action = None;
            }
            y.run(hold, 20);
            let mut broke = None;
            for t in 0..blows * 60 {
                let hit = Pad {
                    action: swing.action.filter(|_| t % 60 < 2),
                    ..swing
                };
                // Standing bare, it would be hurt further and further away.
                y.0.stage().0[0].at = Vec2::ZERO;
                y.0.stage().0[1].at = Vec2::X * 1.4;
                // Nothing returns in between.
                y.0.stage().1.fighters[0].winded = 1.;
                y.0.play_step([hold, hit]);
                broke = broke.or(y.me().broken.then_some(t / 60 + 1));
            }
            (100. - y.body(0).hp, 100. - y.me().stamina, broke)
        };
        let (blow, _, _) = play(false, 1);
        let (hurt, lost, _) = play(true, 1);
        let needed = (100. / blow).ceil() as u32;
        let (_, _, broke) = play(true, needed);
        println!("carried {carried}: a blow of {blow} takes {lost}, {needed} blows break it");
        assert!(blow > 10. && hurt == 0. && (lost - blow).abs() < 0.01);
        assert_eq!(broke, Some(needed));
    }
}
#[test]
fn seconds_a_rock_and_a_tree_take() {
    let mut table = vec![];
    for (id, name) in [(6, "tree"), (7, "rock")] {
        // `rest` lets go for two ticks after so many, to cast again and again.
        let fell = |action: Action, power: u8, tool: Option<&str>, rest: u32| {
            let mut s = fixed::sandbox(35);
            let aim = s.snapshot().actors[id].at;
            let away = s.snapshot().actors[id].radius() + 0.75;
            if let Some(tool) = tool {
                s.equip(0, tool);
            }
            if tool.is_some() || action == Cast(Nova) {
                s.stage().0[0].at = aim - aim.normalize() * away;
            }
            let mut t = 0;
            let mut hits = 0;
            let mut hp = s.snapshot().actors[id].hp;
            while hp > 0. && t < 60 * TICKS {
                let mut pad = at(action, power, aim);
                pad.action = pad.action.filter(|_| t % rest < rest - 2);
                s.play_step([pad, Pad::default()]);
                let now = s.snapshot().actors[id].hp;
                hits += u32::from(now < hp - 0.5);
                hp = now;
                t += 1;
            }
            (t as f32 / TICKS as f32, hits, hp)
        };
        for level in 1..=3 {
            let beam = fell(Cast(Beam), level, None, u32::MAX);
            table.push(format!("{name} beam {level}: {:.1} s", beam.0));
            if level == 1 {
                let about = if id == 6 { 4. } else { 8. };
                assert!((beam.0 - about).abs() < 0.5, "{name} {beam:?}");
            }
            let orb = fell(Cast(Orb), level, None, u32::MAX);
            table.push(format!(
                "{name} orb {level}: {:.1} s, {} orbs",
                orb.0, orb.1
            ));
            if level == 1 {
                assert_eq!(orb.1, if id == 6 { 4 } else { 8 }, "{name}");
            }
            let held = fell(Cast(Nova), level, None, u32::MAX);
            let again = (8..=60)
                .step_by(4)
                .map(|rest| fell(Cast(Nova), level, None, rest))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap();
            table.push(format!(
                "{name} nova {level}: {:.1} s held, {:.1} s in {} casts",
                held.0, again.0, again.1
            ));
            for (what, (seconds, hits, _)) in [("beam", beam), ("nova", held)] {
                assert!(seconds > 2.5, "{what} {level} on a {name}: {seconds} s");
                assert!(what == "beam" || hits > 1);
            }
            // Letting go and casting again is no quicker way.
            assert!(again.0 > 2. && again.0 > held.0 * 0.75, "{level} {again:?}");
        }
        let (tool, item) = if id == 6 {
            (Axe, "I01")
        } else {
            (Action::Pick, "I02")
        };
        let swings = fell(tool, 1, Some(item), u32::MAX);
        table.push(format!(
            "{name} tool: {:.1} s, {} swings",
            swings.0, swings.1
        ));
        assert!((5..=6).contains(&swings.1), "{name} {swings:?}");
    }
    // Twenty seconds of each at the highest level leave the rock as it was.
    for spell in [Fire, Spark, Inferno] {
        let mut s = fixed::sandbox(35);
        let aim = s.snapshot().actors[7].at;
        let mut hot = false;
        for t in 0..20 * TICKS {
            let mut pad = at(Cast(spell), 3, aim);
            pad.action = pad.action.filter(|_| t % 100 < 95);
            s.play_step([pad, Pad::default()]);
            hot |= s.snapshot().actors[7].heat > 0.;
        }
        assert!(hot, "{spell:?} never reached it");
        assert_eq!(s.snapshot().actors[7].hp, 100., "{spell:?}");
    }
    println!("{}", table.join("\n"));
}
#[test]
fn a_log_and_a_stone_fill_one_place_each() {
    let mut y = Yard::new(12.);
    for id in ["U05", "U06"] {
        let thing = Thing::new(index(id).unwrap());
        y.gear().pack.extend([thing.clone(), thing]);
    }
    // Out and in again, one by one, through the ground.
    let packed = |y: &Yard| y.me().gear.pack.len();
    for left in [4, 3, 2, 1] {
        assert_eq!(packed(&y), left + 1);
        y.pick(Pick::DropPack(1));
        y.run(Pad::default(), 60);
    }
    let grab = Pad {
        pickup: true,
        ..Default::default()
    };
    let ahead = |y: &Yard| {
        let play = y.0.snapshot().play.as_ref().unwrap();
        play.chunks().next().unwrap()
    };
    for n in 2..=5 {
        // They roll apart, so walk to each.
        let to = ahead(&y);
        y.0.stage().0[0].at = to;
        y.step(grab);
        assert_eq!(packed(&y), n);
    }
    assert!(y.me().gear.pack.iter().all(|t| t.count == 1));
    // The pack ends at 28 places.
    while packed(&y) < 28 {
        y.gear().pack.push(Thing::new(index("U05").unwrap()));
    }
    y.pick(Pick::DropPack(27));
    y.run(Pad::default(), 60);
    y.gear().pack.push(Thing::new(index("W01").unwrap()));
    let to = ahead(&y);
    y.0.stage().0[0].at = to;
    y.step(grab);
    assert_eq!(packed(&y), 28);
    assert_eq!(y.0.snapshot().play.as_ref().unwrap().chunks().count(), 1);
}
#[test]
fn seconds_a_lance_slows() {
    let mut y = Yard::new(4.);
    y.step(cast(Lance, 1));
    let away = Pad {
        movement: Vec2::X,
        aim: Vec2::X * 20.,
        ..Default::default()
    };
    // Ticks and way made with the chill and without it.
    let mut way = [(0, 0_f32); 2];
    for t in 0..6 * TICKS {
        if t % 60 == 0 {
            y.0.stage().0[1].at = Vec2::X * 4.;
        }
        let before = y.body(1).at;
        y.0.play_step([Pad::default(), away]);
        let now = *y.body(1);
        let w = &mut way[usize::from(now.chill == 0.)];
        *w = (w.0 + 1, w.1 + now.at.distance(before));
    }
    let pace = way.map(|(t, far)| far * TICKS as f32 / t as f32);
    println!("slowed for {} ticks, {pace:?} m/s", way[0].0);
    assert!((238..=242).contains(&way[0].0));
    assert!(pace[0] < 0.75 * pace[1]);
}
#[test]
fn wind_fire_and_life_on_yourself() {
    let own = |element, power| Pad {
        own: Some(element),
        power,
        ..Default::default()
    };
    // Out of the pond, in the elements' order: Fire 1, Life 4, Wind 5.
    for element in [1, 5] {
        for (level, cost) in [(1, 1), (2, 3), (3, 7)] {
            let mut y = Yard::new(12.);
            let pond = (0..400)
                .map(|i| Vec2::from_angle(i as f32 * 2.4) * 0.6 * (i as f32).sqrt())
                .find(|&p| land::depth(p) > 0.8)
                .unwrap();
            y.0.stage().0[0].at = pond;
            y.run(Pad::default(), 30);
            y.0.stage().0[0].at = Vec2::ZERO;
            y.run(Pad::default(), 30);
            assert!(y.me().wet > 0.);
            y.step(own(element, level));
            assert_eq!(y.me().wet, 0.);
            assert_eq!(y.me().gear.runes()[element], 100 - cost);
        }
    }
    for (level, cost, heal) in [(1, 1, 8.), (2, 3, 13.), (3, 7, 20.)] {
        let mut y = Yard::new(12.);
        y.0.stage().0[0].hp = 20.;
        y.step(own(4, level));
        assert_eq!(y.body(0).hp, 20. + heal);
        assert_eq!(y.me().gear.runes()[4], 100 - cost);
    }
    // Fire warms someone the ice has slowed, wind does not.
    for (element, chilled) in [(1, false), (5, true)] {
        let mut y = Yard::new(3.);
        y.0.play_step([Pad::default(), at(Cast(Flash), 1, Vec2::ZERO)]);
        for _ in 0..60 {
            y.0.play_step([Pad::default(); 2]);
        }
        assert!(y.body(0).chill > 0.);
        y.0.stage().1.fighters[0].wet = 1.;
        y.step(own(element, 1));
        assert_eq!(y.body(0).chill > 0., chilled);
    }
}
#[test]
fn wind_gathers_before_it_goes_off() {
    let released = |hold: u32| {
        let mut y = Yard::new(12.);
        let mut reach = 0_f32;
        let mut born = None;
        for t in 0..220 {
            let pad = cast(Push, 1);
            y.step(if t < hold { pad } else { off(pad) });
            for e in &y.0.snapshot().effects {
                if e.kind == Ray(Push) {
                    born = born.or(Some(t));
                    reach = reach.max(e.a.distance(e.b));
                }
            }
        }
        (born.unwrap(), reach)
    };
    let (_, tap) = released(1);
    let (_, full) = released(54);
    let (late, more) = released(150);
    println!("push: {tap:.2} m tapped, {full:.2} m after 0.9 s, {more:.2} m after 2.5 s");
    assert!((tap / full - 0.4).abs() < 0.03 && (full - more).abs() < 0.01);
    assert!(late >= 150, "it waits for the release");
    let mut y = Yard::new(2.);
    let mut t = 0;
    while !y.0.snapshot().effects.iter().any(|e| e.kind == Wave(Gust)) {
        y.step(cast(Gust, 1));
        t += 1;
    }
    assert_eq!(t, 36);
}
#[test]
fn sizes_by_level() {
    // The farthest someone may stand and still be hurt, chilled or healed.
    for spell in [Nova, Burst, Flash, Mend] {
        let reaches = |level: u8, x: f32| {
            let mut y = Yard::new(x);
            y.0.stage().0[1].hp = 60.;
            y.step(cast(spell, level));
            y.run(off(cast(spell, level)), 80);
            let b = y.body(1);
            b.hp != 60. || b.chill > 0. || b.at.x != x
        };
        let reach = [1, 2, 3].map(|level| {
            let (mut near, mut far) = (0.8, 14.);
            while far - near > 0.01 {
                let mid = (near + far) * 0.5;
                if reaches(level, mid) {
                    near = mid;
                } else {
                    far = mid;
                }
            }
            near
        });
        let ratio = [1, 2].map(|i| reach[i] / reach[0]);
        println!("{spell:?} reaches {reach:.2?} m, {ratio:.3?}");
        assert!((ratio[0] - 1.35).abs() < 0.03 && (ratio[1] - 1.7).abs() < 0.04);
    }
}
#[test]
fn a_bow_still_shoots_for_nothing_but_time() {
    let mut y = Yard::new(6.);
    y.0.equip(0, "C01");
    y.0.equip(0, "D01");
    let draw = at(Bow, 1, Vec2::X * 6.);
    y.run(draw, 90);
    y.run(off(draw), 60);
    assert!(y.body(1).hp < 100.);
    assert_eq!(y.me().gear.runes(), [100; 7]);
}
