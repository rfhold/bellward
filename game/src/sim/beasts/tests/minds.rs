//! What hunters, the thief and the stubborn one do of their own will.
use super::super::{
    Temper,
    mind::{Mind, Scene, Wish, think},
};
use super::*;
use crate::sim::{
    ails::{Ail, Bout},
    items::{Gear, Loose},
    land::{self, POND},
    play::{Natural, Play, Touch},
};
use std::collections::BTreeSet;

#[path = "hooves.rs"]
mod hooves;

/// People who do as they are told, and behind them in the list wild mobs of one kind.
struct Wild {
    s: Server,
    /// The keys of the people.
    pads: Vec<Pad>,
}
impl Wild {
    /// On the small field without trees and rocks. Everybody looks along X at first.
    fn new(people: &[Vec2], kind: Beast, mobs: &[Vec2]) -> Self {
        let all = people.iter().chain(mobs);
        let all: Vec<_> = all.map(|at| part("One", *at, &["A01"])).collect();
        let mut s = Server::crowd(5, &all);
        bare(&mut s, None);
        Self::of(s, people.len(), kind, mobs.len())
    }
    fn of(mut s: Server, people: usize, kind: Beast, mobs: usize) -> Self {
        s.loose(kind, &(people..people + mobs).collect::<Vec<_>>());
        let pads = vec![Pad::default(); people];
        Self { s, pads }
    }
    fn tick(&mut self) {
        // None of the people falls, and whoever lies stays there.
        for i in 0..self.pads.len() {
            let p = &mut self.stage().0[i];
            p.hp = if p.hp > 0. { 100. } else { 0. };
        }
        self.s.play_step(self.pads.clone());
    }
    fn wait(&mut self, ticks: usize) {
        (0..ticks).for_each(|_| self.tick());
    }
    fn howl(&mut self, aim: Vec2) -> Option<usize> {
        assert!(self.stage().1.mark(0, true));
        self.pads[0].pick = Some(items::Pick::Possess(Some(2)));
        self.tick();
        assert_eq!(self.s.snapshot().leads(0), 2);
        self.pads[0] = Pad {
            aim,
            press: Some(Button::Space),
            ..Default::default()
        };
        assert!(self.until(120, |w| w.act(2) == Some("howl")));
        self.pads[0].press = None;
        assert!(self.until(180, |w| w.play().cries.iter().any(|c| c.by == 2)));
        assert!(!self.fights(2));
        self.play().cries.iter().find(|c| c.by == 2).unwrap().foe
    }
    /// Goes on until this is so. False if it takes longer than that.
    fn until(&mut self, most: usize, done: impl Fn(&Self) -> bool) -> bool {
        (0..most).any(|_| {
            self.tick();
            done(self)
        })
    }
    /// Access that takes no time. After `Server::stage` a tick is over, and thoughts would be left out.
    fn stage(&mut self) -> (&mut Vec<Actor>, &mut Play) {
        let s = &mut self.s.state;
        let play = s.play.as_mut().unwrap();
        play.land.crowd = None;
        (&mut s.actors, play)
    }
    fn play(&self) -> &Play {
        self.s.snapshot().play.as_ref().unwrap()
    }
    fn at(&self, id: usize) -> Vec2 {
        self.s.snapshot().actors[id].at
    }
    fn seat(&mut self, id: usize, at: Vec2) {
        let (actors, play) = self.stage();
        actors[id].at = at;
        play.fighters[id].previous_at = at;
    }
    /// Walks around the mob in this distance.
    fn around(&mut self, id: usize, middle: Vec2, ring: f32) {
        let off = self.at(id) - middle;
        let out = off.normalize_or(Vec2::X);
        let way = out.perp() + out * (ring - off.length()).clamp(-1., 1.);
        self.pads[id].movement = way.normalize_or(Vec2::X);
    }
    /// Puts these things into their hands.
    fn arm(&mut self, id: usize, kit: &[&str]) {
        let mut gear = Gear::default();
        for name in kit {
            gear.equip(items::index(name).unwrap());
        }
        self.stage().1.fighters[id].gear = gear;
    }
    fn mob(&self, id: usize) -> &Animal {
        self.play().fighters[id].beast.as_ref().unwrap()
    }
    fn mind(&self, id: usize) -> &Mind {
        self.mob(id).mind.as_ref().unwrap()
    }
    /// Whom it goes for.
    fn foe(&self, id: usize) -> Option<usize> {
        match self.mind(id).wish {
            Wish::Fight(foe) => Some(foe),
            _ => None,
        }
    }
    fn fights(&self, id: usize) -> bool {
        self.foe(id).is_some()
    }
    fn runs(&self, id: usize) -> bool {
        matches!(self.mind(id).wish, Wish::Flee(..))
    }
    /// The move that it makes now.
    fn act(&self, id: usize) -> Option<&'static str> {
        self.mob(id).current().map(|m| m.name)
    }
    /// With what this one has just hurt that one.
    fn blow(&self, by: usize, id: usize) -> Option<Action> {
        let mut all = self.play().touches.iter();
        let blow = all.find(|t| t.by == by && t.id == id && t.amount > 0.);
        blow.map(|t| t.with)
    }
    /// This one hurts that one a little, from wherever they are.
    fn hurt(&mut self, by: usize, id: usize) {
        self.stage().1.touches.push(Touch {
            by,
            id,
            with: Action::Punch,
            amount: 1.,
        });
    }
    fn held(&self, id: usize) -> bool {
        self.play().fighters[id].ails.has(Ail::Hold)
    }
    /// Nothing holds or poisons them any longer.
    fn free(&mut self, id: usize) {
        self.stage().1.fighters[id].ails = Default::default();
    }
}
/// Takes the things, rocks and trees off the small field, all but this tree.
pub(super) fn bare(s: &mut Server, tree: Option<Vec2>) {
    let (actors, play) = s.stage();
    play.items.clear();
    let goes = |a: &&mut Actor| a.kind.rooted() && Some(a.at) != tree;
    for a in actors.iter_mut().filter(goes) {
        (a.kind, a.hp) = (Body::Gone, 0.);
    }
}
#[test]
fn wings_bear_leaves_distant_characters_alone_then_roars_and_attacks() {
    let at = vec2(0., 12.);
    let mut w = Wild::new(&[at + Vec2::X * 8.], Beast::Bear, &[at]);
    assert!(!w.until(60, |w| w.fights(1)));
    w.seat(0, w.at(1) + Vec2::X * 2.);
    let mut moves = BTreeSet::new();
    for _ in 0..1200 {
        w.tick();
        if w.play().fighters[0].ails.has(Ail::Falter) {
            moves.insert("roar");
        }
        match w.blow(1, 0) {
            Some(Action::Natural(Natural::Bite)) => {
                moves.insert("bite");
            }
            Some(Action::Natural(Natural::Paw)) => {
                moves.insert("swipe");
            }
            _ => {}
        }
    }
    assert_eq!(moves, BTreeSet::from(["bite", "roar", "swipe"]));
}

#[test]
fn wings_birds_fly_from_people_and_an_owl_dives_in_defense() {
    let at = vec2(0., 12.);
    for kind in [Beast::Pigeon, Beast::Parrot, Beast::Owl] {
        let mut w = Wild::new(&[at + Vec2::X * 2.], kind, &[at]);
        assert!(w.until(150, |w| w.mob(1).place == Place::Air), "{kind:?}");
    }
    let mut w = Wild::new(&[at + Vec2::X * 2.], Beast::Owl, &[at]);
    w.hurt(0, 1);
    assert!(w.until(180, |w| w.blow(1, 0)
        == Some(Action::Natural(Natural::Talons))));
}

#[test]
fn wings_crab_defends_itself_only_after_a_hit() {
    let at = vec2(0., 12.);
    let mut w = Wild::new(&[at + Vec2::X * 1.2], Beast::Crab, &[at]);
    assert!(!w.until(60, |w| w.fights(1)));
    let mut moves = BTreeSet::new();
    for t in 0..2400 {
        if t % 60 == 0 {
            w.seat(1, at);
            w.seat(0, at + Vec2::X * 1.2);
            w.stage().0[1].hp = whole(Beast::Crab);
            w.hurt(0, 1);
        }
        w.pads[0] = Pad {
            aim: at,
            action: (t % 60 < 10).then_some(Action::Sword),
            ..Default::default()
        };
        w.tick();
        if let Some(name) = w.act(1) {
            moves.insert(name);
        }
    }
    assert_eq!(moves, BTreeSet::from(["guard", "pinch", "side step"]));
}
const SWORD: [&str; 2] = ["A01", "H01"];
const BOW: [&str; 2] = ["C01", "D01"];

#[test]
fn two_of_a_pack_go_in_and_the_others_wait() {
    let them = vec2(4., 12.);
    let pack = [vec2(-9., 0.), vec2(-8., -4.), vec2(-9., 3.), vec2(-7., -2.)];
    let mut w = Wild::new(&[them], Beast::Wolf, &pack.map(|by| them + by));
    let (mut most, mut hits, mut own) = (0, [0; 5], 0);
    // Metres to the foe of those who have waited for a second.
    let (mut ring, mut busy) = (vec![], [0; 5]);
    for t in 0..60 * 60 {
        w.tick();
        let begins = |i: usize| w.mob(i).striking().is_some_and(|t| t < 0.4);
        let goes = |i: &usize| w.fights(*i) && (w.mind(*i).fight.turn > 0 || begins(*i));
        most = most.max((1..5).filter(goes).count());
        for i in 1..5 {
            if !w.fights(i) || goes(&i) || w.act(i).is_some() {
                busy[i] = t;
            } else if t > busy[i] + 60 {
                ring.push(w.at(i).distance(w.at(0)));
            }
        }
        for t in w.play().touches.iter().filter(|t| t.amount > 0.) {
            if t.id == 0 {
                hits[t.by] += 1;
            } else {
                own += 1;
            }
        }
    }
    ring.sort_by(f32::total_cmp);
    let [close, middle] = [10, 2].map(|k| ring[ring.len() / k]);
    println!("{hits:?}, and {own} on each other, ring {close:.1} to {middle:.1} m");
    assert_eq!(most, 2);
    assert!(hits[1..].iter().all(|n| *n > 3), "{hits:?}");
    assert!(own * 10 < hits.iter().sum::<i32>(), "{own} on each other");
    assert!(close > 2.5 && (4.0..8.).contains(&middle));
}
#[test]
fn a_howl_brings_those_who_are_far_off() {
    let (them, near, far) = (vec2(17., 12.), vec2(8., 12.), vec2(-14., 12.));
    let mut w = Wild::new(&[them], Beast::Wolf, &[near, far]);
    assert!(
        w.until(300, |w| w.act(1) == Some("howl")),
        "it calls nobody"
    );
    assert!(w.until(180, |w| w.fights(2)), "nobody comes");
    assert!(w.until(900, |w| w.blow(2, 0).is_some()), "nobody helps");
    // Alone it knows nothing of somebody so far off.
    let mut w = Wild::new(&[them], Beast::Wolf, &[far]);
    assert!(!w.until(900, |w| w.fights(1)));
}
#[test]
fn a_possessed_wolf_calls_the_pack_to_its_mark() {
    let (them, near, far) = (vec2(17., 12.), vec2(8., 16.), vec2(-14., 12.));
    let leader = vec2(19., 16.);
    for aim in [leader, them] {
        let mut w = Wild::new(&[leader, them], Beast::Wolf, &[near, far]);
        assert_eq!(w.howl(aim), (aim == them).then_some(1));
        if aim == leader {
            assert!(!w.until(30, |w| w.fights(3)));
        } else {
            assert!(w.until(30, |w| w.foe(3) == Some(1)));
            assert!(w.until(900, |w| w.blow(3, 1).is_some()));
        }
    }
    let mut w = Wild::new(&[leader, them], Beast::Wolf, &[far]);
    assert_eq!(w.howl(them), None);
}
#[test]
fn spiders_find_their_own_foes() {
    let mut w = Wild::new(
        &[vec2(12., 12.)],
        Beast::Spider,
        &[vec2(5., 12.), vec2(-7., 12.)],
    );
    assert!(w.until(18, |w| w.fights(1)));
    assert!(!w.until(30, |w| w.fights(2)));
}
#[test]
fn spiders_that_see_the_same_foe_each_take_a_turn() {
    let mut w = Wild::new(
        &[vec2(6., 12.)],
        Beast::Spider,
        &[vec2(0., 9.), vec2(0., 15.)],
    );
    w.wait(30);
    for id in [1, 2] {
        assert_eq!(w.foe(id), Some(0));
        assert!(w.mind(id).fight.turn > 0);
    }
}
#[test]
fn it_lets_go_far_from_home_and_goes_back() {
    for kind in [Beast::Skeleton, Beast::Spider] {
        let Temper::Fierce(how) = &kind.row().temper else {
            unreachable!()
        };
        let (home, name) = (vec2(-17., 12.), kind.name());
        let mut w = Wild::new(&[home + Vec2::X * 6.], kind, &[home]);
        if kind.upright() {
            w.arm(1, &SWORD);
        }
        assert!(w.until(300, |w| w.fights(1)), "a {name} sees nobody");
        let mut most = 0f32;
        for t in 0..60 * 40 {
            // They walk off and nothing stops them.
            let x = (home.x + 6. + t as f32 * DT * 4.).min(19.);
            w.seat(0, vec2(x, home.y));
            w.free(0);
            w.tick();
            most = most.max(w.at(1).distance(home));
        }
        let back = w.at(1).distance(home);
        println!("a {name} goes {most:.1} m and is at {back:.1} m in the end");
        assert!((how.far - 3.0..how.far + 1.5).contains(&most), "{name}");
        assert!(back < 9. && !w.fights(1), "{name}");
    }
}
#[test]
fn a_spider_bites_whoever_its_web_holds() {
    let mut w = Wild::new(&[vec2(2., 12.)], Beast::Spider, &[vec2(-5., 12.)]);
    assert!(w.until(900, |w| w.held(0)), "it catches nobody");
    let bitten = w.until(400, |w| w.blow(1, 0).is_some() || !w.held(0));
    assert!(bitten && w.held(0), "it comes when the threads are gone");
    assert!(w.play().fighters[0].ails.has(Ail::Poison));
}
#[test]
fn a_spider_bites_as_soon_as_it_can_after_a_web() {
    let mut w = Wild::new(&[vec2(3., 12.)], Beast::Spider, &[vec2(0., 12.)]);
    assert!(w.until(180, |w| w.held(0)));
    assert!(w.until(90, |w| w.mob(1).free() && w.mob(1).rest == 0));
    assert!(w.held(0));
    assert!(
        w.until(12, |w| w.act(1) == Some("bite")),
        "it pauses after the web"
    );
}
#[test]
fn a_spider_stays_close_between_bites_while_the_threads_hold() {
    let at = vec2(0., 12.);
    let mut w = Wild::new(&[at + Vec2::X * 1.4], Beast::Spider, &[at]);
    // Find the first bite of a turn with room for another.
    for _ in 0..10 {
        assert!(w.until(600, |w| w.act(1) == Some("bite")));
        assert!(w.until(120, |w| w.mob(1).free()));
        if w.mind(1).fight.turn > 90 {
            let p = w.s.snapshot().actors[1];
            w.seat(0, p.at + p.dir * 3.);
            w.stage().1.fighters[0]
                .ails
                .give(Ail::Hold, Bout::new(120, 1, Action::Punch, 0.));
            w.wait(18);
            assert!(w.at(1).distance(w.at(0)) < 2.5, "it backs off");
            return;
        }
    }
    panic!("no second bite");
}
#[test]
fn a_spider_waits_on_its_thread_for_whoever_stops_below() {
    let mut s = Server::crowd(5, &[part("One", AT, &[]), part("Two", AT, &[])]);
    let mut trees = s.snapshot().actors.iter().filter(|a| a.kind == Body::Post);
    let fits = |a: &&Actor| a.hp > 0. && (1.0..14.).contains(&a.at.y) && a.at.x.abs() < 14.;
    let tree = trees.find(fits).expect("no tree").at;
    bare(&mut s, Some(tree));
    let side = Vec2::X * if tree.x > 0. { -1. } else { 1. };
    // It lives beside the tree and has to walk there.
    let (actors, play) = s.stage();
    for (id, at) in [(0, vec2(side.x * 19., tree.y)), (1, tree + Vec2::Y * 5.)] {
        actors[id].at = at;
        play.fighters[id].previous_at = at;
    }
    let mut w = Wild::of(s, 1, Beast::Spider, 1);
    // It may stop half a metre short. Only one spot is still under the tree then.
    let home = w.mind(1).home;
    let safe = tree + Vec2::Y * 2.;
    let edge = tree + Vec2::Y * 2.8;
    let spots = &mut std::sync::Arc::make_mut(&mut w.stage().1.herds)[home].spots;
    *spots = vec![edge; 8];
    spots.push(safe);
    assert!(w.until(1200, |w| matches!(w.mind(1).wish, Wish::Go(_))));
    assert_eq!(w.mind(1).wish, Wish::Go(safe));
    let up = |w: &Wild| w.mob(1).place == Place::Thread && w.s.snapshot().actors[1].lift > 2.;
    assert!(w.until(60 * 60, up), "it stays on the ground");
    w.seat(0, w.at(1) + side * 5.);
    assert!(!w.until(300, |w| w.fights(1)), "it shows itself");
    assert!(up(&w));
    w.seat(0, w.at(1) + side * 1.5);
    let drops = |w: &Wild| w.blow(1, 0) == Some(Action::Natural(Natural::Slam));
    assert!(w.until(120, drops), "nothing drops on them");
}
#[test]
fn a_crocodile_lunges_from_the_water_and_holds_on() {
    let them = POND + Vec2::X * 7.;
    assert_eq!(land::depth(them), 0.);
    let mut w = Wild::new(&[them], Beast::Crocodile, &[them - Vec2::X * 4.5]);
    let (mut acts, mut held) = (BTreeSet::new(), 0);
    for t in 0..60 * 60 {
        if t % 360 == 0 {
            w.free(0);
            w.seat(0, them);
        }
        w.tick();
        acts.extend(w.act(1));
        held += usize::from(w.held(0));
    }
    println!("{acts:?}, held for {held} ticks");
    assert!(acts.contains("lunge") && acts.contains("roll"), "{acts:?}");
    assert!(held > 300, "{held}");
}
#[test]
fn a_crocodile_hides_in_the_water_from_what_they_throw() {
    let mut w = Wild::new(&[POND + Vec2::X * 11.], Beast::Crocodile, &[POND]);
    w.wait(30);
    w.hurt(0, 1);
    let under = |w: &Wild| w.mob(1).place == Place::Under;
    assert!(w.until(240, under), "it stays up");
    // No shallows to force it up.
    for _ in 0..600 {
        w.seat(1, POND);
        w.tick();
        if !under(&w) {
            return;
        }
    }
    panic!("it never comes up");
}
#[test]
fn a_skeleton_raises_its_shield_when_somebody_strikes() {
    let raised = |strikes: bool| {
        let them = vec2(0., 12.);
        let mut w = Wild::new(&[them], Beast::Skeleton, &[them - Vec2::X * 1.4]);
        w.arm(1, &SWORD);
        let (mut up, mut times) = (false, 0);
        for t in 0..60 * 40 {
            w.stage().0[1].hp = whole(Beast::Skeleton);
            let there = w.at(1);
            w.pads[0] = Pad {
                aim: there,
                ground: there,
                action: (strikes && t % 60 < 10).then_some(Action::Sword),
                ..Default::default()
            };
            w.tick();
            let block = w.play().fighters[1].gesture.action == Some(Action::Block);
            times += usize::from(block && !up);
            up = block;
        }
        times
    };
    let (quiet, threatened) = (raised(false), raised(true));
    println!("{quiet} times without a stroke, {threatened} times with 40");
    assert!(quiet == 0 && threatened > 5);
}
#[test]
fn a_skeleton_with_a_bow_shoots_and_keeps_its_distance() {
    let mut w = Wild::new(&[vec2(2., 12.)], Beast::Skeleton, &[vec2(-5., 12.)]);
    w.arm(1, &BOW);
    let flies = |w: &Wild| w.play().arrows.iter().any(|a| a.owner == 1);
    assert!(w.until(600, flies), "it does not shoot");
    w.seat(0, w.at(1) + Vec2::X * 2.5);
    let gap = |w: &Wild| w.at(0).distance(w.at(1));
    assert!(w.until(300, |w| gap(w) > 4.5), "it stays beside them");
}
/// Its bones may gather in deep water, where hands can hold neither sword nor bow.
#[test]
fn whoever_cannot_fight_in_the_water_comes_out() {
    for arms in [SWORD, BOW] {
        let mut w = Wild::new(&[POND + Vec2::X * 8.], Beast::Skeleton, &[POND]);
        w.arm(1, &arms);
        w.hurt(0, 1);
        let dry = |w: &Wild| land::depth(w.at(1)) < 0.3;
        assert!(!dry(&w) && w.until(900, dry), "it stays in the water");
        assert!(w.until(1200, |w| w.blow(1, 0).is_some()), "it does nothing");
    }
}
#[test]
fn a_skeleton_saves_its_arrow_until_it_can_use_its_hands() {
    for (at, shoots) in [(POND, false), (vec2(0., 12.), true)] {
        let mut w = Wild::new(&[at + Vec2::X * 7.], Beast::Skeleton, &[at]);
        w.arm(1, &BOW);
        w.tick();
        let scene = Scene::of(w.s.snapshot());
        let thought = think(1, &scene, Some(0)).unwrap();
        assert_eq!(thought.mind.wish, Wish::Fight(0));
        assert_eq!(thought.pad.press, shoots.then_some(Button::Left), "at {at}");
    }
}
#[test]
fn upright_hunters_use_their_whole_table() {
    for kind in [
        Beast::Ogre,
        Beast::Zombie,
        Beast::Ghost,
        Beast::Vampire,
        Beast::Werewolf,
        Beast::Imp,
    ] {
        let mut left: BTreeSet<_> = kind.row().moves.iter().map(|m| m.name).collect();
        for gap in [1., 5., 11.] {
            let at = vec2(-5., 12.);
            let mut w = Wild::new(&[at + Vec2::X * gap], kind, &[at]);
            for _ in 0..1800 {
                w.tick();
                if let Some(name) = w.act(1) {
                    left.remove(name);
                }
                if left.is_empty() {
                    break;
                }
            }
            if left.is_empty() {
                break;
            }
        }
        assert!(left.is_empty(), "{kind:?} did not use {left:?}");
    }
}

#[test]
fn upright_thief_takes_loot_home_and_fights_back() {
    let home = vec2(-12., 12.);
    let mut w = Wild::new(&[vec2(15., 12.)], Beast::Goblin, &[home]);
    w.stage().1.items.push(Loose {
        thing: Thing::new(items::index("A02").unwrap()),
        at: home + Vec2::X * 8.,
        lift: 0.,
    });
    assert!(w.until(8000, |w| w.mob(1).holds.is_some()
        && w.play().fighters[1].sprinting));
    assert!(w.until(1200, |w| {
        w.play().items.iter().any(|l| l.at.distance(home) < 3.)
    }));
    for (gap, name) in [(1., "stab"), (5., "throw knife")] {
        let mut w = Wild::new(&[home + Vec2::X * gap], Beast::Goblin, &[home]);
        w.hurt(0, 1);
        assert!(w.until(180, |w| w.act(1) == Some(name)), "{name}");
    }
}

#[test]
fn a_raven_carries_off_what_nobody_watches() {
    let (home, lone, watched) = (vec2(-12., 12.), vec2(-2., 12.), vec2(11., 12.));
    let mut w = Wild::new(&[vec2(13., 12.)], Beast::Raven, &[home]);
    for at in [lone, watched] {
        let thing = Thing::new(items::index("A02").unwrap());
        w.stage().1.items.push(Loose {
            thing,
            at,
            lift: 0.,
        });
    }
    let lies =
        |w: &Wild, at: Vec2, near: f32| w.play().items.iter().any(|l| l.at.distance(at) < near);
    let (mut brought, mut wants) = (false, false);
    for _ in 0..60 * 240 {
        w.tick();
        brought |= lies(&w, home, 3.);
        wants |= matches!(w.mind(1).wish, Wish::Fetch(at) if at.distance(watched) < 1.);
    }
    assert!(brought && !lies(&w, lone, 1.), "it brings nothing home");
    assert!(!wants && lies(&w, watched, 0.5));
}
#[test]
fn a_raven_killed_after_its_move_drops_what_it_stole() {
    let home = vec2(-12., 12.);
    let mut w = Wild::new(&[vec2(13., 12.)], Beast::Raven, &[home]);
    let thing = Thing::new(items::index("A02").unwrap());
    w.stage().1.items.push(Loose {
        thing: thing.clone(),
        at: vec2(-2., 12.),
        lift: 0.,
    });
    assert!(w.until(60 * 240, |w| w.mob(1).holds.is_some()));
    assert!(w.play().items.is_empty());
    // A killing blow after mob_moves, before the end of the tick.
    w.stage().0[1].hp = 0.;
    w.s.tend();
    assert!(w.mob(1).holds.is_none());
    assert_eq!(w.play().items[0].thing, thing);
    w.seat(0, Vec2::splat(80.));
    w.stage().1.fighters[1].beast.as_mut().unwrap().dead = 10000.;
    for _ in 0..120 {
        w.s.stage();
        w.s.tend();
        if w.s.snapshot().actors[1].hp > 0. {
            break;
        }
    }
    assert!(w.s.snapshot().actors[1].hp > 0.);
    assert!(w.mob(1).holds.is_none());
    assert_eq!(
        w.play().items.iter().filter(|l| l.thing == thing).count(),
        1
    );
}
#[test]
fn a_camel_leaves_passers_by_alone_and_answers_a_blow_at_either_distance() {
    let at = vec2(0., 12.);
    for distance in [1.7, 5.5] {
        let mut w = Wild::new(&[at + Vec2::X * distance], Beast::Camel, &[at]);
        w.wait(60);
        assert!(!w.fights(1));
        w.seat(0, w.at(1) + Vec2::X * distance);
        w.hurt(0, 1);
        if distance < 2. {
            assert!(w.until(300, |w| w.blow(1, 0)
                == Some(Action::Natural(Natural::Kick))));
        } else {
            assert!(w.until(300, |w| w.play().fighters[0].ails.has(Ail::Slow)));
        }
    }
}
#[test]
fn a_scorpion_waits_buried_then_emerges_to_seize_and_poison() {
    let at = vec2(0., 12.);
    let mut w = Wild::new(&[at + Vec2::X * 14.], Beast::Scorpion, &[at]);
    assert!(w.until(300, |w| w.mob(1).buried()));
    w.wait(300);
    assert!(w.mob(1).buried());
    w.seat(0, at + Vec2::X * 3.);
    assert!(w.until(100, |w| w.act(1) == Some("emerge")));
    let (mut held, mut poisoned) = (false, false);
    for _ in 0..900 {
        w.tick();
        held |= w.held(0);
        poisoned |= w.play().fighters[0].ails.has(Ail::Poison);
    }
    assert!(held && poisoned, "held: {held}, poisoned: {poisoned}");
}
#[test]
fn a_donkey_kicks_whoever_beats_it() {
    let at = vec2(0., 12.);
    let mut w = Wild::new(&[at - Vec2::X * 1.6], Beast::Donkey, &[at]);
    let mut kicks = 0;
    for t in 0..60 * 40 {
        if t % 150 == 0 {
            let p = w.s.snapshot().actors[1];
            w.seat(0, p.at - p.dir * 1.6);
            w.stage().0[1].hp = whole(Beast::Donkey);
            w.hurt(0, 1);
        }
        w.tick();
        let kick = Some(Action::Natural(Natural::Kick));
        kicks += usize::from(w.blow(1, 0) == kick);
    }
    println!("{kicks} kicks for 16 blows");
    assert!(kicks > 3, "{kicks}");
}
#[test]
fn a_donkey_turns_its_back_on_somebody_who_hits_it_in_the_face() {
    let at = vec2(0., 12.);
    let mut w = Wild::new(&[at + Vec2::X * 1.6], Beast::Donkey, &[at]);
    w.hurt(0, 1);
    assert!(w.until(300, |w| w.blow(1, 0)
        == Some(Action::Natural(Natural::Kick))));
}
#[test]
fn a_sheep_runs_from_a_spell_and_a_donkey_does_not() {
    let runs = |kind, casts: bool| {
        let mut w = Wild::new(&[vec2(5.5, 12.)], kind, &[vec2(0., 12.)]);
        w.arm(0, &["G04"]);
        w.s.endless(0, true);
        w.wait(60);
        let there = vec2(19., 12.);
        w.pads[0] = Pad {
            aim: there,
            ground: there,
            power: 1,
            action: casts.then_some(Action::Cast(Spell::Fire)),
            ..Default::default()
        };
        w.until(120, |w| w.runs(1))
    };
    assert!(runs(Beast::Sheep, true) && !runs(Beast::Sheep, false));
    assert!(!runs(Beast::Donkey, true));
}
#[test]
fn a_bray_drives_a_pack_off_for_a_moment() {
    for (kind, minds) in [(Beast::Wolf, true), (Beast::Skeleton, false)] {
        let them = vec2(4., 12.);
        let pack = [them - vec2(7., 0.), them - vec2(6., 3.)];
        let mut w = Wild::new(&[them], kind, &pack);
        w.s.become_beast(Beast::Donkey);
        let name = kind.name();
        assert!(w.until(600, |w| w.fights(1) && w.fights(2)), "{name}");
        w.pads[0].press = Some(Button::Space);
        let runs = w.until(200, |w| w.runs(1) && w.runs(2));
        assert_eq!(runs, minds, "{name}");
        w.pads[0].press = None;
        assert!(w.until(600, |w| w.fights(1) && w.fights(2)), "{name}");
    }
}
#[test]
fn a_dragon_shows_its_moves_one_after_the_other() {
    let seen = |share: f32| {
        let mut w = Wild::new(&[vec2(6., 11.)], Beast::Dragon, &[vec2(-4., 11.)]);
        let mut acts = BTreeSet::new();
        for t in 0..60 * 480 {
            w.stage().0[1].hp = whole(Beast::Dragon) * share;
            // Below it, in front of its teeth and further off.
            w.around(0, w.at(1), [2.5, 4.5, 6.][t / 300 % 3]);
            w.tick();
            acts.extend(w.act(1));
        }
        acts
    };
    let mut all = BTreeSet::from(["bite", "breath"]);
    assert_eq!(seen(1.), all);
    all.extend(["sweep", "gust"]);
    assert_eq!(seen(0.6), all);
    all.extend(["take off", "land", "dive"]);
    assert_eq!(seen(0.3), all);
}
/// Somebody hurt it on its way home, and it is not yet weak enough to show how it takes off.
#[test]
fn a_dragon_in_the_air_comes_down_to_fight() {
    let mut w = Wild::new(&[vec2(6., 11.)], Beast::Dragon, &[vec2(-4., 11.)]);
    let (actors, play) = w.stage();
    actors[1].lift = 6.;
    play.fighters[1].beast.as_mut().unwrap().place = Place::Air;
    w.hurt(0, 1);
    assert!(
        w.until(300, |w| matches!(w.act(1), Some("land" | "dive"))),
        "it makes no attack from the air"
    );
    let down = |w: &Wild| w.mob(1).place == Place::Ground && w.fights(1);
    assert!(w.until(60 * 30, down), "it circles for ever");
}
#[test]
fn a_dragon_keeps_its_gust_for_somebody_close() {
    for (gap, near) in [(4., true), (5.6, false)] {
        let at = vec2(0., 11.);
        let mut w = Wild::new(&[at + Vec2::X * gap], Beast::Dragon, &[at]);
        let mut gust = false;
        for _ in 0..60 * 60 {
            w.stage().0[1].hp = whole(Beast::Dragon) * 0.6;
            w.seat(0, w.at(1) + w.s.snapshot().actors[1].dir * gap);
            w.tick();
            gust |= w.act(1) == Some("gust");
        }
        assert_eq!(gust, near, "at {gap} m");
    }
}
#[test]
fn every_hunter_gets_at_somebody_who_stands_still() {
    let them = vec2(-9., 9.);
    let round = (0..8).map(|k| (them, them + Vec2::from_angle(k as f32 * 0.785) * 8.));
    let pond = (POND + Vec2::X * 7., POND - Vec2::X * 7.);
    for kind in [Beast::Wolf, Beast::Spider, Beast::Skeleton, Beast::Dragon] {
        for (them, from) in round.clone().chain([pond]) {
            let mut w = Wild::new(&[them], kind, &[from]);
            w.hurt(0, 1);
            let name = kind.name();
            let hits = w.until(60 * 25, |w| w.blow(1, 0).is_some());
            assert!(hits, "a {name} does nothing from {from}");
        }
    }
}
#[test]
fn a_hunter_sleeps_alone_and_wakes_in_time() {
    let mut s = Server::river(&[part("One", START, &[]), part("Two", START, &[])]);
    let far = (0..4000).map(|k| Vec2::from_angle(k as f32 * 2.4) * (90. + k as f32 * 0.01));
    let there = far.map(|by| START + by).find(|p| open(*p)).unwrap();
    let (actors, _) = s.stage();
    (actors[1].at, actors[1].lift) = (there, WORLD.stand(there, 0.));
    let mut w = Wild::of(s, 1, Beast::Wolf, 1);
    assert!(w.until(300, |w| w.mob(1).asleep), "it never sleeps");
    let at = w.at(1);
    w.seat(0, at + (START - at).normalize() * 59.);
    assert!(w.until(7, |w| !w.mob(1).asleep), "it sleeps on");
}
/// Teeth and threads go to where somebody will be.
#[test]
fn whoever_walks_straight_on_is_met() {
    for (kind, name) in [(Beast::Wolf, "pounce"), (Beast::Spider, "web")] {
        let (mut tries, mut met) = (0, 0);
        for k in 0..24 {
            // From all sides.
            let (them, off) = (vec2(-10., 8.), Vec2::from_angle(k as f32 * 0.7) * 6.);
            let mut w = Wild::new(&[them], kind, &[them + off]);
            let there = them + Vec2::X * 40.;
            w.pads[0] = Pad {
                movement: Vec2::X,
                aim: there,
                ground: there,
                ..Default::default()
            };
            w.hurt(0, 1);
            if !w.until(240, |w| w.act(1) == Some(name)) {
                continue;
            }
            tries += 1;
            met += usize::from(w.until(90, |w| match kind {
                Beast::Wolf => w.blow(1, 0).is_some(),
                _ => w.held(0),
            }));
        }
        println!("{met} of {tries} times with a {name}");
        assert!(
            tries > 12 && met * 3 > tries * 2,
            "{name}: {met} of {tries}"
        );
    }
}
/// Somebody who is always four steps ahead of it.
#[test]
fn it_gives_up_what_it_never_reaches() {
    let home = vec2(-8., 10.);
    let mut w = Wild::new(&[home + Vec2::X * 5.], Beast::Skeleton, &[home]);
    w.arm(1, &SWORD);
    assert!(w.until(300, |w| w.fights(1)), "it sees nobody");
    let (mut rest, mut most) = (0, 0);
    for t in 0..60 * 30 {
        w.seat(0, w.at(1) + Vec2::from_angle(t as f32 * 0.01) * 4.);
        w.tick();
        rest = if w.fights(1) { 0 } else { rest + 1 };
        most = most.max(rest);
    }
    assert!(most > 240, "it rests for {most} ticks");
}
#[test]
fn whoever_has_won_goes_for_the_next_one() {
    let them = [vec2(2., 11.), vec2(4., 16.)];
    let mut w = Wild::new(&them, Beast::Dragon, &[vec2(-5., 11.)]);
    assert!(w.until(300, |w| w.fights(2)), "it sees nobody");
    let first = w.foe(2).unwrap();
    w.stage().0[first].hp = 0.;
    let next = w.until(30, |w| w.foe(2) == Some(1 - first));
    assert!(next, "it lets the other one go");
}
#[test]
fn a_dragon_turns_on_everybody_who_came() {
    let at = vec2(0., 8.);
    let round = |k: usize| Vec2::from_angle(k as f32 * 2.1) * 6.;
    let mut w = Wild::new(&[0, 1, 2].map(|k| at + round(k)), Beast::Dragon, &[at]);
    let mut foes = BTreeSet::new();
    for _ in 0..60 * 120 {
        for k in 0..3 {
            w.seat(k, w.at(3) + round(k));
            w.free(k);
        }
        w.tick();
        foes.extend(w.foe(3));
    }
    assert_eq!(foes.len(), 3, "{foes:?}");
}
#[test]
fn it_goes_for_whoever_comes_close() {
    let home = vec2(-8., 10.);
    let them = [home + Vec2::X * 11., vec2(19., -19.)];
    let mut w = Wild::new(&them, Beast::Wolf, &[home]);
    assert!(w.until(200, |w| w.foe(2) == Some(0)), "it sees nobody");
    let me = w.s.snapshot().actors[2];
    w.seat(1, me.at - me.dir * 2.);
    let turns = w.until(60, |w| w.foe(2) == Some(1));
    assert!(turns, "somebody stands behind it");
}
#[test]
fn it_runs_from_whoever_hurts_it_from_too_far_off() {
    let mut w = Wild::new(&[vec2(14., 12.)], Beast::Spider, &[vec2(-10., 12.)]);
    w.wait(10);
    w.hurt(0, 1);
    assert!(w.until(30, |w| w.runs(1)), "it stands there");
}
#[test]
fn it_sees_less_behind_its_back() {
    let seen = |by: f32| {
        let mut w = Wild::new(&[vec2(by, 12.)], Beast::Wolf, &[vec2(0., 12.)]);
        w.until(30, |w| w.fights(1))
    };
    assert!(seen(10.) && !seen(-10.) && seen(-6.));
}
#[test]
fn a_wolf_cannot_see_through_a_wall() {
    // Both ends in the open, so a roof cannot hide the person either.
    let mut s = Server::river(&[part("One", START, &[]), part("Two", START, &[])]);
    let mut spots = TOWN
        .iter()
        .filter(|t| t.is_building())
        .flat_map(|t| (-12..=12).map(move |z| t.middle() + vec2(-5., z as f32)));
    let outside =
        |p| open(p) && ground::sky(p) && WORLD.room(p, 0.) && WORLD.stand(p, 0.).abs() < 0.1;
    let (from, clear) = spots
        .find_map(|p| {
            let to = p + Vec2::X * 10.;
            if !outside(p) || !outside(to) || WORLD.clear(p, to, 0.) {
                return None;
            }
            [p + Vec2::Y * 10., p - Vec2::Y * 10.]
                .into_iter()
                .find(|&q| outside(q) && WORLD.clear(p, q, 0.))
                .map(|q| (p, q))
        })
        .unwrap();
    let (actors, _) = s.stage();
    actors[1].at = from;
    actors[1].dir = Vec2::X;
    let mut w = Wild::of(s, 1, Beast::Wolf, 1);
    w.seat(0, from + Vec2::X * 10.);
    assert!(
        !w.until(18, |w| w.fights(1)),
        "it sees through the wall at {from}"
    );
    w.seat(0, clear);
    assert!(w.until(18, |w| w.fights(1)), "it sees nobody at {from}");

    for target in [from + Vec2::X * 10., clear] {
        let parts = [
            part("One", START, &[]),
            part("Two", target, &[]),
            part("Wolf", from, &[]),
        ];
        let mut w = Wild::of(Server::river(&parts), 2, Beast::Wolf, 1);
        w.seat(0, START);
        w.seat(1, target);
        w.seat(2, from);
        assert_eq!(w.howl(target), (target == clear).then_some(1));
    }
}
/// Somebody is always right behind a sheep.
#[test]
fn whoever_is_out_of_breath_runs_again() {
    let mut w = Wild::new(&[vec2(-3., 8.)], Beast::Sheep, &[vec2(0., 8.)]);
    let [_, walk, run] = Beast::Sheep.row().paces;
    let mut again = 0;
    for t in 0..60 * 40 {
        let p = w.s.snapshot().actors[1];
        w.seat(0, p.at - p.dir * 2.4);
        w.tick();
        let pace = w.s.snapshot().actors[1].locomotion.length();
        again += usize::from(t > 60 * 15 && pace > (walk + run) / 2.);
    }
    println!("it runs for {again} ticks after the first 15 s");
    assert!(again > 200, "{again}");
}
