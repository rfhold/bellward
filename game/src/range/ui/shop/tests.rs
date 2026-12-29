use super::*;
use bellward_effects::sim::{Pad, Server};

/// Somebody with coins and ore before the smith, who only does what the test tells.
fn stand() -> (Server, &'static Folk) {
    let mut server = Server::village();
    let folk = folk::find("Garrick").unwrap();
    let (actors, play) = server.stage();
    let way = (folk.looks - folk.at).normalize();
    (actors[0].at, actors[0].dir) = (folk.at + way * 2., -way);
    (actors[1].at, actors[1].dir) = (folk.at, way);
    play.fighters[1].name = folk.name.clone();
    play.fighters[1].gear = Default::default();
    folk.stock(&mut play.fighters[1]);
    play.fighters[0].gear.pack = vec![pieces(coin(), 9), pieces(items::index("Y01").unwrap(), 1)];
    server.play_step([Pad::default(); 2]);
    (server, folk)
}
fn send(server: &mut Server, id: usize, trade: Option<Command>) {
    let mut pads = [Pad::default(); 2];
    for (i, pad) in pads.iter_mut().enumerate() {
        pad.aim = server.snapshot().actors[1 - i].at;
    }
    pads[id].trade = trade;
    server.play_step(pads);
}
fn smith(server: &mut Server, op: Op) {
    let revision = server.snapshot().play.as_ref().unwrap().fighters[1]
        .trade
        .revision;
    send(server, 1, Some(Command { revision, op }));
}
fn press(w: &mut Window, server: &mut Server, at: Cell, less: bool) {
    let size = Page::size(1.6);
    w.point(size, cell(size, at).middle());
    assert_eq!(w.over, Some(at));
    w.click(server.snapshot(), less);
    settle(w, server);
}
fn settle(w: &mut Window, server: &mut Server) {
    for _ in 0..AGAIN * 2 {
        let op = w.tick(server.snapshot());
        send(server, 0, op);
    }
}

#[test]
fn clicks_buy_a_sword_and_the_button_pays_and_agrees() {
    let (mut server, folk) = stand();
    assert_eq!(keeper(server.snapshot()), Some(1));
    let mut w = Window::new(server.snapshot(), 1);
    settle(&mut w, &mut server);
    smith(&mut server, Op::Accept);
    smith(&mut server, Op::Reveal);
    let s = server.snapshot();
    let all = goods(s, 1);
    let sword = &folk.sell[0];
    assert_eq!((all[0].item, all[0].count), (sword.item, sword.stock));
    assert_eq!(step(s, 1), ("Choose something".into(), None));

    // Two clicks before the first has arrived, then one less.
    let size = Page::size(1.6);
    w.point(size, cell(size, Cell::Goods(0)).middle());
    w.click(server.snapshot(), false);
    w.click(server.snapshot(), false);
    settle(&mut w, &mut server);
    let asks = |s: &Server| wanted(&deal(s.snapshot(), 1).unwrap().mine.wants, sword.item);
    assert_eq!(asks(&server), 2);
    press(&mut w, &mut server, Cell::Goods(0), true);
    assert_eq!(asks(&server), 1);
    assert_eq!(step(server.snapshot(), 1).1, None, "nothing lies there yet");

    let slot = (server.snapshot().play.as_ref().unwrap().fighters[1]
        .gear
        .pack
        .iter())
    .position(|t| t.item == sword.item)
    .unwrap();
    smith(&mut server, Op::Offer { slot, count: 1 });
    let (item, count) = (coin(), sword.coins);
    smith(&mut server, Op::Request { item, count });
    assert_eq!(
        step(server.snapshot(), 1).0,
        format!("Pay {}", coins(count))
    );
    press(&mut w, &mut server, Cell::Button, false);
    assert_eq!(
        given(&deal(server.snapshot(), 1).unwrap().mine.offer, item),
        count
    );
    smith(&mut server, Op::Confirm);
    assert_eq!(
        step(server.snapshot(), 1),
        ("Agree".into(), Some(Op::Confirm))
    );
    press(&mut w, &mut server, Cell::Button, false);
    let pack = &server.snapshot().controlled().gear.pack;
    assert!(pack.iter().any(|t| t.item == sword.item));
    assert!(pack.iter().any(|t| t.item == item && t.count == 9 - count));
    assert!(w.traded);

    let (actors, _) = server.stage();
    actors[0].at += Vec2::splat(20.);
    assert!(!w.open(server.snapshot()));
}
#[test]
fn the_window_fits_the_page() {
    for ratio in [1.25, 1.6, 2.4] {
        let size = Page::size(ratio);
        let b = frame(size);
        assert!(b.x >= 0. && b.y >= 0. && b.x + b.w <= size.x && b.y + b.h <= size.y);
        let last = cell(size, Cell::Goods(PACK_SLOTS - 1));
        assert!(last.x + last.w <= b.x + b.w - 12. && last.y + last.h < table(b) - 26.);
        assert!(cell(size, Cell::Get(0)).y + CELL < cell(size, Cell::Button).y);
    }
}

/// The window against the script of the shop, in a saved world of its own.
#[test]
fn garrick_sells_through_the_window() {
    use bellward_effects::link::{World, sheet::Folder};
    use std::{env, fs, process::Command};
    let name = "ui::shop::tests::garrick_sells_through_the_window";
    if env::var_os("BELLWARD_WINDOW_TEST").is_none() {
        let root = env::temp_dir().join(format!("bellward-window-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let result = Command::new(env::current_exe().unwrap())
            .args(["--exact", name, "--nocapture"])
            .env("XDG_DATA_HOME", &root)
            .env("BELLWARD_WINDOW_TEST", "1")
            .status();
        fs::remove_dir_all(root).unwrap();
        assert!(result.unwrap().success());
        return;
    }
    let folder = Folder::open("Window", "test", true).unwrap();
    folk::plant(&folder, 100).unwrap();
    drop(folder);
    let (mut world, mut server) = World::open_to("Window", "test", 0, true, Some(100)).unwrap();
    let garrick = folk::find("Garrick").unwrap();
    let (actors, play) = server.stage();
    let who = (play.fighters.iter().position(|f| f.name == garrick.name)).unwrap();
    let way = (garrick.looks - garrick.at).normalize();
    (actors[0].at, actors[0].dir) = (garrick.at + way * 2., -way);
    play.fighters[0].gear.pack = vec![pieces(coin(), 9)];
    let turn = |world: &mut World, server: &mut Server, trade| {
        let mut pads = world.before(server);
        pads[0] = Pad {
            aim: server.snapshot().actors[who].at,
            trade,
            ..Pad::default()
        };
        server.play_step(pads);
        world.after(server);
    };
    for _ in 0..30 {
        turn(&mut world, &mut server, None);
    }
    let mut w = Window::new(server.snapshot(), who);
    let size = Page::size(1.6);
    let (mut clicked, sword) = (false, garrick.sell[0]);
    for tick in 0..20 * 60 {
        let s = server.snapshot();
        assert!(w.open(s), "closed at {tick}");
        if !clicked && !goods(s, who).is_empty() {
            w.point(size, cell(size, Cell::Goods(0)).middle());
            w.click(s, false);
            clicked = true;
        } else if tick % 20 == 0 && step(s, who).1.is_some() {
            w.point(size, cell(size, Cell::Button).middle());
            w.click(s, false);
        }
        let op = w.tick(s);
        turn(&mut world, &mut server, op);
        if w.traded {
            break;
        }
    }
    assert!(
        clicked && w.traded,
        "{:?}",
        server.snapshot().controlled().trade
    );
    let count = |i: usize, item| {
        let pack = &server.snapshot().play.as_ref().unwrap().fighters[i]
            .gear
            .pack;
        let same = pack.iter().filter(|t| t.item == item);
        same.map(|t| t.count).sum::<u16>()
    };
    assert_eq!(
        (count(0, sword.item), count(0, coin())),
        (1, 9 - sword.coins)
    );
    assert_eq!(count(who, coin()), sword.coins);
    world.try_close(&server).unwrap();
}
