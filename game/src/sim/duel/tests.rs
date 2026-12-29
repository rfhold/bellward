//! Two people fight for a trade, tick by tick through the whole server.
use super::{
    super::{
        Part, Spell,
        bell::{self, Pupil},
        items::ItemIndex,
        trade::{Command, Op},
    },
    *,
};
use crate::sim::{items, start::START};

const FREE: Rules = Rules {
    weapons: true,
    magic: true,
    food: false,
    minutes: 1,
};

fn thing(id: &str, count: u16) -> Thing {
    Thing {
        count,
        ..Thing::new(items::index(id).unwrap())
    }
}
fn coin() -> ItemIndex {
    items::index("Z49").unwrap()
}
/// Ash and Birch at the table with ten coins and three axes, and Cedar on a seat.
fn table() -> Server {
    let part = |name: &str, at| Part {
        name: name.into(),
        at,
        dir: Vec2::Y,
        human: 0,
        kit: vec!["A01"],
        runes: 100,
        skills: Default::default(),
    };
    let mut s = Server::river_with(
        &[
            part("Ash", TABLE + vec2(-1., 3.)),
            part("Birch", TABLE + vec2(1., 3.)),
            part("Cedar", MIDDLE + vec2(0., 6.)),
        ],
        |_| false,
    );
    let play = s.stage().1;
    play.fighters[0].gear.pack = vec![thing("Z49", 10)];
    play.fighters[1].gear.pack = vec![thing("T01", 1), thing("Y01", 1)];
    rest(&mut s, 1);
    s
}
fn rest(s: &mut Server, ticks: u32) {
    for _ in 0..ticks {
        s.play_step([Pad::default(); 3]);
    }
}
fn send(s: &mut Server, id: usize, op: Op) {
    let revision = f(s, id).trade.revision;
    let mut pads = [Pad::default(); 3];
    pads[id].trade = Some(Command { op, revision });
    s.play_step(pads);
}
fn f(s: &Server, id: usize) -> &crate::sim::Fighter {
    &s.snapshot().play.as_ref().unwrap().fighters[id]
}
fn duel(s: &Server) -> Option<&Duel> {
    s.snapshot().play.as_ref().unwrap().duel.as_ref()
}
fn at(s: &Server, id: usize) -> Vec2 {
    s.snapshot().actors[id].at
}
fn hp(s: &Server, id: usize) -> f32 {
    s.snapshot().actors[id].hp
}
fn told(s: &Server, id: usize, turn: Turn) -> bool {
    f(s, id).events.iter().any(|e| *e == Event::Duel(turn))
}
/// They bet four coins against an axe.
fn bet(s: &mut Server, rules: Rules) {
    let life = f(s, 1).life;
    send(s, 0, Op::Invite { who: 1, life });
    send(s, 1, Op::Accept);
    send(s, 0, Op::Offer { slot: 0, count: 4 });
    send(s, 1, Op::Offer { slot: 0, count: 1 });
    send(s, 0, Op::Terms { rules: Some(rules) });
    assert_eq!(f(s, 1).trade.deal.as_ref().unwrap().terms, Some(rules));
}
fn called(rules: Rules) -> Server {
    let mut s = table();
    bet(&mut s, rules);
    rest(&mut s, READ);
    send(&mut s, 0, Op::Duel);
    assert!(duel(&s).is_none());
    send(&mut s, 1, Op::Duel);
    assert!(duel(&s).is_some(), "{}", f(&s, 1).trade.note);
    s
}
fn begun(rules: Rules) -> Server {
    let mut s = called(rules);
    rest(&mut s, COUNT);
    assert!(duel(&s).unwrap().fights());
    s
}
fn has(s: &Server, id: usize, item: &str) -> u16 {
    let item = items::index(item).unwrap();
    let f = f(s, id);
    let all = f.gear.pack.iter().chain(&f.trade.owed);
    all.filter(|t| t.item == item).map(|t| t.count).sum()
}
fn blow(s: &mut Server, by: usize, target: usize, damage: f32) -> f32 {
    let hp = hp(s, target);
    let left = s.stage().1.hostile(by, target, hp, damage);
    s.stage().0[target].hp -= left;
    left
}

#[test]
fn the_winner_gets_both_sides_and_nobody_is_hurt_by_it() {
    let mut s = table();
    s.stage().0[1].hp = 60.;
    let marks = (f(&s, 0).reputation, f(&s, 1).reputation);
    bet(&mut s, FREE);
    // The stakes are there for both to read before anybody can agree.
    send(&mut s, 0, Op::Duel);
    assert!(!f(&s, 0).trade.deal.as_ref().unwrap().mine.agreed);
    rest(&mut s, READ);
    send(&mut s, 0, Op::Duel);
    send(&mut s, 1, Op::Duel);
    assert_eq!((has(&s, 0, "Z49"), has(&s, 1, "T01")), (6, 0));
    assert!(told(&s, 0, Turn::Called) && told(&s, 1, Turn::Called));
    assert!(at(&s, 0).distance(MIDDLE - Vec2::X * MARK) < 0.1);
    assert!(at(&s, 1).distance(MIDDLE + Vec2::X * MARK) < 0.1);
    assert!(hp(&s, 1) >= 100.);
    // Cedar sat in the way.
    assert!(at(&s, 2).distance(MIDDLE) > LINE);
    // Nobody moves or strikes before the start.
    let run = Pad {
        movement: Vec2::X,
        ..Pad::default()
    };
    for _ in 0..COUNT - 2 {
        s.play_step([run, Pad::default(), Pad::default()]);
    }
    assert!(at(&s, 0).distance(MIDDLE - Vec2::X * MARK) < 0.1);
    assert_eq!(blow(&mut s, 0, 1, 20.), 0.);
    rest(&mut s, 2);
    assert_eq!(blow(&mut s, 0, 1, 20.), 20.);
    assert_eq!(blow(&mut s, 2, 1, 20.), 0.);
    blow(&mut s, 0, 1, 500.);
    assert_eq!(hp(&s, 1), 1.);
    rest(&mut s, 1);
    assert!(duel(&s).is_none());
    assert!(told(&s, 0, Turn::Won) && told(&s, 1, Turn::Lost));
    assert_eq!(hp(&s, 1), 60.);
    assert!(at(&s, 0).distance(GATE) < 4. && at(&s, 1).distance(GATE) < 4.);
    rest(&mut s, 2);
    assert!(f(&s, 0).trade.owed.is_empty());
    assert_eq!((has(&s, 0, "Z49"), has(&s, 0, "T01")), (10, 1));
    assert_eq!((has(&s, 1, "Z49"), has(&s, 1, "Y01")), (0, 1));
    assert_eq!(marks, (f(&s, 0).reputation, f(&s, 1).reputation));
    assert!(s.snapshot().play.as_ref().unwrap().graves.is_empty());
}

#[test]
fn a_change_takes_back_what_was_agreed() {
    let mut s = table();
    bet(&mut s, FREE);
    let agreed = |s: &Server, id| f(s, id).trade.deal.as_ref().unwrap().mine.agreed;
    let first = |s: &mut Server| {
        rest(s, READ);
        send(s, 0, Op::Duel);
        assert!(agreed(s, 0), "{}", f(s, 0).trade.note);
    };
    first(&mut s);
    send(&mut s, 1, Op::Offer { slot: 1, count: 1 });
    assert!(!agreed(&s, 0));
    send(&mut s, 1, Op::Duel);
    assert!(!agreed(&s, 1), "too early to have read it");
    first(&mut s);
    let other = Rules {
        magic: false,
        ..FREE
    };
    send(&mut s, 1, Op::Terms { rules: Some(other) });
    assert!(!agreed(&s, 0));
    first(&mut s);
    // Birch puts down the sword that Ash has seen.
    let seen = |s: &Server| f(s, 0).trade.deal.as_ref().unwrap().theirs.worn.unwrap();
    assert!(seen(&s)[0].is_some());
    s.stage().1.fighters[1].gear.worn[0] = None;
    rest(&mut s, 1);
    assert!(!agreed(&s, 0) && seen(&s)[0].is_none());
    // Nobody can take a duel for a trade.
    send(&mut s, 0, Op::Confirm);
    assert!(!f(&s, 0).trade.deal.as_ref().unwrap().mine.confirmed);
    send(&mut s, 0, Op::Terms { rules: None });
    send(&mut s, 0, Op::Confirm);
    send(&mut s, 1, Op::Confirm);
    assert_eq!(has(&s, 0, "T01"), 1);
    assert!(duel(&s).is_none());
}

#[test]
fn it_is_arranged_at_the_table_only() {
    let mut s = table();
    for (id, x) in [(0, -1.), (1, 1.)] {
        s.stage().0[id].at = START + vec2(x, 0.);
    }
    rest(&mut s, 1);
    let life = f(&s, 1).life;
    send(&mut s, 0, Op::Invite { who: 1, life });
    send(&mut s, 1, Op::Accept);
    send(&mut s, 0, Op::Terms { rules: Some(FREE) });
    let deal = f(&s, 0).trade.deal.as_ref();
    assert!(deal.unwrap().terms.is_none(), "{}", f(&s, 0).trade.note);
    // No minutes, no duel.
    let mut s = table();
    let life = f(&s, 1).life;
    send(&mut s, 0, Op::Invite { who: 1, life });
    send(&mut s, 1, Op::Accept);
    let rules = Some(Rules { minutes: 0, ..FREE });
    send(&mut s, 0, Op::Terms { rules });
    assert!(f(&s, 0).trade.deal.as_ref().unwrap().terms.is_none());
    // Nor a pupil.
    let mut s = table();
    bet(&mut s, FREE);
    s.stage().1.fighters[1].pupil = Some(Pupil::new(true));
    assert!(open(s.snapshot(), [0, 1]).is_err());
    assert!(!bell::inside(MIDDLE));
}

#[test]
fn who_walks_out_loses_and_who_is_thrown_out_comes_back() {
    let mut s = begun(FREE);
    s.stage().0[0].at = MIDDLE - Vec2::X * (LINE + 0.3);
    s.stage().0[0].velocity = Vec2::X * -6.;
    rest(&mut s, 1);
    assert!(duel(&s).is_some());
    assert!(at(&s, 0).distance(MIDDLE) < LINE);
    // On its own feet.
    s.stage().0[0].velocity = Vec2::ZERO;
    let run = Pad {
        movement: Vec2::NEG_X,
        ..Pad::default()
    };
    for _ in 0..240 {
        if duel(&s).is_some() {
            s.play_step([run, Pad::default(), Pad::default()]);
        }
    }
    assert!(duel(&s).is_none());
    rest(&mut s, 2);
    assert_eq!((has(&s, 1, "Z49"), has(&s, 1, "T01")), (4, 1));
    assert_eq!(has(&s, 0, "Z49"), 6);
}

#[test]
fn time_ends_it_without_a_winner() {
    let mut s = begun(FREE);
    s.stage().1.duel.as_mut().unwrap().left = 2;
    rest(&mut s, 2);
    assert!(told(&s, 0, Turn::Drawn) && told(&s, 1, Turn::Drawn));
    rest(&mut s, 2);
    assert_eq!((has(&s, 0, "Z49"), has(&s, 1, "T01")), (10, 1));
}

#[test]
fn who_leaves_the_world_loses_but_not_before_the_start() {
    let mut s = called(FREE);
    s.forfeit(0);
    assert_eq!((has(&s, 0, "Z49"), has(&s, 1, "T01")), (10, 1));
    let mut s = begun(FREE);
    s.leave(0);
    assert_eq!((has(&s, 1, "Z49"), has(&s, 1, "T01")), (4, 1));
    // Nothing is there twice.
    let coins = (f(&s, 0).gear.pack.iter()).filter(|t| t.item == coin());
    assert!(coins.map(|t| t.count).sum::<u16>() <= 6);
}

#[test]
fn the_rules_bind_the_hands() {
    let bare = Rules {
        weapons: false,
        magic: false,
        ..FREE
    };
    let mut pad = Pad {
        action: Some(Action::Cast(Spell::Fire)),
        own: Some(0),
        ring: Some(0),
        quaff: true,
        pickup: true,
        drop: true,
        pick: Some(Pick::Drink(coin())),
        ..Pad::default()
    };
    bare.allow(&mut pad);
    assert_eq!(format!("{pad:?}"), format!("{:?}", Pad::default()));
    for (action, rules, may) in [
        (Action::Sword, bare, false),
        (Action::Sword, FREE, true),
        (Action::Punch, bare, true),
        (Action::Block, bare, true),
        (Action::Cast(Spell::Fire), FREE, true),
    ] {
        let mut pad = Pad {
            action: Some(action),
            ..Pad::default()
        };
        rules.allow(&mut pad);
        assert_eq!(pad.action.is_some(), may, "{action:?} {rules:?}");
    }
}

#[test]
fn a_full_pack_leaves_the_prize_with_the_steward() {
    let mut s = begun(FREE);
    let full = vec![thing("A01", 1); items::PACK_SLOTS];
    s.stage().1.fighters[0].gear.pack = full;
    blow(&mut s, 0, 1, 500.);
    rest(&mut s, 3);
    assert_eq!(f(&s, 0).trade.owed.len(), 2);
    s.stage().1.fighters[0].gear.pack.truncate(5);
    rest(&mut s, 1);
    assert!(f(&s, 0).trade.owed.is_empty());
    assert_eq!((has(&s, 0, "Z49"), has(&s, 0, "T01")), (4, 1));
}

#[test]
fn guests_on_the_seats_are_safe() {
    let mut s = table();
    let seat = MIDDLE + Vec2::from_angle(-1.) * 13.5;
    for id in [0, 1] {
        s.stage().0[id].at = seat + Vec2::X * id as f32;
    }
    rest(&mut s, 1);
    assert_eq!(blow(&mut s, 0, 1, 20.), 0.);
    let play = s.snapshot().play.as_ref().unwrap();
    assert!(play.parted(0, 1, false) && !play.parted(0, 1, true));
}

#[test]
fn death_leaves_the_chest_and_the_name() {
    let mut s = table();
    let play = s.stage().1;
    play.fighters[0].trade.chest = vec![thing("Z49", 7)];
    play.fighters[0].trade.owed = vec![thing("T01", 1)];
    play.fighters[0].reputation = -2;
    s.stage().1.fighters[0].gear.pack = vec![thing("A01", 1); items::PACK_SLOTS];
    s.stage().0[0].hp = 0.;
    // The body is laid down anew here.
    s.bury(0);
    rest(&mut s, 1);
    assert!(f(&s, 0).ghost.is_some());
    assert_eq!(f(&s, 0).trade.chest, vec![thing("Z49", 7)]);
    assert_eq!(f(&s, 0).reputation, -2);
}

#[test]
fn both_see_each_other_from_their_marks() {
    assert!(
        (Vec2::X * MARK * 2.)
            .abs()
            .cmple(crate::bots::PICTURE)
            .all()
    );
}
