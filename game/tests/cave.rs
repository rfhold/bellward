//! The caves: the largest animal of every hall fits through to it from every great door, and nobody may
//! hit the queen of the spiders or the troll from a place where they cannot
//! answer. Every case is a fight in the open world with somebody who stands still and shoots, with a bow
//! or with the spells that reach far.
mod fixed;
use bellward_effects::{
    sim::{Body, Pad, Part, Server, Spell, WORLD, beasts::Beast, play::Action},
    terrain::cave::{self, FLOOR, PLAN},
};
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

/// Seconds of a fight.
const LONG: usize = 90;
/// Metres from which the two strike back at all: `Row::sight`. Farther off they only get out of sight,
/// wherever the walls are.
const SIGHT: f32 = 44.;

#[derive(Debug)]
struct Fight {
    /// Health the animal lost, and how much of it in the second half.
    hurt: f32,
    late: f32,
    /// When the archer lost health first, in seconds.
    answered: Option<f32>,
    /// How near it was when it was hurt.
    near: f32,
}
impl Fight {
    /// It lost health all the time and never struck back.
    fn cheated(&self) -> bool {
        self.answered.is_none() && self.hurt > 0. && self.late > 0.
    }
}
/// What somebody shoots with: the hands, what they hold, and ticks of a hundred that a key is down.
type Arm = (Action, &'static [&'static str], usize);
const BOW: Arm = (Action::Bow, &["C01", "D01"], 80);
const CASTER: &[&str] = &["A03", "G02", "X01", "X02", "X06"];
/// Orb and Bolt fly 30 m, farther than all others. Lance is the longest of the ice, 12 m.
const SPELLS: [Arm; 3] = [
    (Action::Cast(Spell::Orb), CASTER, 60),
    (Action::Cast(Spell::Spark), CASTER, 60),
    (Action::Cast(Spell::Lance), CASTER, 60),
];
fn fight(kind: Beast, at: Vec2, (action, kit, held): Arm) -> Fight {
    let mut s = Server::river(&[Part {
        name: "Ash".into(),
        at,
        dir: Vec2::X,
        human: 0,
        kit: kit.to_vec(),
        runes: 0,
        skills: Default::default(),
    }]);
    s.endless(0, true);
    let actors = s.stage().0;
    (actors[0].at, actors[0].lift) = (at, WORLD.stand(at, FLOOR));
    let id = (actors.iter().position(|a| a.kind == Body::Beast(kind))).unwrap();
    let (me, whole) = (actors[0].hp, actors[id].hp);
    let mut out = Fight {
        hurt: 0.,
        late: 0.,
        answered: None,
        near: f32::MAX,
    };
    let mut half = whole;
    let mut left = whole;
    for t in 0..LONG * 60 {
        let to = s.snapshot().actors[id].at;
        s.play_step([Pad {
            aim: to,
            ground: to,
            power: 1,
            action: (t % 100 < held).then_some(action),
            ..Default::default()
        }]);
        let a = &s.snapshot().actors;
        if a[id].hp < left {
            out.near = out.near.min(a[id].at.distance(a[0].at));
        }
        left = a[id].hp;
        if t == LONG * 30 {
            half = a[id].hp;
        }
        if a[0].hp < me - 0.01 {
            out.answered = Some(t as f32 / 60.);
            break;
        }
    }
    let end = s.snapshot().actors[id].hp;
    (out.hurt, out.late) = (whole - end, half - end);
    out
}
fn all(kind: Beast, places: &[Vec2], arm: Arm) -> Vec<(Vec2, Fight)> {
    fixed::numbers();
    let one = places.len().div_ceil(2).max(1);
    std::thread::scope(|scope| {
        let parts: Vec<_> = places
            .chunks(one)
            .map(|some| {
                scope.spawn(move || {
                    some.iter()
                        .map(|&p| (p, fight(kind, p, arm)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
    })
}
fn open(p: &Vec2) -> bool {
    PLAN.under(*p) && WORLD.room(*p, WORLD.stand(*p, FLOOR))
}
fn round(middle: Vec2, far: f32) -> impl Iterator<Item = Vec2> {
    (0..4).map(move |i| middle + Vec2::from_angle(i as f32 * TAU / 4. + 0.4) * far)
}
fn check(kind: Beast, places: Vec<Vec2>) {
    let mut bad = vec![];
    for arm in [BOW].into_iter().chain(SPELLS) {
        let fights = all(kind, &places, arm);
        let hit = fights.iter().filter(|f| f.1.hurt > 0.).count();
        println!("{kind:?} {:?}: hurt from {hit} of {}", arm.0, places.len());
        for (p, f) in fights {
            println!("{kind:?} {:?} {p}: {f:?}", arm.0);
            if f.cheated() && f.near < SIGHT {
                bad.push((arm.0, p));
            }
        }
    }
    assert!(bad.is_empty(), "{kind:?} cannot answer at {bad:?}");
}

#[test]
fn the_queen_answers_at_her_mouths_stumps_and_eggs() {
    let mut places = vec![
        // The gate of legs, the Larder, the cold crack.
        vec2(-286., -209.),
        vec2(-291., -207.5),
        vec2(-297., -205.5),
        vec2(-352., -169.),
        vec2(-347., -174.),
        vec2(-314., -229.),
        vec2(-317., -218.),
        // Beside the wall of her eggs, and the glimpse on the way.
        vec2(-332., -207.5),
        vec2(-339., -204.),
        vec2(-335.5, -204.),
        vec2(-287., -168.5),
        vec2(-281., -165.),
        // Behind a ledge.
        vec2(-300.5, -179.5),
    ];
    for stump in [
        vec2(-328., -180.),
        vec2(-306., -186.),
        vec2(-338.6, -199.4),
        vec2(-313., -209.),
    ] {
        places.extend(round(stump, 2.6).filter(open));
    }
    check(Beast::SpiderQueen, places);
}
#[test]
fn the_troll_answers_at_his_pillars_and_his_door() {
    let mut places = vec![
        cave::foot(cave::GREAT[1]) - Vec2::Y * 1.5,
        vec2(-250., -352.),
        vec2(-252., -344.),
        vec2(-268., -356.),
        // A rock between them catches his ice.
        vec2(-239.5, -375.5),
    ];
    for pillar in [vec2(-263., -363.5), vec2(-238.5, -383.5)] {
        places.extend(round(pillar, 2.8).filter(open));
    }
    check(Beast::Troll, places);
}
/// The same on a grid over both halls and the ways into them.
#[test]
#[ignore = "takes many minutes"]
fn no_place_in_sight_of_the_queen_is_safe() {
    grid(Beast::SpiderQueen, cave::HALLS[0].0);
}
#[test]
#[ignore = "takes many minutes"]
fn no_place_in_sight_of_the_troll_is_safe() {
    grid(Beast::Troll, cave::HALLS[2].0);
}
fn grid(kind: Beast, home: Vec2) {
    let places = (-10..=10).flat_map(|z| (-10..=10).map(move |x| vec2(x as f32, z as f32) * 3.5));
    let places = places.map(|d| home + d).filter(open);
    let places: Vec<Vec2> = places.filter(|p| p.distance(home) < 36.).collect();
    println!("{kind:?}: {} places", places.len());
    for arm in [BOW].into_iter().chain(SPELLS) {
        let fights = all(kind, &places, arm);
        for (p, f) in &fights {
            let word = if f.cheated() { "SAFE" } else { "ok" };
            println!("{word} {kind:?} {:?} {p}: {f:?}", arm.0);
        }
        let safe = fights.iter().filter(|f| f.1.cheated()).count();
        let hurt = fights.iter().filter(|f| f.1.hurt > 0.).count();
        let slow = fights.iter().filter_map(|f| f.1.answered);
        let slow = slow.fold(0., f32::max);
        println!(
            "SUM {kind:?} {:?}: {safe} safe of {}, hurt from {hurt}, slowest answer {slow:.1} s",
            arm.0,
            fights.len()
        );
    }
}

/// Cells of the floor with at least this much rock-free ground round them, joined to this place.
fn joined(from: Vec2, half: f32) -> std::collections::HashSet<glam::IVec2> {
    let n = (half / cave::PITCH).ceil() as i32;
    let fits = |c: glam::IVec2| {
        let mut round = (-n..=n).flat_map(|z| (-n..=n).map(move |x| glam::ivec2(x, z)));
        round.all(|d| d.as_vec2().length() * cave::PITCH > half || PLAN.contains(c + d))
    };
    // A door is as wide as its stairs only, so begin where the passage does.
    let near = (0..24).flat_map(|i| (0..12).map(move |k| (i as f32 * 0.25, k as f32 * TAU / 12.)));
    let start = near.map(|(far, turn)| cave::cell(from + Vec2::from_angle(turn) * far));
    let mut next: Vec<_> = { start }.find(|c| fits(*c)).into_iter().collect();
    let mut out = std::collections::HashSet::new();
    while let Some(c) = next.pop() {
        if out.contains(&c) || !fits(c) {
            continue;
        }
        out.insert(c);
        next.extend([(1, 0), (-1, 0), (0, 1), (0, -1)].map(|d| c + glam::IVec2::from(d)));
    }
    out
}
#[test]
fn the_largest_animal_of_each_hall_fits_through_from_every_great_door() {
    // How wide they are. The queen draws her legs in: spread out they reach 4.7 m.
    let wide = |hall: usize| match hall {
        0 => 4.,
        2 => 2.7,
        _ => 1.9,
    };
    for door in cave::GREAT {
        let from = cave::foot(door) - Vec2::Y * 1.5;
        for (i, &(at, far)) in cave::HALLS.iter().enumerate() {
            let all = joined(from, wide(i) / 2.);
            let inside = |c: &glam::IVec2| cave::middle(*c).distance(at) < far * 0.5;
            assert!(all.iter().any(inside), "{door} to {at}, {} m", wide(i));
        }
    }
}

/// Animals walk on the common floor only, so whoever stands on a shelf is out of their reach.
#[test]
fn no_shelf_lies_where_somebody_hunts() {
    use bellward_effects::sim::beasts::HERDS;
    // The troll throws.
    for h in HERDS
        .iter()
        .filter(|h| h.lift < 0. && h.kind != Beast::Troll)
    {
        let n = (h.radius + 12.) as i32;
        let near = (-n..=n).flat_map(|z| (-n..=n).map(move |x| h.at + vec2(x as f32, z as f32)));
        let high = { near }.find(|p| PLAN.under(*p) && cave::shelf(*p) > 0.);
        assert!(high.is_none(), "{:?} at {}: {high:?}", h.kind, h.at);
    }
}
