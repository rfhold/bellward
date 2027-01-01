//! Do mobs hit whoever only walks aside? Scripted players stand before one mob on open ground,
//! and every blow that it begins is counted.
//!
//! The table: `cargo test --release --test mob_aim -- --ignored --nocapture`, with `SEEDS=20` for
//! more fights, `KINDS=wolf,bear` for some kinds, `PLANS=Circle,Roll` for some players and `MOVES=1`
//! for a line for each move.
use bellward_effects::{
    bots::{Dice, arena::Entrant},
    sim::{
        Action, Beast, Body, DT, Pad, Part, Server, Spell, WORLD,
        ails::Ail,
        beasts::{Clip, Doing, Temper, Way, What},
    },
    terrain::TERRAIN,
};
use glam::{Vec2, vec2};
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Plan {
    Stand,
    /// Walks round the mob all the time.
    Circle,
    /// Farther off, always the same way round, and keeps that distance when it comes.
    Wide,
    /// The same as the first with a beam on it, which slows the steps.
    Casting,
    /// Walks to one side from the moment a blow begins.
    Sidestep,
    /// Sprints to one side from the moment a blow begins.
    Sprint,
    /// The same two, but straight on and not round the mob.
    Aside,
    Bolt,
    /// Rolls to one side just before a blow or a shot meets it.
    Roll,
}
const PLANS: [Plan; 9] = [
    Plan::Stand,
    Plan::Circle,
    Plan::Wide,
    Plan::Casting,
    Plan::Sidestep,
    Plan::Sprint,
    Plan::Aside,
    Plan::Bolt,
    Plan::Roll,
];
/// Radius of the open ground.
const OPEN: f32 = 45.;
/// Seconds of one fight, and seconds that a shot may fly after its clip.
const LONG: f32 = 40.;
const FLIES: f32 = 1.2;
const TOUGH: f32 = 1e5;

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

#[derive(Clone, Copy, Default, Debug)]
struct Count {
    blows: u32,
    hits: u32,
    /// Of the misses: the foe stood out of the front, and beyond the reach.
    aside: u32,
    beyond: u32,
    /// Sum of the degrees between front and foe as the blows land.
    off: f32,
    /// Sum of the metres that were missing to those beyond.
    short: f32,
}
impl Count {
    fn add(&mut self, o: Count) {
        self.blows += o.blows;
        self.hits += o.hits;
        self.aside += o.aside;
        self.beyond += o.beyond;
        self.off += o.off;
        self.short += o.short;
    }
    fn share(&self) -> f32 {
        self.hits as f32 / self.blows.max(1) as f32
    }
}
struct Going {
    name: &'static str,
    began: u32,
    ends: u32,
    /// Ticks at which it lands.
    lands: Vec<u32>,
    hit: bool,
    aside: bool,
    beyond: bool,
    off: f32,
    short: f32,
    /// Range, cosine and side of a blow that lands around the body.
    rule: Option<(f32, f32, f32)>,
}
type Tally = BTreeMap<&'static str, Count>;

fn close(out: &mut Tally, g: Going) {
    out.entry(g.name).or_default().add(Count {
        blows: 1,
        hits: g.hit.into(),
        aside: (!g.hit && g.aside).into(),
        beyond: (!g.hit && !g.aside && g.beyond).into(),
        off: g.off,
        short: if !g.hit && !g.aside && g.beyond {
            g.short
        } else {
            0.
        },
    });
}

/// Every blow of one mob against one player who cannot be worn down.
fn bout(kind: Beast, plan: Plan, seed: u32) -> Tally {
    let mut dice = Dice::new(seed * 31 + 7);
    let me = Entrant::named("fighter@50", 0).unwrap();
    let mut way = Vec2::from_angle(dice.roll() * std::f32::consts::TAU);
    // What a skeleton holds depends on the place.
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
    let part = |at, dir, kit, skills| Part {
        name: "One".into(),
        at,
        dir,
        human: 0,
        kit,
        runes: 5000,
        skills,
    };
    let start = [home + way * 7., home];
    let mut s = Server::open_to(
        &[
            part(start[0], -way, me.kit, me.skills),
            part(start[1], way, vec![], Default::default()),
        ],
        2,
    );
    s.loose(kind, &[1]);
    let (actors, _) = s.stage();
    // Nothing wears this player down.
    actors[0].hp = TOUGH;
    // A tree would take the blow for whoever stands behind it.
    for a in actors.iter_mut().skip(2) {
        if a.at.distance(home) < OPEN && matches!(a.kind, Body::Post) {
            a.hp = 0.;
        }
    }
    let whole = s.snapshot().actors[1].hp;
    // Some show their last moves only when they are hurt.
    let shows = match kind.row().temper {
        Temper::Fierce(f) if !f.later[0].is_empty() => [1., 0.6, 0.3][seed as usize % 3],
        _ => 1.,
    };
    let thick = kind.model().radius;
    let wide = if plan == Plan::Wide { 1.5 } else { 0. };
    let ring = 1.5 + dice.roll() * 1.5 + (thick - 0.4).max(0.) + wide;
    let mut side = if dice.roll() < 0.5 { 1. } else { -1. };
    let mut out = Tally::new();
    let mut going: Option<Going> = None;
    let mut early = 0.16;
    let mut before = (None, f32::MAX);
    let mut arrows = 0;
    let mut straight = Vec2::X;
    let mut ailed = Ail::ALL.map(|_| 0);
    for tick in 0..(LONG / DT) as u32 {
        let state = s.snapshot();
        let (p, q) = (state.actors[0], state.actors[1]);
        let play = state.play.as_ref().unwrap();
        let f = &play.fighters[1];
        let Some(b) = f.beast.as_ref() else { break };
        let to = q.at - p.at;
        let (far, ahead) = (to.length(), to.normalize_or(Vec2::X));
        if tick % 60 == 0 && std::env::var("TRACE").is_ok() {
            println!(
                "{tick} far {far:.1} {:?} hp {} {} at {} act {:?}",
                b.doing,
                p.hp,
                q.hp,
                q.at,
                b.act.map(|a| a.clip)
            );
        }
        // One that is broken off is none.
        let mut closed = false;
        // A new blow, by its clip or by the weapon in its hands.
        let moves = &play.balance.animal(kind).moves;
        let now = b.act.and_then(|a| Some((a, a.number?)));
        let sword = f.gesture.action == Some(Action::Sword) && f.gesture.release == 0;
        let (key, time) = match now {
            Some((a, n)) => (Some(n), a.time),
            None if sword => (Some(usize::MAX), f.gesture.age as f32 * DT),
            None => (None, f32::MAX),
        };
        // The run of a bull goes on from its start.
        let on = now.is_some_and(|(a, _)| kind == Beast::Bull && a.clip == Clip::Charge);
        if on && let Some(g) = &mut going {
            g.ends = tick + 12;
        }
        if key.is_some() && !on && (key != before.0 || time < before.1) {
            let row = kind.row().moves;
            let found = match (now, sword) {
                (Some((a, n)), _) => {
                    // What it does with somebody whom it holds already is no blow, nor is healing.
                    let none = matches!(row[n].what, What::Roll) || a.clip == Clip::Heal;
                    let harms = moves[n].damage > 0. && !none
                        || matches!(row[n].what, What::Web | What::Spit);
                    let model = kind.model();
                    let hits: Vec<u32> = (model.hits(a.clip).iter())
                        .map(|h| tick + ((h - a.time) / DT).round().max(0.) as u32)
                        .collect();
                    let shot = match row[n].what {
                        What::Blow(_) => 0.1,
                        _ => FLIES,
                    };
                    let len = ((model.length(a.clip) - a.time + shot) / DT) as u32;
                    let rule = match row[n].what {
                        What::Blow(w) => {
                            let tip = model.tip(a.clip);
                            let (past, side) = match w.way {
                                Way::Front => (tip.unwrap_or(model.reach[1]), 1.),
                                Way::Rear => (tip.unwrap_or(-model.reach[0]), -1.),
                                Way::Round => (0., 1.),
                            };
                            Some((past + w.reach, w.cos, side))
                        }
                        // The strikes of a boss have no flight, and rules that only the game knows.
                        What::Boss(_) => Some((f32::MAX, -2., 1.)),
                        _ => None,
                    };
                    harms.then_some((row[n].name, hits, len, rule))
                }
                _ => Some(("sword", vec![tick + 13 - f.gesture.age.min(13)], 30, None)),
            };
            if let Some((name, lands, len, rule)) = found {
                if let Some(g) = going.take() {
                    close(&mut out, g);
                    closed = true;
                }
                let other = if dice.roll() < 0.5 { 1. } else { -1. };
                side = if plan == Plan::Wide { side } else { other };
                let ends = tick + len;
                going = Some(Going {
                    name,
                    began: tick,
                    ends,
                    lands,
                    hit: false,
                    aside: false,
                    beyond: false,
                    off: 0.,
                    short: 0.,
                    rule,
                });
            }
        }
        before = (key, time);
        // People loose arrows without a clip.
        let flying = play
            .arrows
            .iter()
            .filter(|a| a.owner == 1 && a.age < 2 && a.rest.is_none());
        let flying = flying.count();
        if flying > 0 && arrows == 0 && going.as_ref().is_none_or(|g| g.name != "bow") {
            if let Some(g) = going.take() {
                close(&mut out, g);
            }
            side = if dice.roll() < 0.5 { 1. } else { -1. };
            going = Some(Going {
                name: "bow",
                began: tick,
                ends: tick + (FLIES / DT) as u32,
                lands: vec![],
                hit: false,
                aside: false,
                beyond: true,
                off: 0.,
                short: 0.,
                rule: None,
            });
        }
        arrows = flying;
        going = going.filter(|g| key.is_some() || g.lands.first().is_none_or(|t| tick >= *t));
        if going.as_ref().is_some_and(|g| tick > g.ends) {
            close(&mut out, going.take().unwrap());
            closed = true;
        }
        // How it stands to its foe as it lands.
        if let Some(g) = &mut going
            && g.lands.first() == Some(&tick)
        {
            let way = -to;
            g.off = way.angle_to(q.dir).abs().to_degrees();
            g.aside = g.off > 60.;
            if let Some((range, cos, side)) = g.rule {
                g.aside = way.normalize_or(q.dir).dot(q.dir * side) <= cos;
                g.short = (far - range - p.radius() * 0.62).max(0.);
            }
            g.beyond = !g.aside;
        }
        // What the player does.
        let mut pad = Pad {
            aim: q.at,
            ground: q.at,
            power: 1,
            ..Pad::default()
        };
        let round = ahead.perp() * side;
        let near = (far - ring).clamp(-1., 1.);
        let strikes = going.as_ref().is_some_and(|g| tick < g.ends);
        if !strikes || going.as_ref().is_some_and(|g| tick == g.began) {
            straight = round;
        }
        let walks = match plan {
            Plan::Circle | Plan::Wide | Plan::Casting => round + ahead * near * 0.7,
            Plan::Sidestep | Plan::Sprint if strikes => round,
            Plan::Aside | Plan::Bolt if strikes => straight,
            _ if far > ring + 0.5 => ahead * near,
            _ => Vec2::ZERO,
        };
        pad.movement = walks.clamp_length_max(1.);
        pad.sprint = matches!(plan, Plan::Sprint | Plan::Bolt) && strikes;
        // Some fight only whoever hurts them.
        let quiet = b.doing != Doing::Fighting && b.act.is_none() && tick % 40 < 20;
        if plan == Plan::Casting || quiet {
            pad.action = Some(Action::Cast(Spell::Beam));
        }
        if plan == Plan::Roll {
            // A shot needs its flight too, from the mouth to the skin.
            let lands = going.as_ref().and_then(|g| {
                let next = g.lands.iter().find(|t| **t > tick)?;
                let flight = if g.rule.is_some() {
                    0.
                } else {
                    (far - kind.model().reach[1] - 1.5).max(0.) / 14.
                };
                Some((next - tick) as f32 * DT + flight)
            });
            let flies = |at: Vec2, way: Vec2, speed: f32| {
                let off = p.at - at;
                let along = off.dot(way);
                (along > 0. && off.perp_dot(way).abs() < 1.2).then(|| along / speed)
            };
            use glam::Vec3Swizzles;
            let arrow = (play.arrows.iter())
                .filter(|a| a.owner == 1 && a.rest.is_none() && !a.spent)
                .find_map(|a| {
                    let v = a.velocity.xz();
                    flies(a.at.xz(), v.normalize_or(Vec2::X), v.length().max(1.))
                });
            let stone = play.missiles.iter().find_map(|m| flies(m.at, m.way, 14.));
            let web = (play.webs.iter().filter(|w| w.left > 0. && w.owner == 1))
                .find_map(|w| flies(w.at + w.way * 0.6, w.way, 14.));
            let runs = on.then(|| flies(q.at + q.dir * 1.8, q.dir, 8.)).flatten();
            let next = [lands, arrow, stone, web, runs]
                .into_iter()
                .flatten()
                .fold(f32::MAX, f32::min);
            if next < early && play.fighters[0].roll == 0 {
                (pad.roll, pad.movement) = (true, ahead.perp() * side);
                early = 0.16 + dice.spread() * 0.05;
            }
        }
        s.play_step([pad]);
        let now = s.snapshot();
        let play = now.play.as_ref().unwrap();
        let left = Ail::ALL
            .map(|a| play.fighters[0].ails.get(a))
            .map(|b| b.map_or(0, |b| b.left));
        let ails = left.iter().any(|t| *t > 0);
        // Not what an earlier shot left behind.
        let fresh = left.iter().zip(&ailed).any(|(new, old)| new > old);
        ailed = left;
        let touched = (play.touches.iter()).any(|t| t.id == 0 && t.by == 1 && t.amount > 0.);
        if let Some(g) = &mut going
            && tick > g.began
        {
            g.hit |= touched || fresh;
        }
        // Each look at the stage moves the clock on by a tick, and mobs think by the clock: so this
        // happens between two blows only, or when it has to.
        let (a, q) = (&play.fighters[0], now.actors[1]);
        let weak = q.hp < whole * shows * 0.5;
        let tired = a.stamina < 50. || play.fighters[1].stamina < 40.;
        let far = q.at.distance(home) > 8.;
        let calm = closed || going.is_none() && key.is_none() && tick % 30 == 0;
        if weak || calm && (tired || far || ails || q.hp > whole * shows + 1.) {
            let (actors, play) = s.stage();
            actors[1].hp = whole * shows;
            (play.fighters[0].stamina, play.fighters[1].stamina) = (100., 100.);
            play.fighters[0].ails = Default::default();
            // Back to its home, so that nothing calls it there.
            if far && going.is_none() {
                let off = home - actors[1].at;
                for a in actors.iter_mut().take(2) {
                    a.at += off;
                }
            }
        }
    }
    if let Some(g) = going {
        close(&mut out, g);
    }
    out
}

fn from_env<T: Copy>(name: &str, all: &[T], find: impl Fn(&str, &T) -> bool) -> Vec<T> {
    match std::env::var(name) {
        Ok(list) => (list.split(','))
            .map(|n| *all.iter().find(|x| find(n, x)).expect("a known name"))
            .collect(),
        Err(_) => all.to_vec(),
    }
}

/// Whoever walks is hit, whoever rolls in time is not, and a sprint helps more than a walk.
#[test]
fn walking_aside_is_no_dodge() {
    for kind in [Beast::Wolf, Beast::Skeleton, Beast::Ogre] {
        let share = |plan: Plan| {
            let mut sum = Count::default();
            for seed in 0..6 {
                bout(kind, plan, seed).values().for_each(|c| sum.add(*c));
            }
            println!("{} {plan:?}: {} of {}", kind.name(), sum.hits, sum.blows);
            assert!(sum.blows > 20, "{} hardly strikes at {plan:?}", kind.name());
            sum.share()
        };
        let walks = [Plan::Circle, Plan::Wide, Plan::Casting, Plan::Sidestep].map(|plan| {
            let hit = share(plan);
            assert!(hit >= 0.85, "{} hits {plan:?} with {hit}", kind.name());
            hit
        });
        let rolls = share(Plan::Roll);
        assert!(rolls <= 0.15, "{} hits a roll with {rolls}", kind.name());
        let sprints = share(Plan::Sprint);
        assert!(
            sprints < walks[3] - 0.15,
            "{} hits a sprint with {sprints}",
            kind.name()
        );
    }
}
/// The same for the others that people meet often. A burst reaches all round, so a sprint is no way
/// out for everybody.
#[test]
fn no_common_mob_misses_a_walker() {
    for kind in [
        Beast::Spider,
        Beast::Goblin,
        Beast::Imp,
        Beast::Bear,
        Beast::Crocodile,
        Beast::Zombie,
        Beast::Scorpion,
        Beast::Ghost,
        Beast::Vampire,
        Beast::Werewolf,
        Beast::Crab,
        Beast::Bull,
        Beast::Unicorn,
    ] {
        for plan in [Plan::Circle, Plan::Casting, Plan::Sidestep, Plan::Roll] {
            let mut sum = Count::default();
            for seed in 0..6 {
                bout(kind, plan, seed).values().for_each(|c| sum.add(*c));
            }
            let (name, hit) = (kind.name(), sum.share());
            println!("{name} {plan:?}: {} of {}", sum.hits, sum.blows);
            assert!(sum.blows > 10, "{name} hardly strikes at {plan:?}");
            match plan {
                Plan::Roll => assert!(hit <= 0.15, "{name} hits a roll with {hit}"),
                _ => assert!(hit >= 0.85, "{name} hits {plan:?} with {hit}"),
            }
        }
    }
}
#[test]
#[ignore = "a table"]
fn table() {
    let seeds = std::env::var("SEEDS").map_or(10, |n| n.parse().unwrap());
    let kinds = from_env("KINDS", Beast::ALL, |n, k| k.name() == n);
    let plans = from_env("PLANS", &PLANS, |n, p| format!("{p:?}") == n);
    let moves = std::env::var("MOVES").is_ok();
    println!(
        "kind | player | move | blows | hit | missed aside | missed else | degrees off | metres short"
    );
    for kind in kinds {
        for &plan in &plans {
            let mut all = Tally::new();
            for seed in 0..seeds {
                for (name, c) in bout(kind, plan, seed) {
                    all.entry(name).or_default().add(c);
                }
            }
            let mut sum = Count::default();
            all.values().for_each(|c| sum.add(*c));
            let line = |name: &str, c: &Count| {
                let n = c.blows.max(1) as f32;
                println!(
                    "{} | {plan:?} | {name} | {} | {:.0}% | {:.0}% | {:.0}% | {:.0} | {:.2}",
                    kind.name(),
                    c.blows,
                    c.share() * 100.,
                    c.aside as f32 / n * 100.,
                    c.beyond as f32 / n * 100.,
                    c.off / n,
                    c.short / c.beyond.max(1) as f32
                );
            };
            if sum.blows > 0 {
                line("all", &sum);
                if moves {
                    all.iter().for_each(|(name, c)| line(name, c));
                }
            }
        }
    }
}
