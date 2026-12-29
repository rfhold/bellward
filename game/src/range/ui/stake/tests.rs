use super::*;
use bellward_effects::sim::{
    Pad, Server,
    duel::{COUNT, READ},
    items,
};

fn stand() -> Server {
    let mut server = Server::village();
    let (actors, play) = server.stage();
    let at = duel::TABLE + Vec2::new(0., 2.);
    (actors[0].at, actors[0].dir) = (at - Vec2::X, Vec2::X);
    (actors[1].at, actors[1].dir) = (at + Vec2::X, Vec2::NEG_X);
    play.fighters[0].gear.pack = vec![Thing::new(items::index("A03").unwrap())];
    server.play_step([Pad::default(); 2]);
    server
}
fn send(server: &mut Server, id: usize, trade: Option<Command>) {
    let mut pads = [Pad::default(); 2];
    for (i, pad) in pads.iter_mut().enumerate() {
        pad.aim = server.snapshot().actors[1 - i].at;
    }
    pads[id].trade = trade;
    server.play_step(pads);
}
fn other(server: &mut Server, op: Op) {
    let play = server.snapshot().play.as_ref().unwrap();
    let revision = play.fighters[1].trade.revision;
    send(server, 1, Some(Command { revision, op }));
}
fn press(w: &mut Window, server: &mut Server, at: Cell, less: bool) {
    let size = Page::size(1.6);
    w.point(size, cell(size, at).middle());
    assert_eq!(w.over, Some(at));
    w.click(server.snapshot(), less);
    settle(w, server, AGAIN * 2);
}
fn settle(w: &mut Window, server: &mut Server, frames: u32) {
    for _ in 0..frames {
        let op = (w.open(server.snapshot()))
            .then(|| w.tick(server.snapshot()))
            .flatten();
        send(server, 0, op);
    }
}

#[test]
fn clicks_lead_from_a_word_to_the_ring() {
    let mut server = stand();
    assert_eq!(rival(server.snapshot()), Some(1));
    let mut w = Window::new(server.snapshot(), 1);
    settle(&mut w, &mut server, AGAIN * 2);
    assert!(deal(server.snapshot(), 1).is_none(), "nothing unasked");
    press(&mut w, &mut server, Cell::Button, false);
    other(&mut server, Op::Accept);
    press(&mut w, &mut server, Cell::Pack(0), false);
    press(&mut w, &mut server, Cell::Button, false);
    let now = |s: &Server| deal(s.snapshot(), 1).unwrap().clone();
    assert_eq!(now(&server).terms, Some(Rules::default()));
    assert!(now(&server).theirs.worn.is_some());
    // Two clicks before the first has arrived.
    let size = Page::size(1.6);
    w.point(size, cell(size, Cell::Rule(3)).middle());
    w.click(server.snapshot(), false);
    w.click(server.snapshot(), false);
    press(&mut w, &mut server, Cell::Rule(1), false);
    let rules = Rules {
        magic: false,
        minutes: 5,
        ..Rules::default()
    };
    assert_eq!(now(&server).terms, Some(rules));
    assert_eq!(step(server.snapshot(), 1).1, None, "still to be read");
    settle(&mut w, &mut server, READ);
    press(&mut w, &mut server, Cell::Button, false);
    assert!(now(&server).mine.agreed);
    other(&mut server, Op::Duel);
    let s = server.snapshot();
    let duel = s.play.as_ref().unwrap().duel.as_ref().unwrap();
    assert!(duel.count > COUNT - 10);
    assert_eq!(goods(duel.stake.iter().flatten()), "Steel side sword");
    assert!(!w.open(s));
}
#[test]
fn a_refused_word_is_not_repeated_for_ever() {
    let mut server = stand();
    let mut w = Window::new(server.snapshot(), 1);
    press(&mut w, &mut server, Cell::Button, false);
    other(&mut server, Op::Accept);
    let rules = Some(Rules {
        minutes: 99,
        ..Rules::default()
    });
    w.wishes.push_back(Op::Terms { rules });
    settle(&mut w, &mut server, AGAIN * (TRIES + 2));
    assert!(w.wishes.is_empty());
    assert_eq!(deal(server.snapshot(), 1).unwrap().terms, None);
}
#[test]
fn the_window_fits_the_page() {
    for ratio in [1.25, 1.6, 2.4] {
        let size = Page::size(ratio);
        let b = frame(size);
        assert!(b.x >= 0. && b.y >= 0. && b.x + b.w <= size.x && b.y + b.h <= size.y);
        let last = cell(size, Cell::Rule(3));
        assert!(last.x + last.w <= b.x + b.w - 12. && last.y + last.h < table(b) - 26.);
        assert!(cell(size, Cell::Worn(11)).y + CELL < cell(size, Cell::Rule(0)).y - 14.);
        assert!(cell(size, Cell::Theirs(0)).y + CELL < cell(size, Cell::Button).y);
    }
}
