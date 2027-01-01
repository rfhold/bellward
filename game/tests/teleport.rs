//! The teleport tablets in the real world: where they lead, who may cast, what ends a cast, who
//! comes along, and where they all stand then.
mod fixed;

use bellward_effects::{
    Frame,
    build::{STOREY, TOWN},
    sim::{
        Action, Actor, BENCHES, Body, Cue, CueKind, DT, Effect, Event, Fighter, Kind, Make, Pad,
        Part, Refusal, Server, Skill, Snapshot, Spell, Spot, Station, WORLD, foot,
        items::{self, Pick, Thing},
        land::depth_at,
        start::START,
        teleport::{CIRCLES, INSIDE, Why, rings},
    },
    terrain::TERRAIN,
};
use glam::{Vec2, Vec3Swizzles, vec2, vec3};

/// Three seconds, as in `tests/data/balance.txt`.
const CAST: u32 = 180;
const ALL: u32 = u32::MAX;

fn person(at: Vec2, kit: &[&'static str], runes: u16) -> Part {
    Part {
        name: String::new(),
        at,
        dir: Vec2::Y,
        human: 0,
        kit: kit.to_vec(),
        runes,
        skills: Default::default(),
    }
}
/// Somebody who only stands there.
fn mate(at: Vec2) -> Part {
    person(at, &[], 0)
}
struct Scene {
    s: Server,
    people: usize,
}
impl Scene {
    /// These people know every circle, and nobody is in a party.
    fn new(people: &[Part]) -> Self {
        fixed::numbers();
        let mut s = Server::river(people);
        for f in &mut s.stage().1.fighters[..people.len()] {
            f.circles = ALL;
        }
        Self {
            s,
            people: people.len(),
        }
    }
    /// One who travels from here with this tablet and enough runes for a party.
    fn alone(at: Vec2, to: usize) -> Self {
        Self::new(&[person(at, &[tablet(to)], 7)])
    }
    fn band(mut self, party: &[u32]) -> Self {
        let fighters = &mut self.s.stage().1.fighters;
        fighters
            .iter_mut()
            .zip(party)
            .for_each(|(f, n)| f.party = *n);
        self
    }
    fn p(&self, id: usize) -> &Actor {
        &self.s.snapshot().actors[id]
    }
    fn f(&self, id: usize) -> &Fighter {
        &self.s.snapshot().play.as_ref().unwrap().fighters[id]
    }
    fn change(&mut self, id: usize, change: impl FnOnce(&mut Actor, &mut Fighter)) {
        let (actors, play) = self.s.stage();
        change(&mut actors[id], &mut play.fighters[id]);
    }
    fn lift(&mut self, id: usize, at: Vec2, lift: f32) {
        self.change(id, |p, _| {
            (p.at, p.lift) = (at, WORLD.stand(at, lift));
        });
    }
    fn still(&self, id: usize) -> Pad {
        let p = self.p(id);
        Pad {
            aim: p.at + p.dir * 10.,
            ground: p.at + p.dir * 3.,
            ..Default::default()
        }
    }
    /// One tick. Whoever has no pad here stands still.
    fn tick(&mut self, pads: &[(usize, Pad)]) {
        let mut all: Vec<_> = (0..self.people).map(|i| self.still(i)).collect();
        for (id, pad) in pads {
            let still = all[*id];
            all[*id] = Pad {
                aim: if pad.aim == Vec2::ZERO {
                    still.aim
                } else {
                    pad.aim
                },
                ground: if pad.ground == Vec2::ZERO {
                    still.ground
                } else {
                    pad.ground
                },
                ..*pad
            };
        }
        self.s.play_step(all);
    }
    fn wait(&mut self, ticks: u32) {
        (0..ticks).for_each(|_| self.tick(&[]));
    }
    fn cast(&mut self, id: usize, to: usize, party: bool) {
        self.tick(&[(id, wish(to, party))]);
    }
    /// What the rule told about teleports in this tick.
    fn told(&self, id: usize) -> Vec<Event> {
        let ours = |e: &&Event| {
            matches!(
                e,
                Event::Refused(Refusal::Teleport(..))
                    | Event::NewCircle(_)
                    | Event::TeleportBroke(..)
                    | Event::Teleported { .. }
            )
        };
        self.f(id).events.iter().filter(ours).copied().collect()
    }
    fn runes(&self, id: usize) -> [u16; 7] {
        self.f(id).gear.runes()
    }
    fn holds(&self, id: usize, to: usize) -> bool {
        self.f(id).gear.count(CIRCLES[to].tablet) == 1
    }
    /// In the circle, with room, and upright.
    fn arrived(&self, id: usize, to: usize) -> bool {
        let p = self.p(id);
        p.at.distance(CIRCLES[to].at) < INSIDE && self.stands(id)
    }
    /// Is this a place to stand, with nothing and nobody in it?
    fn stands(&self, id: usize) -> bool {
        let p = self.p(id);
        let play = self.s.snapshot().play.as_ref().unwrap();
        let free = |(j, b): (usize, &Actor)| {
            j == id
                || b.kind == Body::Gone
                || b.hp <= 0.
                || (b.lift - p.lift).abs() > 1.4
                || b.at.distance(p.at) > b.radius() + p.radius() - 0.01
        };
        WORLD.room(p.at, p.lift)
            && (WORLD.stand(p.at, p.lift) - p.lift).abs() < 0.01
            && depth_at(p.at, p.lift) == 0.
            && foot::walkable(p.at)
            && play.fighters[id].doll.is_none()
            && self.s.snapshot().actors.iter().enumerate().all(free)
    }
}
fn tablet(to: usize) -> &'static str {
    items::ITEMS[usize::from(CIRCLES[to].tablet)].id
}
fn wish(to: usize, party: bool) -> Pad {
    let tablet = CIRCLES[to].tablet;
    Pad {
        pick: Some(Pick::Travel { tablet, party }),
        ..Default::default()
    }
}
fn act(action: Action) -> Pad {
    Pad {
        action: Some(action),
        power: 1,
        ..Default::default()
    }
}
fn arrival(to: usize) -> Vec<Event> {
    vec![Event::Teleported { to, by: None }]
}
/// A place on a floor of a building, as far in as there is one.
fn upstairs(label: &str, storey: usize) -> (Vec2, f32) {
    let b = TOWN.iter().find(|b| b.label == label).unwrap();
    let lift = storey as f32 * STOREY;
    let spot = (0..4000)
        .map(|i| b.middle() + Vec2::from_angle(i as f32 * 2.4) * (0.15 * (i as f32).sqrt()))
        .find(|p| {
            b.inside(*p, storey)
                && (WORLD.stand(*p, lift) - lift).abs() < 0.1
                && WORLD.room(*p, lift)
        });
    (spot.unwrap(), lift)
}
/// Open flat ground with nothing near, where a whole party has room.
fn field() -> Vec2 {
    let trees = &bellward_effects::sim::start::GROWN;
    foot::nearest(vec2(5., 40.), |p| {
        let near = |r: f32| (0..24).map(move |i| p + Vec2::from_angle(i as f32 * 0.2618) * r);
        trees.iter().all(|t| t.0.distance(p) > 8.)
            && near(3.)
                .chain(near(6.))
                .all(|q| foot::walkable(q) && WORLD.stand(q, 0.) == 0.)
            && rings().iter().all(|c| c.at.distance(p) > 20.)
    })
    .unwrap()
    .0
}

#[test]
#[cfg(feature = "minds")]
fn desert_discovery_pack_and_harvest_survive_a_save() {
    use bellward_effects::{link::moment::Moment, sim::Sort};

    fixed::numbers();
    let to = bellward_effects::sim::teleport::named("Desert").unwrap();
    let mut ash = person(START, &[], 0);
    ash.name = "Ash".into();
    let mut s = Server::river(std::slice::from_ref(&ash));
    let (actors, play) = s.stage();
    for id in ["S08", "Z44", "Z45"] {
        play.fighters[0]
            .gear
            .stow(Thing::new(items::index(id).unwrap()))
            .unwrap();
    }
    assert_eq!(play.can_travel(0, &actors[0], to, false), Err(Why::Unknown));
    actors[0].at = CIRCLES[to].at;
    s.play_step([Pad::default()]);
    let (actors, play) = s.stage();
    assert!(play.fighters[0].knows(to));
    actors[0].at = START;
    for (sort, done, gone) in [(Sort::DatePalm, 0., Some(73)), (Sort::Cactus, 0.25, None)] {
        let p = play.plants.iter_mut().find(|p| p.sort == sort).unwrap();
        (p.done, p.gone) = (done, gone);
    }
    let save = Moment::of(s.snapshot(), &Default::default(), &Default::default());
    let bytes = serde_json::to_vec(&save).unwrap();
    let loaded: Moment = serde_json::from_slice(&bytes).unwrap();
    let (mut s, _, _, _) = loaded.wake(vec![ash], 1);
    let (actors, play) = s.stage();
    assert_eq!(
        play.can_travel(0, &actors[0], to, false),
        Err(Why::Runes(1))
    );
    for id in ["S08", "Z44", "Z45"] {
        assert_eq!(play.fighters[0].gear.count(items::index(id).unwrap()), 1);
    }
    for (sort, done, gone) in [(Sort::DatePalm, 0., Some(73)), (Sort::Cactus, 0.25, None)] {
        let p = play.plants.iter().find(|p| p.sort == sort).unwrap();
        assert_eq!((p.done, p.gone), (done, gone));
    }
}

#[test]
fn each_tablet_brings_its_owner_into_its_circle() {
    let from = [
        (START, 0.),
        upstairs("guildhall", 1),
        upstairs("castle", 2),
        upstairs("beacon", 4),
        (CIRCLES[1].at, 0.05),
        (CIRCLES[3].at + vec2(1.6, 0.4), 0.05),
    ];
    for to in 0..rings().len() {
        for (at, lift) in from {
            let mut w = Scene::new(&[person(at, &[tablet(to)], 1)]);
            w.lift(0, at, lift);
            let runes = w.runes(0);
            w.cast(0, to, false);
            assert_eq!(w.told(0), []);
            for i in 1..CAST {
                assert_eq!(w.p(0).at, at);
                let share = w.f(0).travel.unwrap().done();
                assert!((share - i as f32 / CAST as f32).abs() < 1e-4, "{share}");
                w.tick(&[]);
                assert_eq!(w.told(0), []);
            }
            assert_eq!(w.f(0).travel.unwrap().done(), 1.);
            assert_eq!(w.runes(0), runes, "paid before the way");
            w.tick(&[]);
            assert_eq!(w.told(0), arrival(to));
            assert_eq!((w.p(0).at, w.p(0).lift), (CIRCLES[to].at, 0.05));
            assert!(w.arrived(0, to) && w.f(0).travel.is_none());
            // One Arcane and one Wind rune, and the tablet stays.
            assert_eq!(w.runes(0), [0, 1, 1, 1, 1, 0, 1]);
            assert!(w.holds(0, to));
            w.tick(&[]);
            assert_eq!(w.told(0), []);
            assert_eq!(w.p(0).at, CIRCLES[to].at);
        }
    }
}

#[test]
fn a_tablet_says_why_it_does_nothing() {
    type Change = fn(&mut Scene);
    let river = (0..40_000)
        .map(|i| vec2((i % 200) as f32, (i / 200) as f32) - vec2(80., 60.))
        .find(|p| (0.4..0.9).contains(&TERRAIN.depth(*p)) && WORLD.room(*p, 0.))
        .unwrap();
    let ways: [(Why, bool, Change); 13] = [
        (Why::Unknown, false, |w| w.change(0, |_, f| f.circles = !1)),
        (Why::Tablet, false, |w| {
            w.change(0, |_, f| {
                f.gear.pack.retain(|t| t.item != CIRCLES[0].tablet)
            })
        }),
        (Why::Runes(1), false, |w| w.change(0, |_, f| bag(f)[0] = 0)),
        (Why::Runes(1), false, |w| w.change(0, |_, f| bag(f)[5] = 0)),
        (Why::Runes(7), true, |w| w.change(0, |_, f| bag(f)[0] = 6)),
        (Why::Runes(7), true, |w| w.change(0, |_, f| bag(f)[5] = 6)),
        (Why::Alone, true, |w| w.change(0, |_, f| f.party = 0)),
        (Why::Helpless, false, |w| w.change(0, |_, f| f.frozen = 1.)),
        (Why::Helpless, false, |w| w.change(0, |_, f| f.stagger = 30)),
        (Why::Helpless, false, |w| {
            w.s.shove(0, vec3(3., 2., 0.));
            w.wait(3);
            assert!(w.f(0).doll.is_some());
        }),
        // Getting up takes its time too.
        (Why::Helpless, false, |w| {
            w.s.shove(0, vec3(3., 2., 0.));
            while w.f(0).recovery == 0 {
                w.wait(1);
            }
        }),
        (Why::Dead, false, |w| {
            w.change(0, |p, _| p.hp = 0.);
            w.wait(2);
            assert!(w.f(0).ghost.is_some());
        }),
        // The ghost of somebody who left its body behind.
        (Why::Dead, false, |w| {
            w.change(0, |p, _| p.hp = 0.);
            w.wait(100);
            let hold = Pad {
                hold: true,
                ..Default::default()
            };
            (0..125).for_each(|_| w.tick(&[(0, hold)]));
            assert!(w.f(0).ghost.as_ref().is_some_and(|g| !g.bound));
        }),
    ];
    let check = |w: &mut Scene, why: Why, pad: Pad| {
        let (at, runes, goods) = (w.p(0).at, w.runes(0), w.f(0).gear.pack.len());
        w.tick(&[(0, pad)]);
        let refused = Event::Refused(Refusal::Teleport(0, why));
        assert_eq!(w.told(0), [refused], "{why:?}");
        assert!(w.f(0).travel.is_none(), "{why:?}");
        assert_eq!((w.runes(0), w.f(0).gear.pack.len()), (runes, goods));
        assert!(w.p(0).at.distance(at) < 0.3, "{why:?}");
    };
    for (why, party, change) in ways {
        let mut w = Scene::alone(START, 0).band(&[1]);
        change(&mut w);
        check(&mut w, why, wish(0, party));
        if why != Why::Dead {
            let s = w.s.snapshot();
            let play = s.play.as_ref().unwrap();
            assert_eq!(play.can_travel(0, &s.actors[0], 0, party), Err(why));
        }
        assert!(!why.words(0).is_empty());
    }
    let mut w = Scene::alone(river, 0);
    w.wait(60);
    assert!(w.f(0).depth > 0.1);
    check(&mut w, Why::Water, wish(0, false));

    let walks = Pad {
        movement: Vec2::X,
        ..wish(0, false)
    };
    check(&mut Scene::alone(START, 0), Why::Walking, walks);
    let rolls = Pad {
        roll: true,
        ..wish(0, false)
    };
    check(&mut Scene::alone(START, 0), Why::Walking, rolls);
    let strikes = Pad {
        action: Some(Action::Punch),
        ..wish(0, false)
    };
    check(&mut Scene::alone(START, 0), Why::Busy, strikes);
}
/// The runes in the bag of the pack.
fn bag(f: &mut Fighter) -> &mut [u16; 7] {
    let is_bag = |t: &&mut Thing| t.runes != [0; 7];
    &mut f.gear.pack.iter_mut().find(is_bag).unwrap().runes
}

/// Whatever a caster does or suffers ends the cast. It is told why, and nothing is spent.
#[test]
fn everything_else_ends_a_cast_and_costs_nothing() {
    // What the caster presses. Some of it takes effect a little later.
    let bench = BENCHES.iter().find(|b| b.level == 0).unwrap();
    let make = Make::Begin {
        item: items::index("S01").unwrap(),
        count: 1,
        at: bench.at.xz(),
    };
    let still = Pad::default();
    let presses = [
        (
            Why::Moved,
            Pad {
                movement: vec2(0., -1.),
                ..still
            },
        ),
        (
            Why::Moved,
            Pad {
                movement: vec2(0.05, 0.),
                ..still
            },
        ),
        (
            Why::Moved,
            Pad {
                roll: true,
                ..still
            },
        ),
        (
            Why::Moved,
            Pad {
                ring: Some(0),
                ground: START + vec2(2., 0.),
                ..still
            },
        ),
        (Why::Acted, act(Action::Cast(Spell::Orb))),
        (Why::Acted, act(Action::Cast(Spell::Shield))),
        (Why::Acted, act(Action::Punch)),
        (Why::Acted, act(Action::Block)),
        (
            Why::Acted,
            Pad {
                pickup: true,
                ..still
            },
        ),
        (
            Why::Acted,
            Pad {
                drop: true,
                ..still
            },
        ),
        (
            Why::Acted,
            Pad {
                quaff: true,
                ..still
            },
        ),
        (
            Why::Acted,
            Pad {
                own: Some(4),
                ..still
            },
        ),
        (
            Why::Acted,
            Pad {
                pick: Some(Pick::Drink(items::index("T01").unwrap())),
                ..still
            },
        ),
        (
            Why::Acted,
            Pad {
                work: Some(START),
                ..still
            },
        ),
        (
            Why::Acted,
            Pad {
                make: Some(make),
                ..still
            },
        ),
        (
            Why::Acted,
            Pad {
                make: Some(Make::Stop),
                ..still
            },
        ),
    ];
    // What befalls it: one tick with a second person who may do something.
    type Blow = fn(&mut Scene);
    let blows: [(&[Why], Blow); 7] = [
        (&[Why::Hit], |w| {
            w.tick(&[(1, act(Action::Cast(Spell::Orb)))])
        }),
        (&[Why::Hit], |w| w.tick(&[(1, act(Action::Punch))])),
        (&[Why::Hit], |w| {
            w.tick(&[(1, act(Action::Cast(Spell::Fire)))])
        }),
        (&[Why::Pushed], |w| {
            w.change(0, |p, _| p.velocity += vec2(1.4, 0.));
            w.wait(1);
        }),
        // It leaves the hand when the key comes up, and throws people over.
        (&[Why::Pushed, Why::Fell], |w| {
            let holds = w.s.snapshot().tick % 40 < 20;
            let push = holds.then_some(Action::Cast(Spell::Push));
            w.tick(&[(
                1,
                Pad {
                    action: push,
                    power: 1,
                    ..Default::default()
                },
            )]);
        }),
        (&[Why::Froze], |w| {
            w.change(0, |_, f| f.frozen = 1.);
            w.wait(1);
        }),
        (&[Why::Fell], |w| {
            w.s.shove(0, vec3(2., 2., 0.));
            w.wait(1);
        }),
    ];
    let start = |at: u32| {
        let me = person(START, &["P08", "T01", tablet(0)], 7);
        let mut other = mate(START + vec2(0., 1.1));
        other.dir = -Vec2::Y;
        let mut w = Scene::new(&[me, other]);
        w.s.endless(1, true);
        w.cast(0, 0, false);
        w.wait(at);
        assert!(w.f(0).travel.is_some());
        w
    };
    let check = |mut w: Scene, why: &[Why], what: &str| {
        // A tick before its end a cast breaks as well.
        assert!(w.f(0).travel.is_none(), "{what}");
        let broke = |e: &Event| matches!(e, Event::TeleportBroke(0, y) if why.contains(y));
        assert!(
            matches!(&w.told(0)[..], [e] if broke(e)),
            "{what}: {:?}",
            w.told(0)
        );
        assert_eq!(w.runes(0)[0], 7, "{what}");
        assert_eq!(w.runes(0)[5], 7, "{what}");
        let cues = &w.s.snapshot().play.as_ref().unwrap().cues;
        let ours = |c: &&Cue| matches!(c.kind, CueKind::TeleportBroke(0));
        assert_eq!(cues.iter().filter(ours).count(), 1, "{what}");
        for _ in 0..CAST + 5 {
            w.tick(&[]);
            assert_eq!(w.told(0), [], "{what}");
        }
        assert!(w.p(0).at.distance(START) < 8., "{what}");
        assert!(w.holds(0, 0));
    };
    for at in [0, 90, CAST - 1] {
        for (why, pad) in &presses {
            let mut w = start(at);
            // At the last moment the way comes first.
            if at == CAST - 1 {
                w.tick(&[(0, *pad)]);
                assert_eq!(w.told(0), arrival(0));
                continue;
            }
            w.tick(&[(0, *pad)]);
            check(w, &[*why], &format!("{pad:?}"));
        }
    }
    // A dash begins when the key comes up.
    let mut w = start(50);
    let sprint = Pad {
        sprint: true,
        ..still
    };
    (0..5).for_each(|_| w.tick(&[(0, sprint)]));
    assert!(w.f(0).travel.is_some());
    w.tick(&[]);
    check(w, &[Why::Moved], "dash");

    for (i, (why, blow)) in blows.iter().enumerate() {
        let mut w = start(60);
        let mut most = 100;
        while w.f(0).travel.is_some() && most > 0 {
            blow(&mut w);
            most -= 1;
        }
        check(w, why, &format!("blow {i}"));
    }
}

/// A wish that cannot be fulfilled leaves the cast alone, the same one goes on, another one begins
/// anew.
#[test]
fn a_new_wish_during_the_cast() {
    let kit = [tablet(0), tablet(1)];
    let mut w = Scene::new(&[person(START, &kit, 7)]);
    w.change(0, |_, f| f.circles = 0b111);
    w.cast(0, 0, false);
    w.wait(59);
    let age = |w: &Scene| w.f(0).travel.unwrap().age;
    assert_eq!(age(&w), 60);
    w.cast(0, 0, false);
    assert_eq!((age(&w), w.told(0)), (61, vec![]));
    // No tablet for that one, and no party.
    w.cast(0, 2, false);
    assert_eq!(age(&w), 62);
    assert_eq!(
        w.told(0),
        [Event::Refused(Refusal::Teleport(2, Why::Tablet))]
    );
    w.cast(0, 1, true);
    assert_eq!(age(&w), 63);
    assert_eq!(
        w.told(0),
        [Event::Refused(Refusal::Teleport(1, Why::Alone))]
    );
    w.cast(0, 1, false);
    assert_eq!(w.told(0), [Event::TeleportBroke(0, Why::Acted)]);
    assert_eq!(w.f(0).travel.map(|t| (t.to, t.age)), Some((1, 1)));
    w.wait(CAST);
    assert!(w.arrived(0, 1));
    assert_eq!(w.runes(0)[0], 6);
}

/// Three at hand travel along and pay nothing. Everybody else stays, however close.
#[test]
fn the_party_comes_along_and_nobody_else() {
    let o = field();
    let people = [
        person(o, &[tablet(2)], 7),
        mate(o + vec2(3.9, 0.)),
        mate(o + vec2(0., -0.9)),
        // Of the party, but too far or dead.
        mate(o + vec2(-4.2, 0.)),
        mate(o + vec2(0., 5.)),
        mate(o + vec2(-2., 1.)),
        // Of another party, and of none.
        mate(o + vec2(0.9, 0.)),
        mate(o + vec2(0., 0.9)),
    ];
    let mut w = Scene::new(&people).band(&[3, 3, 3, 3, 3, 3, 1, 0]);
    for i in 1..people.len() {
        w.change(i, |_, f| f.circles = 0);
    }
    w.change(5, |p, _| p.hp = 0.);
    w.wait(3);
    assert!(w.f(5).ghost.is_some());
    w.cast(0, 2, true);
    let play = |w: &Scene| w.s.snapshot().play.as_ref().unwrap().clone();
    assert_eq!(play(&w).company(0, &w.s.snapshot().actors), [1, 2]);
    w.wait(CAST - 1);
    let was: Vec<_> = (0..people.len()).map(|i| w.p(i).at).collect();
    w.wait(1);
    assert_eq!(w.told(0), arrival(2));
    assert!(w.arrived(0, 2));
    assert_eq!(w.runes(0), [0, 7, 7, 7, 7, 0, 7]);
    for i in [1, 2] {
        let taken = Event::Teleported { to: 2, by: Some(0) };
        assert!(w.told(i).contains(&taken) && w.arrived(i, 2), "{i}");
    }
    for (i, was) in was.iter().enumerate().skip(3) {
        assert_eq!(w.told(i), [], "{i}");
        assert!(w.p(i).at.distance(*was) < 0.1, "{i}");
    }
    // Who was taken along knows the circle now.
    assert!(w.f(1).knows(2) && w.f(2).knows(2) && !w.f(3).knows(2));
    // They come as they stood, but closer.
    assert!(w.p(1).at.x > w.p(0).at.x + 1. && w.p(2).at.y < w.p(0).at.y - 0.5);

    // Somebody who steps out in time stays, and who steps in at the end comes along.
    let mut w = Scene::new(&[
        person(o, &[tablet(2)], 7),
        mate(o + vec2(3., 0.)),
        mate(o + vec2(-6., 0.)),
    ])
    .band(&[1, 1, 1]);
    w.cast(0, 2, true);
    for _ in 1..=CAST {
        let go = |x: f32| Pad {
            movement: vec2(x, 0.),
            ..Default::default()
        };
        let far = w.p(1).at.x - o.x < 4.6;
        let near = w.p(2).at.x - o.x < -3.;
        w.tick(&[(1, go(f32::from(far))), (2, go(f32::from(near)))]);
    }
    assert!(w.arrived(0, 2) && w.arrived(2, 2));
    assert!(w.p(1).at.distance(o) < 6.);

    // Without the wish for a party the others stay.
    let mut w = Scene::new(&people[..3]).band(&[1, 1, 1]);
    w.cast(0, 2, false);
    w.wait(CAST);
    assert!(w.arrived(0, 2) && w.p(1).at.distance(o) < 5. && w.p(2).at.distance(o) < 2.);
}

#[test]
fn walls_and_storeys_part_a_party() {
    let inn = TOWN.iter().find(|b| b.label == "inn").unwrap();
    let spots: Vec<_> = (0..90_000)
        .map(|i| inn.middle() + (vec2((i % 300) as f32, (i / 300) as f32) - 150.) * 0.1)
        .filter(|p| WORLD.room(*p, 0.) && foot::walkable(*p))
        .collect();
    let mut pairs = 0;
    for p in spots.iter().filter(|p| inn.inside(**p, 0)).step_by(97) {
        let out = |q: &&Vec2| {
            !inn.inside(**q, 0)
                && (1. ..3.8).contains(&q.distance(*p))
                && !WORLD.clear(*p, **q, WORLD.stand(*p, 0.))
        };
        let Some(q) = spots.iter().find(out) else {
            continue;
        };
        pairs += 1;
        let mut w = Scene::new(&[person(*p, &[tablet(4)], 7), mate(*q)]).band(&[1, 1]);
        w.cast(0, 4, true);
        w.wait(CAST);
        assert!(w.arrived(0, 4));
        assert!(w.p(1).at.distance(*q) < 0.1, "{p} takes {q} through a wall");
    }
    assert!(pairs > 3, "{pairs}");

    // One stands above the other.
    let (at, lift) = upstairs("guildhall", 1);
    let below = (0..400)
        .map(|i| at + Vec2::from_angle(i as f32 * 2.4) * (0.15 * (i as f32).sqrt()))
        .find(|p| WORLD.room(*p, 0.) && WORLD.stand(*p, 0.) < 0.5)
        .unwrap();
    for up in [0, 1] {
        let mut w = Scene::new(&[person(at, &[tablet(4)], 7), mate(at)]).band(&[1, 1]);
        w.lift(up, at, lift);
        w.lift(1 - up, below, 0.);
        assert!(w.p(0).at.distance(w.p(1).at) < 3.);
        w.cast(0, 4, true);
        w.wait(CAST);
        assert!(w.arrived(0, 4) && w.p(1).at.distance(at) < 3.);
    }
    // Side by side on the upper floor they go together.
    let beside = (0..400)
        .map(|i| at + Vec2::from_angle(i as f32 * 2.4) * (0.15 * (i as f32).sqrt()))
        .find(|p| {
            p.distance(at) > 1.
                && WORLD.room(*p, lift)
                && (WORLD.stand(*p, lift) - lift).abs() < 0.1
                && WORLD.clear(at, *p, lift)
        })
        .unwrap();
    let mut w = Scene::new(&[person(at, &[tablet(4)], 7), mate(at)]).band(&[1, 1]);
    w.lift(0, at, lift);
    w.lift(1, beside, lift);
    w.cast(0, 4, true);
    w.wait(CAST);
    assert!(w.arrived(0, 4) && w.arrived(1, 4));
}

/// The stones of a circle are no walls to a party that stands round one.
#[test]
fn a_party_round_a_circle_stays_together() {
    for from in 0..rings().len() {
        let c = CIRCLES[from].at;
        for i in 0..24 {
            let at = c + Vec2::from_angle(i as f32 * 0.2618) * 3.9;
            if !WORLD.room(at, 0.) {
                continue;
            }
            let w = Scene::new(&[person(c, &[], 0), mate(at)]).band(&[1, 1]);
            let s = w.s.snapshot();
            assert_eq!(
                s.play.as_ref().unwrap().company(0, &s.actors),
                [1],
                "{from} {i}"
            );
        }
    }
}

/// Ten come at once. Nobody lands in a stone, in a tree or in somebody, whoever stands there
/// already. When the ring is full, they stand beside it.
#[test]
fn ten_arrive_at_once_on_free_places() {
    let o = field();
    for to in 0..rings().len() {
        let c = CIRCLES[to].at;
        for others in [0, 1, 6, 24] {
            let mut people = vec![person(o, &[tablet(to)], 7)];
            for i in 0..9 {
                let far = if i % 2 == 0 { 1.4 } else { 3.6 };
                people.push(mate(o + Vec2::from_angle(i as f32 * 0.698) * far));
            }
            // Strangers in the ring, the first in its middle and the second flat on the ground.
            let ring = (0..400)
                .map(|i| c + Vec2::from_angle(i as f32 * 2.4) * (0.12 * (i as f32).sqrt()))
                .filter(|p| p.distance(c) < 2.6);
            let mut taken: Vec<Vec2> = vec![];
            for p in ring {
                if taken.len() < others && taken.iter().all(|q| q.distance(p) > 0.82) {
                    taken.push(p);
                }
            }
            let strangers = taken.len();
            people.extend(taken.into_iter().map(mate));
            let mut w = Scene::new(&people).band(&[1; 10]);
            if strangers > 1 {
                w.s.shove(11, vec3(0.4, 0.5, 0.));
            }
            w.wait(60);
            w.cast(0, to, true);
            w.wait(CAST - 1);
            let before: Vec<_> = (10..people.len()).map(|i| w.p(i).at).collect();
            w.wait(1);
            for i in 0..10 {
                let by = (i > 0).then_some(0);
                assert!(w.told(i).contains(&Event::Teleported { to, by }));
                assert!(w.stands(i), "{to} {others}: {i} at {}", w.p(i).at - c);
                let far = w.p(i).at.distance(c);
                assert!(far < 14.5, "{far}");
                if others < 2 {
                    assert!(w.arrived(i, to), "{to} {others}: {i} at {}", w.p(i).at - c);
                }
            }
            for (i, was) in (10..).zip(before) {
                assert!(w.p(i).at.distance(was) < 0.05);
            }
            // And nobody is pushed out of a place that it did not have.
            let landed: Vec<_> = (0..10).map(|i| w.p(i).at).collect();
            w.wait(20);
            for (i, at) in landed.iter().enumerate() {
                assert!(w.p(i).at.distance(*at) < 0.05, "{i} is pushed");
            }
        }
    }
}

/// Many who are in no party come to one circle in the same tick. The world does not stand still for
/// it.
#[test]
fn a_crowd_arrives_within_a_tick() {
    const MANY: usize = 500;
    let (to, c) = (3, CIRCLES[3].at);
    // All over the world, each with room.
    let free = |p: &Vec2| {
        foot::walkable(*p) && depth_at(*p, 0.) == 0. && WORLD.room(*p, 0.) && p.distance(c) > 20.
    };
    let grid = (0..14400).map(|i| vec2((i % 120) as f32 - 60., (i / 120) as f32 - 60.) * 1.3);
    let people = grid.filter(free).take(MANY);
    let people: Vec<_> = people.map(|p| person(p, &[tablet(to)], 7)).collect();
    assert_eq!(people.len(), MANY);
    // The quickest of three, for others use this machine too.
    let mut quickest = f32::MAX;
    for _ in 0..3 {
        let mut w = Scene::new(&people);
        w.wait(60);
        let all: Vec<_> = (0..MANY).map(|i| (i, wish(to, false))).collect();
        w.tick(&all);
        w.wait(CAST - 1);
        let begun = std::time::Instant::now();
        w.wait(1);
        let time = begun.elapsed().as_secs_f32() * 1e3;
        quickest = quickest.min(time);
        let came = (0..MANY).filter(|i| w.told(*i) == arrival(to));
        let at: Vec<_> = came.map(|i| w.p(i).at).collect();
        println!("{} came in {time} ms", at.len());
        assert!(at.len() > MANY * 9 / 10, "{}", at.len());
        for (i, p) in at.iter().enumerate() {
            assert!(p.distance(c) < 14.5);
            assert!(at[..i].iter().all(|q| q.distance(*p) > 0.8), "{i} at {p}");
        }
    }
    assert!(quickest < DT * 1e3, "{quickest} ms");
}

/// Lying, frozen, rolling, working and with every spell in the hand: they all come along, and nothing
/// of it goes on between the two places.
#[test]
fn nothing_is_left_between_the_old_place_and_the_new_one() {
    use Spell::*;
    let o = field();
    let spells = [
        Beam, Orb, Nova, Fire, Spark, Inferno, Strike, Burst, Chain, Shield, Wall, Dome, Mend,
        Link, Revive, Push, Gust, Ice, Flash, Lance, Vortex,
    ];
    let mut holds: Vec<_> = spells.map(|s| act(Action::Cast(s))).to_vec();
    holds.extend([act(Action::Block), act(Action::Punch)]);
    for hold in holds {
        // The third is a stranger who stays, and at whom the second aims.
        let people = [
            person(o, &[tablet(3)], 7),
            mate(o + vec2(1.5, 0.)),
            mate(o + vec2(1.5, 3.)),
        ];
        let mut w = Scene::new(&people).band(&[1, 1, 0]);
        w.s.endless(1, true);
        w.change(2, |p, _| p.hp = 60.);
        w.cast(0, 3, true);
        let aim = Pad {
            aim: o + vec2(1.5, 3.),
            ground: o + vec2(1.5, 3.),
            ..hold
        };
        w.wait(CAST - 60);
        (1..60).for_each(|_| w.tick(&[(1, aim)]));
        w.tick(&[(1, aim)]);
        if w.told(0) != arrival(3) {
            // A spell that hurts or pushes all round ends the cast of its own caster's friend.
            assert!(
                matches!(w.told(0)[..], [Event::TeleportBroke(3, _)] | []),
                "{hold:?}"
            );
            assert!(w.f(0).travel.is_none(), "{hold:?}");
            continue;
        }
        assert!(w.arrived(0, 3) && w.arrived(1, 3), "{hold:?}");
        let mut hp = f32::NAN;
        for t in 0..90 {
            let f = w.f(1);
            assert_eq!((f.roll, f.dash, f.tether), (0, 0, None), "{hold:?}");
            assert!(
                t > 0 || f.gesture.action.is_none() || f.gesture.release > 0,
                "{hold:?}"
            );
            assert!(w.f(1).sustains().is_none(), "{hold:?} goes on");
            let s = w.s.snapshot();
            for e in &s.effects {
                // Of a line the second point is its other end, of everything else its direction.
                let ends = if e.b.length() < 1.5 {
                    [e.a; 2]
                } else {
                    [e.a, e.b]
                };
                let long = ends[0].distance(ends[1]);
                assert!(long < 40., "{hold:?} {t}: {:?} {} {}", e.kind, e.a, e.b);
                let near = ends.iter().any(|p| p.distance(CIRCLES[3].at) < 12.);
                assert!(
                    e.owner != 1 || !near,
                    "{hold:?} {t}: {:?} came along",
                    e.kind
                );
            }
            let wards = |e: &&Effect| e.owner == 1 && matches!(e.kind, Kind::Ward(_));
            // As long as after any other end of the spell.
            assert!(
                t < 45 || s.effects.iter().filter(wards).count() == 0,
                "{hold:?} stays"
            );
            if t == 70 {
                hp = w.p(2).hp;
            }
            // The key is still down and does nothing until it is let go.
            w.tick(&[(1, aim)]);
        }
        assert!(w.p(2).hp >= hp, "{hold:?} still hurts whoever stayed");
        w.wait(2);
        w.tick(&[(1, act(Action::Punch))]);
        assert_eq!(w.f(1).gesture.action, Some(Action::Punch), "{hold:?}");
    }

    // Flat on the ground, frozen and in the middle of a roll.
    type Change = fn(&mut Scene);
    let states: [Change; 3] = [
        |w| {
            w.s.shove(1, vec3(1.5, 2., 0.));
            w.wait(1);
        },
        |w| {
            w.change(1, |_, f| f.frozen = 3.);
            w.wait(1);
        },
        |w| {
            w.tick(&[(
                1,
                Pad {
                    roll: true,
                    movement: Vec2::X,
                    ..Default::default()
                },
            )]);
        },
    ];
    for (i, state) in states.iter().enumerate() {
        let mut w =
            Scene::new(&[person(o, &[tablet(3)], 7), mate(o + vec2(1.2, 0.))]).band(&[1, 1]);
        w.cast(0, 3, true);
        w.wait(CAST - 2);
        state(&mut w);
        while w.f(0).travel.is_some() {
            w.wait(1);
        }
        assert_eq!(w.told(0), arrival(3), "{i}");
        assert!(w.arrived(0, 3) && w.arrived(1, 3), "{i}");
        assert_eq!(w.f(1).roll, 0);
        let at = w.p(1).at;
        w.wait(30);
        assert!(w.p(1).at.distance(at) < 0.05, "{i} slides on");
        w.wait(400);
        assert!(
            w.f(1).doll.is_none() && w.f(1).frozen == 0. && w.arrived(1, 3),
            "{i}"
        );
    }
}

/// A link of healing does not hold on to somebody who is gone, nor does a gone one hold on.
#[test]
fn links_end_with_the_way() {
    let o = field();
    for healer_goes in [false, true] {
        let people = [
            person(o, &[tablet(3)], 7),
            mate(o + vec2(1.5, 0.)),
            mate(o + vec2(1.5, 3.)),
        ];
        let mut w = Scene::new(&people).band(&[1, 1, 0]);
        let (healer, ill) = if healer_goes { (1, 2) } else { (2, 1) };
        w.s.endless(healer, true);
        w.change(ill, |p, _| p.hp = 40.);
        w.cast(0, 3, true);
        w.wait(CAST - 60);
        let mut linked = false;
        for _ in 0..60 {
            let aim = Pad {
                aim: w.p(ill).at,
                ..act(Action::Cast(Spell::Link))
            };
            linked |= w.f(healer).tether.is_some();
            w.tick(&[(healer, aim)]);
        }
        assert!(linked && w.arrived(1, 3) && w.p(2).at.distance(o) < 5.);
        assert_eq!(w.f(healer).tether, None);
        let hp = w.p(ill).hp;
        for _ in 0..30 {
            // It aims at where the other stood.
            let aim = Pad {
                aim: w.p(healer).at + vec2(0., 3.),
                ..act(Action::Cast(Spell::Link))
            };
            w.tick(&[(healer, aim)]);
            assert_eq!(w.f(healer).tether, None);
        }
        assert!(w.p(ill).hp <= hp + 1.5);
    }
}

/// Work at a station and at a boulder ends too, with nothing made or found on the way.
#[test]
fn work_ends_with_the_way() {
    let near = |at: Vec2, far: f32| {
        (0..900)
            .map(move |i| at + Vec2::from_angle(i as f32 * 2.4) * (0.12 * (i as f32).sqrt()))
            .filter(move |p| p.distance(at) > far && WORLD.room(*p, 0.) && foot::walkable(*p))
    };
    // A place for the caster from which it sees the other one, out of reach of a pickaxe.
    let beside = |at: Vec2| near(at, 2.4).find(|p| WORLD.clear(at, *p, 0.)).unwrap();
    let make = |w: &Scene| w.f(1).making.is_some();
    let toil = |w: &Scene| w.f(1).toil.is_some();

    let bench = (BENCHES.iter())
        .find(|b| b.station == Station::Furnace && b.level == 0)
        .unwrap();
    let at = bench.stands[0];
    let mut w = Scene::new(&[person(beside(at), &[tablet(1)], 7), mate(at)]).band(&[1, 1]);
    let bar = items::named("Bronze bar").unwrap();
    let recipe = fixed::numbers().recipe(bar).unwrap();
    w.change(1, |_, f| {
        f.skills
            .set(recipe.skill, fixed::numbers().levels.start(50));
        let log = items::named("Log").unwrap();
        for (item, count) in recipe.needs.iter().chain([&(log, 1)]) {
            for _ in 0..count * 9 {
                f.gear.stow(Thing::new(*item)).unwrap();
            }
        }
    });
    let works = Pad {
        make: Some(Make::Begin {
            item: bar,
            count: 9,
            at: bench.at.xz(),
        }),
        ..Default::default()
    };
    leave_work(&mut w, works, Pad::default(), make);

    let play = w.s.snapshot().play.clone().unwrap();
    let actors = &w.s.snapshot().actors;
    let (rock, at) = (0..actors.len())
        .filter(|i| {
            actors[*i].kind == Body::Rock && play.spot_at(Spot::Rooted(*i), actors).is_some()
        })
        .find_map(|i| Some((actors[i].at, near(actors[i].at, 1.4).next()?)))
        .unwrap();
    let mut w = Scene::new(&[person(beside(at), &[tablet(1)], 7), mate(at)]).band(&[1, 1]);
    w.change(1, |_, f| {
        let pick = items::named("Iron pickaxe").unwrap();
        f.gear.belt[items::belt_place(pick).unwrap()] = Some(pick);
        for skill in Skill::ALL {
            f.skills.set(skill, fixed::numbers().levels.start(50));
        }
    });
    let digs = Pad {
        work: Some(rock),
        ..Default::default()
    };
    leave_work(&mut w, digs, digs, toil);
}
/// The second one is at work when the first one takes it along.
fn leave_work(w: &mut Scene, begin: Pad, hold: Pad, busy: impl Fn(&Scene) -> bool) {
    w.wait(2);
    w.cast(0, 1, true);
    w.tick(&[(1, begin)]);
    for _ in 0..CAST - 2 {
        w.tick(&[(1, hold)]);
        assert_eq!(w.told(0), []);
    }
    assert!(busy(w), "it never began");
    let pack = w.f(1).gear.pack.clone();
    w.tick(&[(1, hold)]);
    for i in [0, 1] {
        assert!(w.arrived(i, 1), "{i}: {:?} at {}", w.told(i), w.p(i).at);
    }
    assert!(!busy(w));
    for _ in 0..240 {
        w.tick(&[(1, hold)]);
        assert!(!busy(w), "it goes on from afar");
    }
    let count = |all: &[Thing]| all.iter().map(|t| u32::from(t.count)).sum::<u32>();
    assert_eq!(count(&w.f(1).gear.pack), count(&pack));
}

/// Standing in a circle is enough to know it. It is told once and lasts beyond death.
#[test]
fn whoever_has_stood_in_a_circle_knows_it() {
    for (i, c) in rings().iter().enumerate() {
        let mut w = Scene::new(&[mate(c.at + vec2(0., 6.5))]);
        w.change(0, |_, f| f.circles = 0);
        let north = Pad {
            movement: vec2(0., -1.),
            ..Default::default()
        };
        let mut told = 0;
        for _ in 0..150 {
            let inside = w.p(0).at.distance(c.at) < INSIDE;
            assert_eq!(w.f(0).knows(i), inside || told > 0);
            let goes = w.p(0).at.y > c.at.y;
            w.tick(&[(0, if goes { north } else { Pad::default() })]);
            told += w.told(0).len();
        }
        assert!(w.p(0).at.distance(c.at) < 0.5, "the way in is not free");
        assert_eq!((told, w.f(0).circles), (1, 1 << i), "{}", c.name);
        // Dead, with the body left behind, and as a ghost.
        w.change(0, |p, _| p.hp = 0.);
        w.wait(100);
        let hold = Pad {
            hold: true,
            ..Default::default()
        };
        (0..125).for_each(|_| w.tick(&[(0, hold)]));
        assert!(w.f(0).ghost.as_ref().is_some_and(|g| !g.bound));
        assert_eq!(w.f(0).circles, 1 << i);
    }
    // Not the dead, and not the animals.
    let c = CIRCLES[0].at;
    let mut w = Scene::new(&[mate(c)]);
    w.change(0, |p, f| (p.hp, f.circles) = (0., 0));
    w.wait(200);
    assert_eq!(w.f(0).circles, 0);
    let fighters = |w: &Scene| w.s.snapshot().play.as_ref().unwrap().fighters.clone();
    let beast = fighters(&w).iter().position(|f| f.beast.is_some()).unwrap();
    w.change(beast, |p, _| p.at = c);
    w.wait(5);
    assert_eq!(fighters(&w)[beast].circles, 0);
}

/// The picture between two ticks shows everybody either here or there.
#[test]
fn the_picture_slides_nobody_over_the_map() {
    let o = field();
    for from in [o, CIRCLES[1].at + vec2(0.5, 0.2)] {
        let people = [person(from, &[tablet(1)], 7), mate(from + vec2(0.9, 0.))];
        let mut w = Scene::new(&people).band(&[1, 1]);
        w.cast(0, 1, true);
        w.wait(CAST - 1);
        let old: Snapshot = w.s.snapshot().clone();
        w.wait(1);
        assert_eq!(w.told(0), arrival(1));
        for t in [0., 0.3, 0.7, 0.99] {
            let between = w.s.snapshot().since(&old, t).unwrap();
            for i in 0..2 {
                assert_eq!(between.actors[i].at, w.p(i).at, "{i} at {t}");
                let f = &between.play.as_ref().unwrap().fighters[i];
                let limbs = f.joints(&between.actors[i], between.tick);
                assert!(limbs.iter().all(|q| q.xz().distance(w.p(i).at) < 1.2));
            }
        }
    }
}

/// The view takes on the height of the new place at once. On stairs it still glides.
#[test]
fn the_view_leaps_along() {
    let (at, lift) = upstairs("guildhall", 1);
    let mut w = Scene::alone(at, 1);
    w.lift(0, at, lift);
    let mut cam = Frame::default().cam;
    cam.follow(w.s.snapshot());
    assert!(cam.lift > 2., "{}", cam.lift);
    w.cast(0, 1, false);
    for _ in 0..=CAST {
        w.wait(1);
        cam.follow(w.s.snapshot());
        assert!((cam.lift - w.p(0).lift).abs() < 0.01);
    }
    assert!(w.arrived(0, 1) && cam.lift < 0.1);
    let mut step = w.s.snapshot().clone();
    step.tick += 1;
    step.actors[0].lift += 0.3;
    cam.follow(&step);
    assert!((0.03..0.1).contains(&(cam.lift - w.p(0).lift)));
}

/// Seven stones with gaps through which one walks. They stop bodies, spells and arrows.
#[test]
fn the_stones_stop_everything_and_the_gaps_nothing() {
    for c in rings().iter() {
        let around = |n: usize| (0..n).map(move |i| Vec2::from_angle(i as f32 / n as f32 * 6.2832));
        let free: Vec<_> = around(720)
            .map(|d| WORLD.room(c.at + d * 3.2, 0.05))
            .collect();
        let stones = (0..720)
            .filter(|i| free[*i] && !free[(i + 1) % 720])
            .count();
        assert_eq!(stones, 7, "{}", c.name);
        // The widest shoulders have 0.38 m on each side of their middle. `room` counts 0.3.
        let mut gaps = vec![];
        let first = (0..720).find(|i| !free[*i]).unwrap();
        let mut run = 0;
        for i in 1..=720 {
            if free[(first + i) % 720] {
                run += 1;
            } else if run > 0 {
                gaps.push(run as f32 / 720. * 6.2832 * 3.2 + 0.6);
                run = 0;
            }
        }
        assert_eq!(gaps.len(), 7);
        assert!(gaps.iter().all(|g| *g > 1.3), "{}: {gaps:?}", c.name);
        for (i, d) in around(720).enumerate() {
            let (out, inner) = (c.at + d * 4.4, c.at + d * 1.8);
            if free[i] {
                continue;
            }
            // Whoever walks against a stone slides along it and is never in it.
            for (from, to) in [(out, inner), (inner, out)] {
                let mut at = from;
                for _ in 0..80 {
                    let next = at + (to - at).clamp_length_max(0.05);
                    at = WORLD.slide(at, next, 0.05).0;
                    assert!(WORLD.room(at, 0.05), "{} {i}: {}", c.name, at - c.at);
                }
            }
        }
        let blocked = around(720).filter(|d| !WORLD.clear(c.at + *d * 4.4, c.at + *d * 1.8, 0.));
        let blocked = blocked.count() as f32 / 720. * 6.2832 * 3.2;
        assert!((5. ..8.5).contains(&blocked), "{}: {blocked}", c.name);
    }
}
/// The same with real shots, from outside at somebody in the middle and the other way round. A
/// strong arrow from afar may go over a stone, as over a boulder.
#[test]
fn shots_and_arrows_stop_at_a_stone() {
    let c = &CIRCLES[0];
    let way = |i: usize| Vec2::from_angle(i as f32 / 720. * 6.2832);
    let free: Vec<_> = (0..720)
        .map(|i| WORLD.clear(c.at + way(i) * 4.4, c.at + way(i) * 1.8, 0.))
        .collect();
    let first = (0..720)
        .find(|i| free[*i] && !free[(i + 719) % 720])
        .unwrap();
    // The middle of each stone and of each gap, by turns.
    let mut ways = vec![];
    let mut from = 0;
    for i in 1..=720 {
        if free[(first + i) % 720] != free[(first + i - 1) % 720] {
            ways.push((way(first + (from + i) / 2), ways.len() % 2 == 0));
            from = i;
        }
    }
    assert_eq!(ways.len(), 14);
    let shoot = |from: Vec2, at: Vec2, action: Action| {
        let mut archer = person(from, &["C01", "D01"], 0);
        if action != Action::Bow {
            archer.kit.clear();
        }
        archer.dir = (at - from).normalize();
        let mut w = Scene::new(&[archer, mate(at)]);
        w.s.endless(0, true);
        let aim = Pad {
            aim: at,
            ground: at,
            ..act(action)
        };
        (0..50).for_each(|_| w.tick(&[(0, aim)]));
        for _ in 0..60 {
            w.tick(&[(
                0,
                Pad {
                    action: None,
                    ..aim
                },
            )]);
        }
        // Nothing hangs in the air over a stone.
        for a in &w.s.snapshot().play.as_ref().unwrap().arrows {
            assert!(a.at.y < 1.2, "{}", a.at);
        }
        w.p(1).hp < 100. || w.f(1).frozen > 0. || w.p(1).chill > 0.
    };
    let shots = [
        Action::Bow,
        Action::Cast(Spell::Spark),
        Action::Cast(Spell::Lance),
        Action::Cast(Spell::Orb),
        Action::Cast(Spell::Beam),
        Action::Cast(Spell::Fire),
        Action::Cast(Spell::Ice),
        Action::Cast(Spell::Strike),
    ];
    let trees = &bellward_effects::sim::start::GROWN;
    for shot in shots {
        // An arrow sinks on its way, so the stone is near its end.
        let bow = shot == Action::Bow;
        let (far, near) = if bow { (7.6, 2.4) } else { (4.2, 2.1) };
        for (way, open) in &ways {
            let (out, inner) = (c.at + *way * far, c.at + *way * near);
            let behind = c.at + *way * 4.;
            let clear = (4..8).all(|i| {
                let p = c.at + *way * i as f32;
                WORLD.room(p, 0.) && trees.iter().all(|t| t.0.distance(p) > 1.6)
            });
            if clear {
                assert_eq!(shoot(out, inner, shot), *open, "{shot:?} into {way}");
            }
            if clear || !bow && WORLD.room(out, 0.) {
                let from = if bow { c.at - *way * 2.4 } else { inner };
                assert_eq!(shoot(from, behind, shot), *open, "{shot:?} out of {way}");
            }
        }
    }
}
/// The rule goes by the numbers of the balance.
#[test]
fn the_balance_says_how_long_how_much_and_how_far() {
    let n = &fixed::numbers().teleport;
    assert_eq!((n.cast, n.alone, n.party, n.reach), (CAST, 1, 7, 4.));
}
