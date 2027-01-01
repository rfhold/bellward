//! Helpers that a boss or the brood staff calls must be on every window near them.
use super::*;
use crate::sim::beasts::{Boss, Button};
use std::collections::HashMap;

/// Owner, kind, height and age, and the place.
type Seen = (usize, Boss, f32, u32, Vec2);

fn seen(s: &Snapshot) -> Vec<Seen> {
    let all = &s.play.as_ref().unwrap().summons;
    all.iter()
        .map(|h| (h.owner, h.kind, h.lift, h.age, h.at))
        .collect()
}

/// A window draws a straight line between two pictures. If a helper that walks 5 m/s stops half way,
/// the line is off by a quarter of the way, here with one picture lost: 6 ticks.
const OFF: f32 = 5. * 6. / 60. / 4. + 0.001;

/// What the window holds was so on the server when the helpers were as old as they are shown.
fn agree(window: &Snapshot, world: &HashMap<u32, Vec<Seen>>) {
    for (owner, kind, lift, age, at) in seen(window) {
        let then = world.get(&age).unwrap_or_else(|| {
            let ages: Vec<_> = world
                .keys()
                .min()
                .into_iter()
                .chain(world.keys().max())
                .collect();
            panic!("{kind:?} {age} ticks old, the world had {ages:?}")
        });
        assert!(
            then.iter().any(|h| {
                (h.0, h.1) == (owner, kind) && (h.2 - lift).abs() < 0.01 && h.4.distance(at) < OFF
            }),
            "{kind:?} at {at}, {age} ticks old, but {then:?}"
        );
    }
}

fn note(world: &mut HashMap<u32, Vec<Seen>>, s: &Snapshot) {
    for h in seen(s) {
        world.entry(h.3).or_default().push(h);
    }
}

#[test]
fn helpers_of_the_brood_staff_are_on_every_window_near_them() {
    if !apart("helpers::helpers_of_the_brood_staff_are_on_every_window_near_them") {
        return;
    }
    let [_, elm, fir] = found();
    let mut island = Island::open();
    let mut a = island.enter(&elm).unwrap();
    let mut b = island.enter(&fir).unwrap();
    let (i, j) = (a.id(), b.id());
    island.s.equip(i, "E05");
    let swing = Pad {
        aim: START - Vec2::X * 2.,
        ground: START - Vec2::X * 2.,
        action: Some(Action::Staff),
        ..Pad::default()
    };
    let mut world = HashMap::new();
    let mut called = 0;
    island.until(|g| {
        a.send(if called == 0 { swing } else { Pad::default() });
        b.send(Pad::default());
        called = called.max(seen(g.s.snapshot()).len());
        called > 0
    });
    assert_eq!(called, 2);
    // Both windows get both of them, and neither calls any by itself.
    let start = island.s.snapshot().tick;
    let mut most = [0; 2];
    let mut steps: Vec<(u32, Vec2)> = vec![];
    let mut health = vec![b.s.snapshot().actors[j].hp];
    while island.s.snapshot().tick < start + 120 {
        note(&mut world, island.s.snapshot());
        health.push(island.s.snapshot().actors[j].hp);
        for (w, most) in [&mut a, &mut b].into_iter().zip(&mut most) {
            w.send(Pad::default());
            *most = (*most).max(seen(w.s.snapshot()).len());
            agree(w.s.snapshot(), &world);
        }
        // Only the world wounds.
        assert!(health.contains(&b.s.snapshot().actors[j].hp));
        if let Some(h) = seen(b.s.snapshot()).first() {
            steps.push((h.3, h.4));
        }
        island.tick();
        thread::park_timeout(Duration::from_millis(3));
    }
    assert_eq!(most, [2, 2]);
    // They walk 5 m/s and never jump.
    for w in steps.windows(2) {
        let ticks = w[1].0.saturating_sub(w[0].0) as f32;
        assert!(w[1].0 >= w[0].0, "younger: {w:?}");
        assert!(w[0].1.distance(w[1].1) <= ticks * 5. / 60. + 0.02, "{w:?}");
    }
    assert!(health[health.len() - 1] < health[0], "nobody was bitten");

    // Whoever goes far away has none, and has them again on the way back.
    let home = island.s.snapshot().actors[j].at;
    island.s.stage().0[j].at = CRATER + vec2(86., 0.);
    island.until(|_| {
        b.send(Pad::default());
        seen(b.s.snapshot()).is_empty()
    });
    assert_eq!(seen(island.s.snapshot()).len(), 2);
    island.s.stage().0[j].at = home;
    island.until(|_| {
        b.send(Pad::default());
        seen(b.s.snapshot()).len() == 2
    });

    // So has whoever comes late.
    drop(b);
    island.until(|g| g.seat(j).unwrap().connection.is_none());
    let p = island.s.snapshot().actors[i];
    island.s.stage().1.brood_staff(i, &p);
    let mut b = island.enter(&fir).unwrap();
    b.send(Pad::default());
    assert_eq!(seen(b.s.snapshot()).len(), 2);

    // They end with their owner.
    island.s.stage().0[i].hp = 0.;
    island.until(|_| {
        a.send(Pad::default());
        b.send(Pad::default());
        seen(a.s.snapshot()).is_empty() && seen(b.s.snapshot()).is_empty()
    });
    assert!(seen(island.s.snapshot()).is_empty());
}

/// A boss that is led calls helpers of this kind.
fn call(kind: Beast, button: Button) -> Server {
    let mut s = Server::river(&[person(0), person(1)]);
    s.become_beast(kind);
    s.stage().0[1].at = START + Vec2::X * 9.;
    for tick in 0..600 {
        s.play_step(vec![
            Pad {
                aim: START + Vec2::X * 9.,
                ground: START + Vec2::X * 9.,
                press: (tick % 30 == 0).then_some(button),
                ..Pad::default()
            },
            Pad::default(),
        ]);
        if !seen(s.snapshot()).is_empty() {
            return s;
        }
    }
    panic!("{kind:?} calls nobody");
}

#[test]
fn every_kind_of_helper_is_in_the_picture() {
    if !apart("helpers::every_kind_of_helper_is_in_the_picture") {
        return;
    }
    found();
    let island = Island::open();
    let mut one = None;
    for (kind, button, helper, many) in [
        (Beast::Dracula, Button::Space, Boss::Bats, 3),
        (Beast::Dracula, Button::Two, Boss::Dead, 3),
        (Beast::SpiderQueen, Button::Two, Boss::Eggs, 1),
        (Beast::SpiderQueen, Button::Three, Boss::Brood, 1),
    ] {
        let mut s = call(kind, button);
        let slots = s.snapshot().play.as_ref().unwrap().fighters.len();
        let picture = |s: &Server| {
            let p = Picture::of(&island.world, s.snapshot(), 1, 0, 0, vec![]);
            let text = serde_json::to_vec(&p).unwrap();
            serde_json::from_slice::<Picture>(&text).unwrap()
        };
        let shown = |p: &Picture| {
            let mut display = Server::display(slots);
            p.put(display.screen(), &mut Bonds::default());
            seen(display.snapshot())
        };
        let told = shown(&picture(&s));
        assert_eq!(told, seen(s.snapshot()));
        assert_eq!(told.len(), many);
        assert!(told.iter().all(|h| (h.0, h.1) == (0, helper)));
        one = Some(s.snapshot().play.as_ref().unwrap().summons[0].clone());

        // One whose owner nobody sees is still there. One far away, or under the ground, is not.
        s.stage().1.summons.truncate(1);
        s.stage().0[0].at = START + Vec2::X * 300.;
        let far = picture(&s);
        assert!(far.people.iter().all(|p| p.id != 0));
        assert_eq!(shown(&far).len(), 1);
        s.stage().1.summons[0].at = START + Vec2::X * 90.;
        assert!(shown(&picture(&s)).is_empty());
    }

    // As many as there can be: a full crowd, and each of them has six.
    let people = (0..130).map(person).collect::<Vec<_>>();
    let mut s = Server::crowd(32, &people);
    let size = |s: &Server| {
        let p = Picture::of(&island.world, s.snapshot(), 0, 0, 0, vec![]);
        let text = serde_json::to_vec(&p).unwrap();
        (text.len(), block::pack(&text).len())
    };
    let at = s.snapshot().actors[0].at;
    let before = size(&s);
    let one = one.unwrap();
    let all = (0..130 * 6).map(|k| {
        let mut h = one.clone();
        h.owner = k / 6;
        h.at = at + Vec2::from_angle(k as f32 * 2.4) * (k as f32).sqrt();
        h.age = k as u32 % 480;
        h
    });
    s.stage().1.summons = all.collect();
    let after = size(&s);
    println!("780 helpers, bytes as JSON and on the wire: {before:?} before, {after:?} after");
    // A quarter of what the transport takes.
    assert!(after.0 > before.0 && after.0 < 1024 * 1024);
}

/// Pictures come every few ticks, or fail to come. Between them helpers walk on evenly.
#[test]
fn helpers_walk_between_two_pictures() {
    if !apart("helpers::helpers_walk_between_two_pictures") {
        return;
    }
    found();
    let island = Island::open();
    let mut s = call(Beast::Dracula, Button::Two);
    let first = s.snapshot().tick;
    let birth = first - seen(s.snapshot())[0].3;
    let slots = s.snapshot().play.as_ref().unwrap().fighters.len();
    let from = START + Vec2::X * 3.;
    let mut history = VecDeque::new();
    let state = s.screen();
    let called = std::mem::take(&mut state.play.as_mut().unwrap().summons);
    state.tick = first - 3;
    history.push_back(Arc::new(Picture::of(&island.world, state, 1, 0, 0, vec![])));
    state.play.as_mut().unwrap().summons = called;
    for tick in [first, first + 3, first + 9] {
        let state = s.screen();
        state.tick = tick;
        for (k, h) in state.play.as_mut().unwrap().summons.iter_mut().enumerate() {
            h.age = tick - birth;
            h.at = from + vec2((tick - first) as f32 / 24., k as f32);
        }
        history.push_back(Arc::new(Picture::of(&island.world, state, 1, 0, 0, vec![])));
    }
    let mut display = Server::display(slots);
    history
        .back()
        .unwrap()
        .put(display.screen(), &mut Bonds::default());
    let mut shown = first;
    for past in 0..=9 {
        let state = display.screen();
        state.tick = first + past + 6;
        shown = window::draw_others(&history, shown, state);
        assert_eq!(shown, first + past);
        let now = seen(state);
        assert_eq!(now.len(), 3);
        for (k, h) in now.iter().enumerate() {
            let at = from + vec2(past as f32 / 24., k as f32);
            assert!(h.4.distance(at) < 0.001, "{past}: {h:?}");
            assert_eq!(h.3, shown - birth);
        }
    }
    // Until the first picture that has them nobody sees them.
    let state = display.screen();
    state.tick = first;
    for at in [first - 3, first - 1] {
        assert_eq!(window::draw_others(&history, at, state), at);
        assert!(seen(state).is_empty());
    }
}
