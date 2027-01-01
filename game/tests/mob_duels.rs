//! Scripted players against one mob on open ground of the world. The first two only back away and
//! cast, the third also weaves, and the fourth backs away and rolls aside when a blow is about to
//! land. The others circle, or walk or sprint aside from the moment a blow begins.
//!
//! The table: `cargo test --release --test mob_duels -- --ignored --nocapture`, with `SEEDS=200` for
//! more fights, `FROM=1000` for other ones, `KINDS=wolf,bear` for other kinds, `COUNT=3` for three mobs
//! at once, `PEOPLE=2` for two players and `DRY=1` for crocodiles far from the water.
use bellward_effects::{
    bots::{Dice, arena::Entrant},
    sim::beasts::{Animal, Clip, Doing},
    sim::{Action, Actor, Balance, Beast, Body, DT, Numbers, Pad, Part, Server, Spell, WORLD},
    terrain::TERRAIN,
};
use glam::{Vec2, Vec3Swizzles, vec2};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Plan {
    Beam,
    Orb,
    /// Beam, and from side to side while it backs away, without a look at what the mob does.
    Weave,
    Dodge,
    /// Beam, on a walk round the mob a few metres off.
    Circle,
    /// Beam, and a few steps aside whenever a blow or a shot begins, at a walk or at a sprint.
    Sidestep,
    Sprint,
}
const PLANS: [Plan; 7] = [
    Plan::Beam,
    Plan::Orb,
    Plan::Weave,
    Plan::Dodge,
    Plan::Circle,
    Plan::Sidestep,
    Plan::Sprint,
];
/// The level at which a player meets this kind, and the runes that go into a cast then.
fn player(kind: Beast) -> (u8, u8) {
    match kind {
        Beast::Skeleton => (5, 1),
        Beast::Wolf => (10, 2),
        Beast::Ogre => (25, 2),
        Beast::Goblin => (5, 1),
        Beast::Imp | Beast::Zombie => (10, 2),
        Beast::Spider => (15, 2),
        Beast::Scorpion => (15, 2),
        Beast::Ghost => (20, 2),
        Beast::Bear | Beast::Werewolf => (30, 3),
        Beast::Vampire => (35, 3),
        Beast::Crab => (8, 1),
        Beast::Bull => (15, 2),
        Beast::Unicorn => (30, 3),
        Beast::Troll | Beast::Dracula | Beast::SpiderQueen | Beast::Dragon => (45, 3),
        _ => (20, 2),
    }
}
const MOST: f32 = 120.;
/// Metres to the foe that the player likes: it backs away below, and comes after it above.
const KEEPS: [f32; 2] = [8., 10.];
/// Radius of the open ground, and how far apart they begin.
const OPEN: f32 = 45.;
const APART: f32 = 9.;

/// Dry ground with nothing in the way.
fn open(p: Vec2) -> bool {
    let lift = WORLD.stand(p, 0.);
    TERRAIN.shore(p) < -1. && TERRAIN.depth(p) == 0. && lift == 0. && WORLD.room(p, lift)
}
/// The most open and level round of ground far from other mobs that hunt, and the same in the desert,
/// where a scorpion can dig.
static FIELD: LazyLock<Vec2> = LazyLock::new(|| field(open));
static SANDS: LazyLock<Vec2> = LazyLock::new(|| field(|p| open(p) && TERRAIN.soil(p).sand > 0.5));
fn field(open: impl Fn(Vec2) -> bool) -> Vec2 {
    let round = |at: Vec2| {
        (1..=5).flat_map(move |r| {
            (0..24).map(move |k| {
                at + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 24.)
                    * (r as f32 * OPEN / 5.)
            })
        })
    };
    let (low, high) = (WORLD.low, WORLD.high);
    let mut best = (f32::MAX, Vec2::ZERO);
    let steps = ((high - low) / 12.).as_ivec2();
    for z in 0..steps.y {
        for x in 0..steps.x {
            let at = low + vec2(x as f32, z as f32) * 12.;
            let near = |h: &&(Beast, usize, Vec2, f32, f32)| h.2.distance(at) < OPEN + h.3 + 15.;
            if !open(at) {
                continue;
            }
            let others = TERRAIN.herds.iter().filter(near).count() as f32;
            let shut = round(at).filter(|&p| !open(p)).count() as f32;
            let base = TERRAIN.hill(at);
            let steep: f32 = round(at).map(|p| (TERRAIN.hill(p) - base).abs()).sum();
            let cost = shut * 4. + steep * 0.2 + others * 20.;
            if cost < best.0 {
                best = (cost, at);
            }
        }
    }
    best.1
}

/// Places in the water where crocodiles live, with the way to open land.
static BANKS: LazyLock<Vec<(Vec2, Vec2)>> = LazyLock::new(|| {
    let herds = TERRAIN.herds.iter().filter(|h| h.0 == Beast::Crocodile);
    let mut all: Vec<_> = herds
        .filter_map(|h| {
            let spots = (0..400).map(|k| {
                let (x, z) = (k % 20, k / 20);
                h.2 + (vec2(x as f32, z as f32) / 9.5 - 1.) * h.3
            });
            let wet = spots.filter(|p| (1.5..3.5).contains(&TERRAIN.shore(*p)));
            let ways =
                wet.flat_map(|at| (0..16).map(move |k| (at, Vec2::from_angle(k as f32 * 0.3927))));
            let land = |&(at, way): &(Vec2, Vec2)| {
                let there = (2..=10).flat_map(|r| [-0.7, -0.35, 0., 0.35, 0.7].map(|a| (r, a)));
                there
                    .filter(|(r, a)| open(at + Vec2::from_angle(*a).rotate(way) * *r as f32 * 4.))
                    .count()
            };
            ways.filter(|(at, way)| open(*at + *way * APART))
                .map(|w| (land(&w), w))
                .max_by_key(|w| w.0)
        })
        .collect();
    all.sort_by_key(|w| std::cmp::Reverse(w.0));
    all.into_iter().map(|w| w.1).take(3).collect()
});
/// Seconds until a bull that paws or runs is there, for whoever stands in its way.
fn comes(b: &Animal, q: &Actor, p: &Actor) -> Option<f32> {
    let act = b.act.filter(|_| b.kind == Beast::Bull)?;
    let waits = match act.clip {
        Clip::ChargeStart => b.model().length(act.clip) - act.time,
        Clip::Charge => 0.,
        _ => return None,
    };
    let to = p.at - q.at;
    let along = to.dot(q.dir);
    (along > 0. && to.perp_dot(q.dir).abs() < 1.4).then(|| waits + (along - 1.8).max(0.05) / 9.)
}
fn number(name: &str, usual: u32) -> u32 {
    std::env::var(name).map_or(usual, |v| v.parse().unwrap())
}

#[derive(Debug)]
struct Duel {
    won: bool,
    lost: bool,
    seconds: f32,
    /// Seconds until the mob lost its first health.
    begun: f32,
    hurt: f32,
    /// Metres from its home at most.
    strayed: f32,
    /// Seconds in which nobody can hit it, all of them and the longest time at once.
    hid: f32,
    longest: f32,
}

fn duel(kind: Beast, plan: Plan, seed: u32, balance: Option<&Balance>, count: usize) -> Duel {
    let mut dice = Dice::new(seed);
    let (level, power) = player(kind);
    let me = Entrant::named(&format!("fighter@{level}"), 1).unwrap();
    let mut way = Vec2::from_angle(dice.roll() * std::f32::consts::TAU);
    let field = if kind == Beast::Scorpion {
        *SANDS
    } else {
        *FIELD
    };
    let mut home = field + Vec2::from_angle(dice.roll() * std::f32::consts::TAU) * 8. * dice.roll();
    // The desert has rocks. Nobody starts in one or behind one.
    let clear = |home: Vec2, way: Vec2| {
        (0..=24).all(|k| {
            [-1.5, 0., 1.5]
                .iter()
                .all(|side| open(home + way * k as f32 * 0.5 + way.perp() * *side))
        })
    };
    while kind == Beast::Scorpion && !clear(home, way) {
        way = Vec2::from_angle(dice.roll() * std::f32::consts::TAU);
        let off = Vec2::from_angle(dice.roll() * std::f32::consts::TAU);
        home = field + off * 8. * dice.roll();
    }
    if kind == Beast::Crocodile && number("DRY", 0) == 0 {
        (home, way) = BANKS[seed as usize % BANKS.len()];
    }
    let part = |at, dir, kit, skills| Part {
        name: "One".into(),
        at,
        dir,
        human: 0,
        kit,
        runes: 5000,
        skills,
    };
    let people = number("PEOPLE", 1) as usize;
    let mut parts: Vec<_> = (0..people)
        .map(|k| {
            let beside = way.perp() * k as f32 * 3.;
            part(home + way * APART + beside, -way, me.kit.clone(), me.skills)
        })
        .collect();
    parts.extend((0..count).map(|k| {
        let beside = way.perp() * (k.div_ceil(2) as f32 * if k % 2 == 0 { 2.4 } else { -2.4 });
        part(home + beside, way, vec![], Default::default())
    }));
    let mut s = Server::open_to(&parts, count + people);
    let ids: Vec<usize> = (people..people + count).collect();
    if let Some(balance) = balance {
        s.stage().1.balance = Numbers::from(balance.clone());
    }
    s.loose(kind, &ids);
    // Nobody else lives at this bank for the time of the duel.
    for (i, a) in s.stage().0.iter_mut().enumerate().skip(count + people) {
        if matches!(a.kind, Body::Beast(_)) && a.at.distance(home) < 80. {
            (a.kind, a.hp) = (Body::Gone, 0.);
            assert!(!ids.contains(&i));
        }
    }
    let spell = match plan {
        Plan::Orb => Spell::Orb,
        _ => Spell::Beam,
    };
    let mut out = Duel {
        won: false,
        lost: false,
        seconds: MOST,
        begun: MOST,
        hurt: 0.,
        strayed: 0.,
        hid: 0.,
        longest: 0.,
    };
    let (mut hp, mut aside) = (vec![s.snapshot().actors[0].hp; people], vec![1.; people]);
    let mut away = 0.;
    // How often each of them got up again.
    let (mut down, mut fell) = (vec![0; count + people], vec![false; count + people]);
    // The moment of the roll before the blow, a little different each time.
    let mut early = vec![0.16; people];
    let whole = s.snapshot().actors[people].hp;
    let mut weaves = vec![(1., 0); people];
    for tick in 0..(MOST / DT) as u32 {
        let state = s.snapshot();
        let play = state.play.as_ref().unwrap();
        let mut pads = vec![Pad::default(); people];
        for &i in &ids {
            let falls = state.actors[i].hp <= 0.;
            down[i] += u32::from(fell[i] && !falls);
            fell[i] = falls;
        }
        let gathers = matches!(kind, Beast::Skeleton | Beast::Zombie);
        let rises = gathers && ids.iter().any(|i| down[*i] == 0);
        if ids.iter().any(|i| state.actors[*i].hp < whole) {
            out.begun = out.begun.min(tick as f32 * DT);
        }
        for (hp, p) in hp.iter_mut().zip(&state.actors) {
            out.hurt += (*hp - p.hp).max(0.);
            *hp = p.hp;
        }
        if state.actors[..people].iter().all(|p| p.hp <= 0.) {
            (out.lost, out.seconds) = (true, tick as f32 * DT);
            break;
        }
        if fell[people..].iter().all(|f| *f) && !rises {
            (out.won, out.seconds) = (true, tick as f32 * DT);
            break;
        }
        // In the air it is only out of the reach of a sword.
        let hides = ids.iter().any(|&i| {
            let f = &play.fighters[i];
            !fell[i] && (f.evading() || f.beast.as_ref().is_some_and(|b| b.buried()))
        });
        away = if hides { away + DT } else { 0. };
        if out.begun < MOST {
            out.hid += if hides { DT } else { 0. };
            out.longest = out.longest.max(away);
        }
        for (me, slot) in pads.iter_mut().enumerate() {
            let p = &state.actors[me];
            if p.hp <= 0. {
                continue;
            }
            let gap = |i: usize| state.actors[i].at.distance(p.at);
            let near = |all: &mut dyn Iterator<Item = usize>| {
                all.min_by(|a, b| gap(*a).total_cmp(&gap(*b)))
            };
            let up = near(&mut ids.iter().copied().filter(|i| state.actors[*i].hp > 0.));
            let one = up.or_else(|| near(&mut ids.iter().copied())).unwrap();
            let q = &state.actors[one];
            out.strayed = out.strayed.max(q.at.distance(home));
            if tick % 10 == 0 && std::env::var("TRACE").is_ok() {
                let f = &play.fighters[one];
                let b = f.beast.as_ref().unwrap();
                println!(
                    "{:.1} far {:.1} home {:.0} me {:.0} it {:.0} {:?} {:?} age {} pace {:.1} stagger {} stamina {:.0}",
                    tick as f32 * DT,
                    q.at.distance(p.at),
                    q.at.distance(home),
                    p.hp,
                    q.hp,
                    b.doing,
                    f.gesture.action,
                    f.gesture.age,
                    q.locomotion.length(),
                    f.stagger,
                    f.stamina
                );
            }
            let to = q.at - p.at;
            let (far, ahead) = (to.length(), to.normalize_or(Vec2::X));
            let mut pad = Pad {
                aim: q.at,
                ground: q.at,
                power,
                ..Pad::default()
            };
            // Straight back, or as near to that as the ground lets it.
            let back = |want: Vec2| {
                let ways =
                    (0..16).map(|k| Vec2::from_angle(k as f32 * std::f32::consts::TAU / 16.));
                let clear = |w: Vec2| (1..=6).all(|k| open(p.at + w * k as f32));
                if clear(want) {
                    return want;
                }
                let free = ways.filter(|w| clear(*w));
                free.max_by(|a, b| a.dot(want).total_cmp(&b.dot(want)))
                    .unwrap_or(want)
            };
            if far < KEEPS[0] {
                pad.movement = back(-ahead);
            } else if far > KEEPS[1] {
                pad.movement = ahead;
            }
            // Nobody waits out of range for a mob that has not noticed them.
            let calm = ids.iter().all(|&i| {
                let b = play.fighters[i].beast.as_ref();
                state.actors[i].hp >= whole && b.is_some_and(|b| b.doing != Doing::Fighting)
            });
            if calm && tick >= 60 && far > KEEPS[0] {
                pad.movement = ahead;
            }
            if plan == Plan::Weave {
                let (side, turns) = &mut weaves[me];
                if *turns == 0 {
                    (*side, *turns) = (-*side, 40 + (dice.roll() * 50.) as u32);
                }
                *turns -= 1;
                let away = if far < KEEPS[0] { -ahead } else { pad.movement };
                pad.movement = back((away + ahead.perp() * *side).normalize());
            }
            if q.hp > 0. {
                pad.action = Some(Action::Cast(spell));
            }
            if plan == Plan::Circle {
                pad.movement = back((ahead.perp() + ahead * (far - 4.).clamp(-1., 1.)).normalize());
            }
            if matches!(plan, Plan::Sidestep | Plan::Sprint) {
                let begins = ids.iter().any(|&i| {
                    let b = play.fighters[i].beast.as_ref().filter(|_| gap(i) < 9.);
                    b.is_some_and(|b| {
                        if b.kind == Beast::Bull && comes(b, &state.actors[i], p).is_some() {
                            return true;
                        }
                        b.striking().is_some_and(|t| {
                            let hits = b.act.map(|a| b.model().hits(a.clip)).unwrap_or(&[]);
                            hits.last().is_some_and(|h| t < *h)
                        })
                    })
                });
                // Whoever ran out of range comes back.
                if far < KEEPS[1] + 2. {
                    pad.movement = Vec2::ZERO;
                }
                if begins {
                    pad.movement = back(ahead.perp() * aside[me]);
                    if plan == Plan::Sprint {
                        (pad.sprint, pad.action) = (true, None);
                    }
                } else {
                    aside[me] = if dice.roll() < 0.5 { 1. } else { -1. };
                }
            }
            if plan == Plan::Dodge {
                let comes = ids.iter().filter(|i| gap(**i) < 9.).filter_map(|&i| {
                    let b = play.fighters[i].beast.as_ref()?;
                    if let Some(left) = comes(b, &state.actors[i], p) {
                        return Some(left);
                    }
                    let striking = b.striking()?;
                    let act = b.act.as_ref()?;
                    let hits = b.model().hits(act.clip);
                    hits.iter().map(|h| h - striking).find(|t| *t > 0.)
                });
                // People and skeletons strike by the times of their weapon.
                let g = &play.fighters[one].gesture;
                let sword = (g.action == Some(Action::Sword) && g.release == 0 && far < 4.)
                    .then(|| (13. - g.age as f32) * DT);
                let flies = |at: Vec2, way: Vec2, speed: f32| {
                    let off = p.at - at;
                    let along = off.dot(way);
                    (along > 0. && off.perp_dot(way).abs() < 1.).then(|| along / speed)
                };
                let arrow = (play.arrows.iter())
                    .filter(|a| a.owner >= people && a.rest.is_none() && !a.spent)
                    .find_map(|a| {
                        let v = a.velocity.xz();
                        flies(a.at.xz(), v.normalize_or(Vec2::X), v.length().max(1.))
                    });
                let stone = play.missiles.iter().find_map(|m| flies(m.at, m.way, 14.));
                let web = (play.webs.iter())
                    .filter(|w| w.left > 0. && w.owner >= people)
                    .find_map(|w| flies(w.at, w.way, 14.));
                let all = [sword, arrow, stone, web]
                    .into_iter()
                    .flatten()
                    .chain(comes);
                let next = all.filter(|t| *t > 0.).fold(f32::MAX, f32::min);
                if next < early[me] && play.fighters[me].roll == 0 {
                    pad.roll = true;
                    pad.action = None;
                    pad.movement = back(ahead.perp() * aside[me]);
                    aside[me] = if dice.roll() < 0.5 { 1. } else { -1. };
                    early[me] = 0.16 + dice.spread() * 0.05;
                }
            }
            *slot = pad;
        }
        s.play_step(pads);
    }
    out
}

fn kinds() -> Vec<Beast> {
    match std::env::var("KINDS") {
        Ok(all) => (all.split(','))
            .map(|k| Beast::named(k).expect("a kind"))
            .collect(),
        Err(_) => vec![Beast::Wolf, Beast::Skeleton, Beast::Ogre],
    }
}
fn duels(kind: Beast, plan: Plan, seeds: std::ops::Range<u32>, n: Option<&Balance>) -> Vec<Duel> {
    seeds.map(|seed| duel(kind, plan, seed, n, 1)).collect()
}
fn share(all: &[Duel], f: impl Fn(&Duel) -> bool) -> f32 {
    all.iter().filter(|d| f(d)).count() as f32 / all.len() as f32
}

#[test]
#[ignore = "a list"]
fn each() {
    let plan = match std::env::var("PLAN").as_deref() {
        Ok("orb") => Plan::Orb,
        Ok("weave") => Plan::Weave,
        Ok("dodge") => Plan::Dodge,
        Ok("circle") => Plan::Circle,
        Ok("sidestep") => Plan::Sidestep,
        Ok("sprint") => Plan::Sprint,
        _ => Plan::Beam,
    };
    let count = number("COUNT", 1) as usize;
    for seed in number("FROM", 0)..number("FROM", 0) + number("SEEDS", 12) {
        let d = duel(kinds()[0], plan, seed, None, count);
        println!(
            "{seed} won {} hurt {:.0} in {:.1}",
            d.won, d.hurt, d.seconds
        );
    }
}
#[test]
#[ignore = "a table"]
fn table() {
    let (seeds, from) = (number("SEEDS", 60), number("FROM", 0));
    let count = number("COUNT", 1) as usize;
    let near = TERRAIN
        .herds
        .iter()
        .filter(|h| h.2.distance(*FIELD) < OPEN + 45.);
    let near: Vec<_> = near
        .map(|h| (h.0.name(), h.2.distance(*FIELD) as u32))
        .collect();
    println!("field at {}, herds by it {near:?}", *FIELD);
    println!(
        "kind | player | won | fell | open | unhurt wins | hurt | seconds to win | from the first hit | strayed | hidden | longest"
    );
    for kind in kinds() {
        for plan in PLANS {
            let all: Vec<_> = (from..from + seeds)
                .map(|seed| duel(kind, plan, seed, None, count))
                .collect();
            let mean = |f: &dyn Fn(&Duel) -> f32, all: &[&Duel]| {
                all.iter().map(|d| f(d)).sum::<f32>() / all.len().max(1) as f32
            };
            let won: Vec<_> = all.iter().filter(|d| d.won).collect();
            let every: Vec<_> = all.iter().collect();
            println!(
                "{count} {} | {plan:?}@{}x{} | {:.0}% | {:.0}% | {:.0}% | {:.0}% | {:.0} | {:.1} | {:.1} | {:.0} | {:.1} | {:.1}",
                kind.name(),
                player(kind).0,
                player(kind).1,
                share(&all, |d| d.won) * 100.,
                share(&all, |d| d.lost) * 100.,
                share(&all, |d| !d.won && !d.lost) * 100.,
                share(&all, |d| d.won && d.hurt == 0.) * 100.,
                mean(&|d| d.hurt, &every),
                mean(&|d| d.seconds, &won),
                mean(&|d| d.seconds - d.begun, &won),
                all.iter().map(|d| d.strayed).fold(0., f32::max),
                mean(&|d| d.hid, &every),
                all.iter().map(|d| d.longest).fold(0., f32::max),
            );
        }
    }
}

/// Whoever only walks back and casts gets hurt, whoever watches the blows does much better, and a
/// fight is short.
#[test]
fn backing_away_is_no_answer() {
    for (kind, longest) in [
        (Beast::Skeleton, 16.),
        (Beast::Wolf, 13.),
        (Beast::Ogre, 34.),
    ] {
        let name = kind.name();
        let all = PLANS.map(|plan| duels(kind, plan, 0..40, None));
        let unhurt = |d: &Duel| d.won && d.hurt == 0.;
        let mean = |all: &[Duel]| all.iter().map(|d| d.hurt).sum::<f32>() / all.len() as f32;
        let dodges = &all[3];
        for (plan, back) in PLANS.iter().zip(&all).take(3) {
            // Two of forty: a share of 5% that luck may bring.
            let free = share(back, unhurt);
            assert!(
                free <= 0.05,
                "{name}: {plan:?} wins {free} of the fights unhurt"
            );
            let more = share(dodges, unhurt) - free;
            assert!(
                more > 0.3,
                "{name}: a dodger wins only {more} more unhurt than {plan:?}"
            );
            assert!(
                mean(dodges) < mean(back) * 0.5,
                "{name}: dodging spares too little"
            );
            assert!(
                share(dodges, |d| d.won) >= share(back, |d| d.won),
                "{name}: {plan:?}"
            );
        }
        assert!(
            share(dodges, |d| d.won) > 0.95,
            "{name} beats a careful player"
        );
        let won: Vec<f32> = dodges.iter().filter(|d| d.won).map(|d| d.seconds).collect();
        let usual = won.iter().sum::<f32>() / won.len() as f32;
        assert!(usual < longest, "{name} takes {usual} s");
    }
}
/// The same for the others that people meet often. Goblins and zombies live in groups, so one of
/// them may be easier, and a crab is small.
#[test]
fn nobody_beats_the_common_ones_by_walking_off() {
    for (kind, most) in [
        (Beast::Spider, 0.05),
        (Beast::Imp, 0.05),
        (Beast::Bear, 0.05),
        (Beast::Crocodile, 0.05),
        (Beast::Goblin, 0.2),
        (Beast::Zombie, 0.2),
        (Beast::Scorpion, 0.05),
        (Beast::Ghost, 0.05),
        (Beast::Vampire, 0.05),
        (Beast::Werewolf, 0.05),
        (Beast::Crab, 0.2),
        (Beast::Bull, 0.05),
        (Beast::Unicorn, 0.05),
    ] {
        let name = kind.name();
        for plan in [Plan::Beam, Plan::Weave] {
            let free = share(&duels(kind, plan, 0..40, None), |d| d.won && d.hurt == 0.);
            assert!(free <= most, "{name}: {plan:?} wins {free} unhurt");
        }
        let won = share(&duels(kind, Plan::Dodge, 0..40, None), |d| d.won);
        assert!(won >= 0.95, "{name}: a dodger wins only {won}");
    }
}
/// Pulled along by somebody who keeps shooting, a mob follows for a while. Then it runs home, faster
/// than it strolls, and gets well.
#[test]
fn a_pull_has_an_end() {
    for (kind, far, run) in [
        (Beast::Skeleton, 24., 6.2),
        (Beast::Wolf, 40., 9.),
        (Beast::Ogre, 32., 2.9),
    ] {
        let name = kind.name();
        let way = Vec2::from_angle(0.6);
        let home = *FIELD - way * 24.;
        let me = Entrant::named("fighter@25", 1).unwrap();
        let part = |at, dir, kit, skills| Part {
            name: "One".into(),
            at,
            dir,
            human: 0,
            kit,
            runes: 5000,
            skills,
        };
        let mut s = Server::open_to(
            &[
                part(home + way * 7., -way, me.kit, me.skills),
                part(home, way, vec![], Default::default()),
            ],
            2,
        );
        // Nobody dies on the way.
        let text = include_str!("../assets/balance.txt");
        let lines = text.lines().map(|line| {
            let c: Vec<_> = line.split('|').map(str::trim).collect();
            match c[..] {
                ["percent more health at the top level", _] => format!("{} | 90000", c[0]),
                [k, health, m]
                    if k.eq_ignore_ascii_case(kind.name()) && health.parse::<f32>().is_ok() =>
                {
                    format!("{k} | {} | {m}", health.parse::<f32>().unwrap() * 40.)
                }
                _ => line.to_owned(),
            }
        });
        let tough = Balance::read(&lines.collect::<Vec<_>>().join("\n")).unwrap();
        let (actors, play) = s.stage();
        play.balance = Numbers::from(tough);
        actors[0].hp = 9000.;
        s.loose(kind, &[1]);
        let whole = s.snapshot().actors[1].hp;
        let (mut most, mut gave_up, mut back): (f32, Option<u32>, Option<u32>) = (0., None, None);
        let (mut near, mut still, mut stands) = (home, 0, 0);
        let (mut hp, mut hits) = (whole, 0.);
        for tick in 0..(100. / DT) as u32 {
            let mob = s.snapshot().actors[1];
            let gone = mob.at.distance(home);
            most = most.max(gone);
            let f = &s.snapshot().play.as_ref().unwrap().fighters[1];
            let b = f.beast.as_ref().unwrap();
            let strikes = !b.free() || f.gesture.action.is_some();
            if b.doing == Doing::Fleeing && gave_up.is_none() && gone > far * 0.6 {
                gave_up = Some(tick);
            }
            assert!(s.snapshot().actors[0].hp > 0.);
            if gave_up.is_some() && gone < 9. {
                back = Some(tick);
                assert!(
                    mob.hp > whole * 0.9,
                    "{name} came home with {} of {whole}",
                    mob.hp
                );
                break;
            }
            // Under fire it gets on, or it is at somebody's throat.
            let foe = s.snapshot().actors[0].at;
            (near, still) = if mob.at.distance(near) > 1. || foe.distance(mob.at) < 3.5 || strikes {
                (mob.at, 0)
            } else {
                (near, still + 1)
            };
            stands = stands.max(still);
            hits += f32::from(u8::from(mob.hp < hp));
            hp = mob.hp;
            s.play_step([Pad {
                aim: mob.at,
                ground: mob.at,
                movement: if gave_up.is_none() && foe.distance(mob.at) < 7. {
                    way
                } else {
                    Vec2::ZERO
                },
                power: 1,
                action: Some(Action::Cast(Spell::Beam)),
                ..Pad::default()
            }]);
        }
        println!(
            "{name}: hit in {hits} ticks, {most:.0} m from home, gave up {gave_up:?}, back {back:?}, stood {stands}"
        );
        assert!(hits > 60., "{name} was hardly shot at");
        assert!(most > far + 4., "{name} lets a shooter go after {most} m");
        assert!(most < far + 21., "{name} was pulled {most} m from home");
        let (left, back) = (gave_up.expect(name), back.expect(name));
        let pace = most / ((back - left) as f32 * DT);
        assert!(pace > 0.6 * run, "{name} strolled home at {pace} m/s");
        assert!(stands < 240, "{name} stood under fire for {stands} ticks");
    }
}
