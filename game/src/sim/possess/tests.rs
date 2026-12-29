//! Who can lead another body, what it does then, and what ends it.
use super::*;
use crate::draw::rand;
use glam::vec2;
use std::{collections::BTreeSet, f32::consts::TAU};

/// People who do as they are told. The first one has the mark of the world.
pub(in crate::sim) struct Scene {
    pub s: Server,
    /// The keys of everybody.
    pub pads: Vec<Pad>,
}
pub(in crate::sim) fn part(at: Vec2, kit: &[&'static str]) -> Part {
    Part {
        name: "One".into(),
        at,
        dir: Vec2::X,
        human: 0,
        kit: kit.to_vec(),
        runes: 50,
        skills: Default::default(),
    }
}
impl Scene {
    /// On the small field without trees and rocks.
    pub fn field(people: &[Part]) -> Self {
        let mut s = Server::crowd(5, people);
        let (actors, play) = s.field();
        play.items.clear();
        for a in actors.iter_mut().filter(|a| a.kind.rooted()) {
            (a.kind, a.hp) = (Body::Gone, 0.);
        }
        Self::of(s, people.len())
    }
    /// In the big world, with everything that lives there.
    pub fn river(people: &[Part]) -> Self {
        Self::of(Server::river(people), people.len())
    }
    fn of(mut s: Server, people: usize) -> Self {
        let (actors, play) = s.field();
        assert!(play.mark(0, true));
        let pads = actors[..people].iter().map(Pad::still).collect();
        Self { s, pads }
    }
    pub fn play(&self) -> &Play {
        self.s.snapshot().play.as_ref().unwrap()
    }
    pub fn p(&self, id: usize) -> Actor {
        self.s.snapshot().actors[id]
    }
    pub fn f(&self, id: usize) -> &Fighter {
        &self.play().fighters[id]
    }
    pub fn body(&mut self, id: usize) -> (&mut Actor, &mut Fighter) {
        let (actors, play) = self.s.field();
        (&mut actors[id], &mut play.fighters[id])
    }
    pub fn tick(&mut self) {
        self.s.play_step(self.pads.clone());
    }
    pub fn wait(&mut self, ticks: usize) {
        (0..ticks).for_each(|_| self.tick());
    }
    /// Goes on until this is so. False if it takes longer than that.
    pub fn until(&mut self, most: usize, done: impl Fn(&Self) -> bool) -> bool {
        (0..most).any(|_| {
            self.tick();
            done(self)
        })
    }
    /// One tick in which somebody wishes for this.
    pub fn wish(&mut self, id: usize, pick: Pick) {
        self.pads[id].pick = Some(pick);
        self.tick();
        self.pads[id].pick = None;
    }
    pub fn lead(&mut self, id: usize, whom: usize) {
        self.wish(id, Pick::Possess(Some(whom)));
    }
    pub fn hears(&self, id: usize, what: Event) -> bool {
        self.f(id).events.contains(&what)
    }
    /// Whether this one has just hurt that one.
    pub fn hits(&self, by: usize, id: usize) -> bool {
        let mut all = self.play().touches.iter();
        all.any(|t| (t.by, t.id) == (by, id) && t.amount > 0.)
    }
}
/// The first one leads nobody, and nobody leads the second.
fn apart(w: &Scene) -> bool {
    w.f(0).trance.is_none() && w.f(1).ridden.is_none()
}

#[test]
fn the_keys_move_the_other_body_and_not_the_own_one() {
    let there = vec2(9., 12.);
    let mut w = Scene::field(&[
        part(vec2(-14., 12.), &[]),
        part(vec2(-4., 12.), &["A01"]),
        part(there, &[]),
    ]);
    let own = w.p(0);
    // What the other one wants itself counts for nothing.
    w.pads[1].movement = -Vec2::X;
    w.lead(0, 1);
    assert!(w.hears(0, Event::Possessed(1)));
    assert_eq!((w.f(0).trance, w.f(1).ridden), (Some(1), Some(0)));
    w.pads[0] = Pad {
        movement: Vec2::X,
        aim: there,
        ground: there,
        ..Default::default()
    };
    let close = |w: &Scene| w.p(1).at.distance(there) < 1.2;
    assert!(w.until(400, close), "it does not go there");
    w.pads[0].movement = Vec2::ZERO;
    w.pads[0].action = Some(Action::Sword);
    assert!(w.until(120, |w| w.hits(1, 2)), "it does not strike");
    let now = w.p(0);
    assert!(now.at.distance(own.at) < 1e-3 && now.dir.dot(own.dir) > 0.9999);
    assert_eq!(now.hp, own.hp);

    w.pads[0].action = None;
    w.wish(0, Pick::Possess(None));
    assert!(w.hears(0, Event::Woke(End::Wish)) && apart(&w));
    let (at, own) = (w.p(1).at, w.p(0).at);
    w.pads[0].movement = Vec2::X;
    w.wait(60);
    assert!(w.p(1).at.x < at.x - 2., "it does not go its own way");
    assert!(w.p(0).at.x > own.x + 2., "the own body does not move");
}

/// Somebody who tries every key, not too far from this place.
fn restless(t: usize, p: &Actor, home: Vec2, foe: Vec2) -> Pad {
    use Button::*;
    let dice = |n: usize| rand(t / 24 * 97 + n);
    let back = home - p.at;
    let way = if back.length() > 5. {
        back.normalize()
    } else {
        Vec2::from_angle(dice(0) * TAU)
    };
    let aim = if dice(1) < 0.7 { foe } else { p.at + way * 5. };
    let keys = [Left, Right, Space, One, Two, Three];
    Pad {
        movement: way * f32::from(dice(2) < 0.7),
        sprint: dice(3) < 0.3,
        roll: dice(4) < 0.1,
        aim,
        ground: aim,
        press: (dice(5) < 0.7).then(|| keys[(dice(6) * 6.) as usize]),
        ..Default::default()
    }
}
/// Leading a mob is the same as playing it from the start: each key does the same in each tick.
#[test]
fn a_led_mob_does_all_that_it_can() {
    let (home, foe) = (vec2(11., 11.), vec2(13., 12.));
    let all = [vec2(-19., -19.), home, foe].map(|at| part(at, &[]));
    for &kind in Beast::ALL {
        let mut led = Scene::field(&all);
        led.s.loose(kind, &[1]);
        led.pads[0] = Pad::still(&led.p(1));
        led.lead(0, 1);
        let mut own = Scene::field(&all);
        own.s.loose(kind, &[1]);
        own.body(1).1.beast.as_mut().unwrap().mind = None;
        own.tick();
        let mut seen = BTreeSet::new();
        for t in 0..60 * 30 {
            for w in [&mut led, &mut own] {
                w.body(2).0.hp = 100.;
            }
            led.pads[0] = restless(t, &led.p(1), home, led.p(2).at);
            own.pads[1] = restless(t, &own.p(1), home, own.p(2).at);
            let now = [&mut led, &mut own].map(|w| {
                w.tick();
                let (p, f) = (w.p(1), w.f(1));
                let b = f.beast.as_ref().unwrap();
                let act = b.current().map(|m| m.name);
                let what = (f.gesture.action, act, b.place);
                (p.at, p.lift, p.dir, p.hp, f.stamina, what)
            });
            assert_eq!(led.f(0).trance, Some(1));
            assert_eq!(now[0], now[1], "a {} after {t} ticks", kind.name());
            seen.extend(now[0].5.1);
            seen.extend(now[0].5.0.map(|_| "hands"));
        }
        println!("{}: {seen:?}", kind.name());
        assert!(!seen.is_empty(), "a {} does nothing", kind.name());
    }
}
#[test]
fn the_mind_of_a_led_mob_rests_and_goes_on_afterwards() {
    let all = [vec2(-16., 14.), vec2(0., 12.), vec2(4., 12.)];
    let mut w = Scene::field(&all.map(|at| part(at, &[])));
    w.s.loose(Beast::Wolf, &[1]);
    w.lead(0, 1);
    let at = w.p(1).at;
    for _ in 0..300 {
        w.tick();
        assert!(!w.hits(1, 2));
    }
    assert!(w.p(1).at.distance(at) < 0.1, "it goes where it wants");
    w.wish(0, Pick::Possess(None));
    assert!(w.until(60 * 20, |w| w.hits(1, 2)), "it wants nothing more");
}
/// The own body is far off, and nobody else is there who could see it.
#[test]
fn a_led_mob_is_awake_wherever_it_is() {
    let start = start::START;
    let mut w = Scene::river(&[part(start, &[])]);
    w.wait(120);
    let far = |i: &usize| w.p(*i).at.distance(start);
    let mobs = (1..w.play().fighters.len()).filter(|i| Beast::wild(w.f(*i)) && w.p(*i).hp > 0.);
    let mob = mobs.max_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
    println!("{:.0} m off", far(&mob));
    assert!(far(&mob) > 80. && Beast::asleep(w.f(mob)));
    w.lead(0, mob);
    assert_eq!(w.f(mob).ridden, Some(0));
    if w.f(mob).beast.as_ref().unwrap().buried() {
        w.pads[0].press = Some(Button::Space);
        w.tick();
        w.pads[0].press = None;
        w.wait(100);
        assert!(!w.f(mob).beast.as_ref().unwrap().buried());
    }
    let (at, mut most) = (w.p(mob).at, 0f32);
    for k in 0..8 {
        w.pads[0].movement = Vec2::from_angle(k as f32 * TAU / 8.);
        w.wait(40);
        most = most.max(w.p(mob).at.distance(at));
    }
    assert!(most > 0.8, "it goes {most} m");
    w.wish(0, Pick::Possess(None));
    assert!(w.until(300, |w| Beast::asleep(w.f(mob))), "it never sleeps");
}

#[test]
fn a_distant_mob_in_water_does_not_go_home_while_somebody_leads_it() {
    let mut w = Scene::river(&[part(start::START, &[])]);
    let mob = (1..w.play().fighters.len())
        .find(|&i| Beast::wild(w.f(i)) && w.p(i).at.distance(start::START) > 60.)
        .unwrap();
    let at = (0..1000)
        .map(|i| WORLD.low + (WORLD.high - WORLD.low) * vec2(rand(i), rand(i + 1321)))
        .find(|&p| {
            land::depth(p) > 1.
                && p.distance(start::START) > 60.
                && crate::terrain::TERRAIN.ocean(p) < crate::terrain::TIDE
        })
        .unwrap();
    w.lead(0, mob);
    let check = |w: &mut Scene| {
        let s = &mut w.s;
        s.state.tick = 3600 - mob as u32;
        s.state.actors[mob].at = at;
        s.tend();
        w.p(mob).at
    };
    assert_eq!(check(&mut w), at);
    w.wish(0, Pick::Possess(None));
    assert_ne!(check(&mut w), at);
}
#[test]
fn whatever_befalls_one_of_the_two_ends_it() {
    let all = [
        part(vec2(-10., 12.), &[]),
        part(vec2(4., 12.), &[]),
        part(vec2(-8.9, 12.), &["A01"]),
    ];
    let led = || {
        let mut w = Scene::field(&all);
        w.lead(0, 1);
        assert_eq!(w.f(0).trance, Some(1));
        w
    };
    let mut w = led();
    let at = w.p(0).at;
    let strike = Some(Action::Sword);
    (w.pads[2].aim, w.pads[2].ground, w.pads[2].action) = (at, at, strike);
    let hurt = w.until(120, |w| w.hears(0, Event::Woke(End::Hurt)));
    assert!(hurt && apart(&w), "a blow against the own body");
    assert!(w.f(1).unaware());
    w.tick();
    assert!(!w.f(1).unaware());

    let mut w = led();
    w.body(0).1.frozen = 1.;
    w.tick();
    assert!(w.hears(0, Event::Woke(End::Hurt)) && apart(&w), "ice");

    let mut w = led();
    w.body(1).0.hp = 0.;
    w.tick();
    assert!(w.hears(0, Event::Woke(End::Died)) && apart(&w), "death");
    assert!(w.f(1).unaware());
}
#[test]
fn a_trance_stops_a_dash_or_roll_and_clears_a_waiting_blow() {
    let all = [part(vec2(-9., 12.), &["A01"]), part(vec2(8., 12.), &[])];
    for roll in [false, true] {
        let mut w = Scene::field(&all);
        w.pads[0].movement = Vec2::X;
        w.pads[0].sprint = !roll;
        w.pads[0].roll = roll;
        w.tick();
        if roll {
            assert!(w.f(0).roll > 0);
            w.pads[0].roll = false;
            w.pads[0].action = Some(Action::Sword);
            w.tick();
            assert!(w.f(0).later.is_some());
        } else {
            assert_eq!(w.f(0).shift, 1);
        }
        let at = w.p(0).at;
        w.lead(0, 1);
        w.pads[0] = Pad::still(&w.p(1));
        for _ in 0..80 {
            assert_eq!(w.f(0).trance, Some(1));
            assert_eq!((w.f(0).dash, w.f(0).roll, w.f(0).shift), (0, 0, 0));
            assert!(w.f(0).later.is_none() && w.f(0).gesture.action.is_none());
            assert_eq!(w.p(0).at, at);
            w.tick();
        }
    }
}
#[test]
fn whoever_leaves_the_world_ends_it() {
    let start = start::START;
    let led = || {
        let mut w = Scene::river(&[part(start, &[]), part(start + Vec2::X * 3., &[])]);
        w.lead(0, 1);
        assert_eq!(w.f(0).trance, Some(1));
        w
    };
    let mut w = led();
    w.s.leave(1);
    w.tick();
    assert!(w.hears(0, Event::Woke(End::Gone)) && apart(&w));
    let at = w.p(0).at;
    w.pads[0].movement = Vec2::X;
    w.wait(30);
    assert!(w.p(0).at.distance(at) > 0.5, "the own body does not move");

    let mut w = led();
    w.s.leave(0);
    assert!(apart(&w));
}
#[test]
fn whoever_may_not_lead_is_told_why() {
    type Before = fn(&mut Scene);
    let cases: [(&str, Before, Option<usize>, Why); 10] = [
        ("dead", |w| w.body(0).0.hp = 0., Some(1), Why::Dead),
        (
            "no tablet",
            |w| w.body(0).1.gear.pack.clear(),
            Some(1),
            Why::Missing,
        ),
        ("no mark", |w| w.body(0).1.admin = false, Some(1), Why::Mark),
        (
            "frozen",
            |w| w.body(0).1.frozen = 1.,
            Some(1),
            Why::Helpless,
        ),
        ("nobody", |_| (), None, Why::Nobody),
        ("itself", |_| (), Some(0), Why::Nobody),
        ("dead one", |w| w.body(1).0.hp = 0., Some(1), Why::Nobody),
        ("no such one", |_| (), Some(999), Why::Nobody),
        (
            "led by another",
            |w| {
                w.s.field().1.mark(2, true);
                w.lead(2, 1);
            },
            Some(1),
            Why::Taken,
        ),
        (
            "leads another",
            |w| {
                w.s.field().1.mark(1, true);
                w.lead(1, 2);
            },
            Some(1),
            Why::Taken,
        ),
    ];
    let all = [-8., -4., 0., 4.].map(|x| part(vec2(x, 12.), &[]));
    for (name, before, whom, why) in cases {
        let mut w = Scene::field(&all);
        before(&mut w);
        w.wish(0, Pick::Possess(whom));
        let told = Event::Refused(Refusal::Possess(why));
        assert!(w.hears(0, told), "{name}: {:?}", w.f(0).events);
        assert!(w.f(0).trance.is_none() && w.f(0).ridden.is_none(), "{name}");
    }
    // Whoever is led wishes for nothing.
    let mut w = Scene::field(&all);
    w.s.field().1.mark(1, true);
    w.lead(0, 1);
    w.lead(1, 2);
    assert!(w.f(1).trance.is_none() && w.f(2).ridden.is_none());
    // And has no light of its own, whoever asks for it.
    w.wish(0, Pick::Wisp { dark: false });
    assert!(w.hears(1, Event::Refused(Refusal::Wisp(Why::Leads))));
    assert!(w.f(0).wisp.is_none() && w.f(1).wisp.is_none());
}
#[test]
fn the_mark_brings_its_things_and_takes_them_along() {
    let mut w = Scene::field(&[part(vec2(-8., 12.), &[]), part(vec2(-4., 12.), &[])]);
    let has = |w: &Scene, id: usize| {
        let count = |t: &str| w.f(id).gear.count(items::index(t).unwrap());
        items::RELICS.map(count)
    };
    assert_eq!((has(&w, 0), has(&w, 1)), ([1, 1], [0, 0]));
    // A second time brings nothing more.
    assert!(w.s.field().1.mark(0, true));
    assert_eq!(has(&w, 0), [1, 1]);
    // Nobody lets go of them.
    for slot in (0..w.f(0).gear.pack.len()).rev() {
        let item = w.f(0).gear.pack[slot].item;
        w.wish(0, Pick::DropPack(slot));
        let clings = w.hears(0, Event::Refused(Refusal::Clings(item)));
        assert_eq!(
            clings,
            items::ITEMS[usize::from(item)].kind == items::Kind::Relic
        );
    }
    assert_eq!(has(&w, 0), [1, 1]);
    assert!(w.s.field().1.mark(0, false));
    assert!(!w.f(0).admin && has(&w, 0) == [0, 0]);
}
#[test]
fn what_the_mark_brings_waits_for_room_in_the_pack() {
    let mut w = Scene::field(&[part(vec2(-8., 12.), &[]), part(vec2(-4., 12.), &[])]);
    let has = |w: &Scene| items::RELICS.map(|t| w.f(1).gear.count(items::index(t).unwrap()));
    let log = items::Thing::new(items::index("U05").unwrap());
    w.body(1).1.gear.pack = vec![log; items::PACK_SLOTS];
    assert!(!w.s.field().1.mark(1, true));
    w.wait(130);
    assert_eq!(has(&w), [0, 0]);
    w.body(1).1.gear.pack.truncate(items::PACK_SLOTS - 2);
    w.wait(61);
    assert_eq!(has(&w), [1, 1]);
    w.wait(130);
    assert_eq!(has(&w), [1, 1]);
}
