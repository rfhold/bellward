use super::*;
use crate::{
    bots::{Bond, Bonds},
    link::sheet::{Folder, Ground, Sheet},
    sim::{
        Action, BENCHES, Balance, Beast, Body, Deed, Kind, Make, Part, Skill, Spell, Station,
        Touch, WORLD,
        bell::Pupil,
        food,
        isle::{LANDING, Leap},
        items::{self, Pick, Shelf, Thing},
        mounts::{Mount, Order},
        start::START,
    },
    terrain::CRATER,
};
use bellward_gate::{Token, Tokens};
use glam::{Vec2, Vec3Swizzles, vec2};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    process::Command,
    thread,
    time::{Duration, Instant},
};

mod helpers;

const ADDRESS: &str = "127.0.0.1:0";

fn found() -> [String; 3] {
    let dir = Folder::open("lagoon", "test", true).unwrap();
    let mut ground = Ground::default();
    ground.admins.insert("Elm".into());
    dir.save_ground(&ground).unwrap();
    [
        ("Ash", START + Vec2::X * 7.),
        ("Elm", START),
        ("Fir", START - Vec2::X * 2.),
    ]
    .map(|(name, at)| {
        let mut f = Sheet::new(name, 0, vec!["A01".into()]);
        f.start = Some(at);
        f.window = name != "Ash";
        let tokens = Tokens::default();
        let token = tokens.make(name).unwrap();
        f.token = tokens.rows().pop();
        dir.save(&f).unwrap();
        token.show().to_owned()
    })
}

struct Island {
    host: Host,
    world: World,
    s: Server,
    cert: Vec<u8>,
}

struct Visitor {
    link: Remote,
    s: Server,
    bonds: Bonds,
}

impl Visitor {
    fn send(&mut self, pad: Pad) -> Vec<Line> {
        self.link.step(&mut self.s, &mut self.bonds, pad).unwrap()
    }

    fn id(&self) -> usize {
        self.s.snapshot().local
    }
}

impl Island {
    fn open() -> Self {
        let (world, s) = World::open_to("lagoon", "test", 0, false, Some(8)).unwrap();
        assert_eq!(world.characters().collect::<Vec<_>>(), ["Ash"]);
        let host = Host::listen(&world, ADDRESS.parse().unwrap()).unwrap();
        let cert = fs::read(&host.certificate).unwrap();
        let key = world.directory().join("world.pk8");
        assert_eq!(fs::metadata(key).unwrap().permissions().mode() & 0o077, 0);
        Self {
            host,
            world,
            s,
            cert,
        }
    }

    fn tick(&mut self) {
        let pads = self.host.before(&mut self.world, &mut self.s);
        self.s.play_step(pads);
        self.world.after(&mut self.s);
        self.host.after(&self.world, &self.s);
    }

    fn seat(&self, id: usize) -> Option<&Seat> {
        self.host.seats.iter().find(|p| p.id == id)
    }

    fn until(&mut self, mut done: impl FnMut(&Self) -> bool) {
        let end = Instant::now() + Duration::from_secs(20);
        while !done(self) {
            assert!(
                Instant::now() < end,
                "no response at tick {}",
                self.s.snapshot().tick
            );
            self.tick();
            thread::park_timeout(Duration::from_millis(3));
        }
    }

    fn enter(&mut self, text: &str) -> io::Result<Visitor> {
        self.connect(text, |addr, cert, token| {
            let (mut s, mut bonds) = (Server::new(0), Bonds::default());
            let link = Remote::connect(addr, cert, token, &mut s, &mut bonds)?;
            Ok(Visitor { s, bonds, link })
        })
    }

    fn connect<T: Send + 'static>(
        &mut self,
        text: &str,
        join: impl FnOnce(SocketAddr, &[u8], Token) -> io::Result<T> + Send + 'static,
    ) -> io::Result<T> {
        let (addr, cert, token) = (
            self.host.address(),
            self.cert.clone(),
            Token::read(text).unwrap(),
        );
        let visitor = thread::spawn(move || join(addr, &cert, token));
        self.until(|_| visitor.is_finished());
        visitor.join().unwrap()
    }

    fn close(self) {
        drop(self.host);
        self.world.try_close(&self.s).unwrap();
    }
}

fn person(i: usize) -> Part {
    Part {
        name: format!("One{i}"),
        at: START + Vec2::X * i as f32,
        dir: Vec2::X,
        human: 1,
        kit: vec![],
        runes: 0,
        skills: Default::default(),
    }
}

#[test]
fn nearest_reserves_the_player_and_the_controlled_body() {
    let people = (0..130).map(person).collect::<Vec<_>>();
    let s = Server::crowd(32, &people);
    let mut ids = s.snapshot().nearest(129, 0);
    assert_eq!(ids[0], 129);
    ids.sort_unstable();
    assert_eq!(ids, (0..100).chain([129]).collect::<Vec<_>>());
}

#[test]
fn prediction_follows_a_roll_without_starting_one() {
    let mut world = Server::river(&[person(0)]);
    let pad = Pad {
        roll: true,
        ..movement(Vec2::Y)
    };
    world.predict(pad);
    assert_eq!(world.snapshot().controlled().roll, 0);
    world.play_step([pad]);
    assert_eq!(world.snapshot().controlled().roll, 1);
    let mut display = Server::new(0);
    *display.screen() = world.snapshot().clone();
    for _ in 0..26 {
        let wish = movement(Vec2::Y);
        world.play_step([wish]);
        display.predict(wish);
        let (a, b) = (world.snapshot(), display.snapshot());
        assert_eq!(a.controlled().roll, b.controlled().roll);
        assert!(a.actors[0].at.distance(b.actors[0].at) < 0.001);
    }
}

#[test]
fn a_gap_never_repeats_a_tap_or_eats_the_next_one() {
    let (send, keys) = mpsc::channel(8);
    let (pictures, _rx) = watch::channel(None);
    let walk = movement(Vec2::Y);
    let mut c = Connection {
        keys,
        pictures,
        ack: 4,
        previous: Some((20, input::held(walk))),
        interrupted: None,
        stopped: 0,
        gaps: 4,
        reply: None,
        reports: VecDeque::new(),
        first: false,
    };
    let tap = Pad {
        roll: true,
        pickup: true,
        ..walk
    };
    for (i, pad) in [walk, walk, tap, walk, Pad::default()]
        .into_iter()
        .enumerate()
    {
        send.try_send(Keys {
            seq: 5 + i as u64,
            turn: 3,
            seen: 20,
            pad,
            target_life: None,
            bond: None,
            ..Keys::default()
        })
        .unwrap();
    }
    assert!(c.sample(3).unwrap().pad.roll);
    assert_eq!(c.ack, 7);
    assert_eq!(c.gaps, 2);
    let held = input::held(tap);
    assert!(!held.pickup && !held.roll);
    assert_eq!(c.sample(3).unwrap().pad.movement, Vec2::ZERO);
    assert_eq!(c.ack, 9);
    assert!(c.sample(3).is_none());
}

/// While the world or the network pauses, a window goes on sending. The player must not stay behind.
#[test]
fn a_pause_never_leaves_the_controls_behind() {
    for gaps in [0, 32] {
        let (send, keys) = mpsc::channel(128);
        let (pictures, _rx) = watch::channel(None);
        let way = |seq: u64| movement(Vec2::from_angle(seq as f32 * 0.013));
        let mut c = Connection {
            keys,
            pictures,
            ack: 0,
            previous: Some((20, input::held(way(0)))),
            interrupted: None,
            stopped: 0,
            gaps,
            reply: None,
            reports: VecDeque::new(),
            first: false,
        };
        let press = |seq| {
            let charges = (40..60).contains(&seq);
            Keys {
                seq,
                turn: 3,
                pad: Pad {
                    roll: seq == 30,
                    sprint: seq == 70,
                    action: charges.then_some(Action::Sword),
                    ..way(seq)
                },
                fresh: seq == 40,
                ..Keys::default()
            }
        };
        for seq in 1..=100 {
            send.try_send(press(seq)).unwrap();
        }
        let mut taken = vec![];
        for seq in 101..=120 {
            send.try_send(press(seq)).unwrap();
            let keys = c.sample(3).unwrap();
            c.previous = Some((20, input::held(keys.pad)));
            taken.push(keys);
        }
        assert!(c.ack >= 120 - BACKLOG as u64, "{} of 120", c.ack);
        assert!(taken.is_sorted_by_key(|k| k.seq));
        let count = |f: fn(&Keys) -> bool| taken.iter().filter(|k| f(k)).count();
        assert_eq!(count(|k| k.pad.roll), 1);
        assert_eq!(count(|k| k.pad.sprint), 1);
        assert_eq!(count(|k| k.fresh), 1);
        let after = taken.iter().find(|k| k.seq >= 60).unwrap();
        assert_eq!((after.seq, after.pad.action), (60, None));
    }
}

/// Pictures come unevenly and the world may pause, but the window goes on tick by tick.
#[test]
fn the_clock_on_screen_runs_evenly_and_stays_close() {
    let mut c = window::Clock::new(100);
    let (mut latest, mut uneven) = (100, 0);
    for t in 1..=1200u32 {
        // Every third tick, sometimes two ticks late. After 600 ticks nothing comes for a second.
        let late = if t / 3 % 7 == 0 { 2 } else { 0 };
        let arrived = t % 3 == late && !(600..660).contains(&t);
        if arrived {
            latest = 100 + if t < 600 { t } else { t - 60 } - late;
        }
        let old = c.tick;
        c.step(latest, arrived);
        assert!(c.tick >= old && (latest..=latest + 6).contains(&c.tick));
        if !(600..780).contains(&t) {
            uneven += u32::from(c.tick != old + 1);
        }
    }
    assert!(uneven <= 6, "{uneven}");
    assert!(c.tick - latest <= 3);
}

fn delayed_poses(world: &World) {
    let mut server = Server::river(&[person(0), person(1)]);
    server.stage().1.fighters[1].meal = food::Meal {
        peak: 50,
        left: food::LASTS,
    };
    server.stage().0[1].hp = 120.;
    let most = server.snapshot().play.as_ref().unwrap().most_health(1);
    assert!(most > 120.);
    let mut display = Server::display(server.snapshot().play.as_ref().unwrap().fighters.len());
    let mut history = VecDeque::new();
    for tick in [30, 33, 36, 39] {
        let s = server.screen();
        s.tick = tick;
        s.actors[1].at = START + Vec2::X * (tick as f32 / 10.);
        history.push_back(Arc::new(Picture::of(world, s, 0, 0, 0, vec![])));
    }
    let s = display.screen();
    history.back().unwrap().put(s, &mut Bonds::default());
    let local = s.actors[0].at;
    let mut shown = 30;
    for (clock, expected) in [(39, 33), (40, 34), (41, 35), (40, 35), (46, 39)] {
        s.tick = clock;
        shown = window::draw_others(&history, shown, s);
        assert_eq!(shown, expected);
        assert!((s.actors[1].at.x - START.x - expected as f32 / 10.).abs() < 0.001);
        assert_eq!(s.actors[0].at, local);
        let play = s.play.as_ref().unwrap();
        assert_eq!(s.actors[1].hp, 120.);
        assert_eq!(play.most_health(1), most);
        assert_eq!(play.fighters[1].meal.peak, 0);
    }
}

/// Whoever looks on sees where a Strike will fall, also somebody who has only just come.
fn mark_of_a_strike(world: &World) {
    let mut server = Server::river(&[person(0), person(1), person(4)]);
    let gear = &mut server.stage().1.fighters[0].gear;
    gear.equip(items::index("G02").unwrap());
    gear.book = vec![items::Page::new("X02")];
    let mut bag = items::Thing::new(items::index(items::RUNE_BAG).unwrap());
    bag.runes = [40; 7];
    let _ = gear.stow(bag);
    let from = server.snapshot().actors[0].at;
    let aim = Pad {
        aim: from + Vec2::X * 3.,
        ground: from + Vec2::X * 3.,
        action: Some(Action::Cast(Spell::Strike)),
        ..Default::default()
    };
    let hand = |s: &Server| {
        s.snapshot().play.as_ref().unwrap().fighters[0]
            .gesture
            .warns()
    };
    server.play_step([aim]);
    let mut shares = vec![];
    for tick in 0..18 {
        let mark = hand(&server).expect("a mark while the bolt is on its way");
        if tick % 6 == 0 {
            for player in [1, 2] {
                let sent = Picture::of(world, server.snapshot(), player, 0, 0, vec![]);
                let received: Picture =
                    serde_json::from_slice(&serde_json::to_vec(&sent).unwrap()).unwrap();
                // A display that has seen nothing before is somebody who joins now.
                let mut display = Server::display(sent.slots);
                received.put(display.screen(), &mut Bonds::default());
                assert_eq!(hand(&display), Some(mark), "player {player}, tick {tick}");
            }
            shares.push(mark.2);
        }
        server.play_step([Pad::default()]);
    }
    assert!(shares.windows(2).all(|w| w[0] < w[1]), "{shares:?}");
}
/// Whoever joins in the middle of a cast gets all that its picture is made of.
fn healing_for_a_newcomer(world: &World) {
    for spell in [Spell::Link, Spell::Mend, Spell::Revive] {
        let mut server = Server::river(&[person(0), person(1), person(4)]);
        let fighter = &mut server.stage().1.fighters[0];
        fighter.endless = true;
        fighter.gear.equip(items::index("G02").unwrap());
        let from = server.snapshot().actors[0].at;
        server.stage().0[1].at = from + Vec2::X * 2.;
        server.stage().0[1].hp = 30.;
        let mut seen = 0;
        for tick in 0..90 {
            server.play_step([Pad {
                aim: from + Vec2::X * 2.,
                ground: from + Vec2::X * 2.,
                power: 1,
                action: (tick < 60).then_some(Action::Cast(spell)),
                ..Default::default()
            }]);
            if tick % 7 != 0 {
                continue;
            }
            let sent = Picture::of(world, server.snapshot(), 2, 0, 0, vec![]);
            let received: Picture =
                serde_json::from_slice(&serde_json::to_vec(&sent).unwrap()).unwrap();
            let mut display = Server::display(sent.slots);
            received.put(display.screen(), &mut Bonds::default());
            let all = |s: &Snapshot| {
                let ours = |e: &&crate::sim::Effect| {
                    use Kind::{Ray, Wave};
                    e.owner == 0 && matches!(e.kind, Ray(_) | Wave(_))
                };
                let one =
                    |e: &crate::sim::Effect| (e.kind, e.born, e.age, e.a, e.b, e.stack, e.direct);
                let now: Vec<_> = s.effects.iter().filter(ours).map(one).collect();
                let past: Vec<_> = s.stream_history.iter().filter(ours).map(one).collect();
                let f = &s.play.as_ref().unwrap().fighters[0];
                let a = &s.actors[1];
                let held = (f.sustains(), f.gesture.age, f.gesture.due, f.gesture.power);
                format!(
                    "{now:?} {past:?} {held:?} {:?}",
                    (a.hp, a.heal, a.heal_start, a.heal_power)
                )
            };
            seen += usize::from(!server.snapshot().effects.is_empty());
            assert_eq!(
                all(display.snapshot()),
                all(server.snapshot()),
                "{spell:?} {tick}"
            );
        }
        assert!(seen > 3, "{spell:?}: {seen}");
    }
}
fn saddle_and_cargo(world: &World) {
    let mut server = Server::river(&[person(0), person(1), person(4)]);
    server.loose(Beast::Donkey, &[1]);
    let f = &mut server.stage().1.fighters;
    let mut m = Mount::default();
    m.owner = f[0].name.clone();
    m.pack.push(items::Thing::new(items::index("T01").unwrap()));
    f[1].mount = Some(Box::new(m));
    server.play_step([Pad {
        pick: Some(Pick::Mount(Order::Ride(1))),
        ..Default::default()
    }]);
    assert_eq!(server.snapshot().controlled().saddle, Some(1));
    server.stage().1.fighters[1].stamina = 17.25;
    for player in [2, 0] {
        let sent = Picture::of(world, server.snapshot(), player, 0, 0, vec![]);
        let received: Picture =
            serde_json::from_slice(&serde_json::to_vec(&sent).unwrap()).unwrap();
        let mut display = Server::display(sent.slots);
        received.put(display.screen(), &mut Bonds::default());
        let donkey = &display.snapshot().play.as_ref().unwrap().fighters[1];
        let m = donkey.mount.as_ref().unwrap();
        assert_eq!(donkey.stamina == 17.25, player == 0);
        assert_eq!(m.owner.is_empty(), player == 2);
        assert_eq!(m.pack.len(), usize::from(player == 0));
        if player == 0 {
            let start = display.snapshot().actors[0].at;
            for _ in 0..12 {
                display.predict(movement(Vec2::Y));
            }
            let s = display.snapshot();
            let f = &s.play.as_ref().unwrap().fighters[1];
            let (bone, offset) = Beast::Donkey.model().seat.unwrap();
            let seat = f.limbs(&s.actors[1])[bone].point(offset);
            assert!(s.actors[0].at.distance(start) > 0.1);
            assert_eq!(s.actors[0].at, s.actors[1].at);
            let hips = s.controlled().joints(&s.actors[0], s.tick)[0];
            assert!(
                (hips - seat - glam::Vec3::Y * (Beast::Donkey.model().pad + 0.11)).length() < 0.001
            );
        }
    }
}

fn pick(choice: Pick) -> Pad {
    Pad {
        pick: Some(choice),
        ..Default::default()
    }
}

fn thing(id: &str) -> Thing {
    Thing::new(items::index(id).unwrap())
}

#[test]
fn a_page_or_cargo_chosen_before_a_transfer_cannot_change_places() {
    let mut s = Server::river(&[person(0), person(1)]);
    s.loose(Beast::Donkey, &[1]);
    let f = &mut s.stage().1.fighters;
    let mut mount = Mount::default();
    mount.owner = f[0].name.clone();
    mount.pack = vec![thing("T01"), thing("U05")];
    f[1].mount = Some(Box::new(mount));
    let mut book = thing("G02");
    book.pages = vec![items::Page::new("X01"), items::Page::new("X02")];
    f[0].gear.pack = vec![book.clone(), book, thing("X03")];
    let before = s.snapshot().clone();
    let f = &mut s.stage().1.fighters;
    f[0].gear.pack[0].pages.remove(0);
    f[1].mount.as_mut().unwrap().pack.remove(0);
    for choice in [
        Pick::DropPage {
            from: Shelf::Packed(0),
            page: 0,
        },
        Pick::Shelve {
            place: 2,
            into: Shelf::Packed(0),
        },
        Pick::Rebind {
            from: Shelf::Packed(1),
            page: 1,
            into: Shelf::Packed(0),
        },
        Pick::Mount(Order::Unload(1, 0)),
        Pick::Mount(Order::Load(1, 0)),
    ] {
        assert!(!same_choice(&before, s.snapshot(), choice));
        let keys = Keys::new(1, 0, 0, &before, pick(choice), None);
        let mut reply = None;
        assert_eq!(keys.checked(&before, 0, &mut reply).pick, Some(choice));
        assert!(reply.is_none());
        assert!(keys.checked(s.snapshot(), 0, &mut reply).pick.is_none());
        assert!(reply.unwrap().contains("Choose it again"));
    }
}

#[test]
fn closing_a_station_before_the_first_picture_stops_work() {
    let mut s = Server::river(&[person(0)]);
    let bench = BENCHES
        .iter()
        .find(|b| b.station == Station::Furnace)
        .unwrap();
    let (actors, play) = s.stage();
    (actors[0].at, actors[0].lift) = (bench.stands[0], bench.at.y);
    let gear = &mut play.fighters[0].gear;
    for name in ["Log", "Copper ore", "Tin ore"] {
        gear.pack.push(Thing::new(items::named(name).unwrap()));
    }
    let order = |seq, make| {
        Keys::new(
            seq,
            0,
            0,
            s.snapshot(),
            Pad {
                make: Some(make),
                ..Default::default()
            },
            None,
        )
    };
    let begin = order(
        1,
        Make::Begin {
            at: bench.at.xz(),
            item: items::named("Bronze bar").unwrap(),
            count: 1,
        },
    );
    let stop = order(2, Make::Stop);
    assert!(stop.checked(s.snapshot(), 0, &mut None).make.is_none());
    s.play_step([begin.checked(s.snapshot(), 0, &mut None)]);
    assert!(s.snapshot().controlled().making.is_some());
    s.play_step([stop.checked(s.snapshot(), 0, &mut None)]);
    assert!(s.snapshot().controlled().making.is_none());
    assert_eq!(
        s.snapshot()
            .controlled()
            .gear
            .count(items::named("Copper ore").unwrap()),
        1
    );
}

fn delayed_pack_change(island: &mut Island, a: &mut Visitor) {
    let id = a.id();
    let gear = &mut island.s.stage().1.fighters[id].gear;
    let slot = gear.pack.len();
    gear.pack.extend([thing("J01"), thing("T01"), thing("G05")]);
    island.until(|_| {
        a.send(Pad::default());
        a.s.snapshot().controlled().gear.pack.len() == slot + 3
    });
    a.send(pick(Pick::Wear(slot)));
    a.send(pick(Pick::DropPack(slot + 1)));
    island.until(|_| {
        a.send(Pad::default())
            .iter()
            .any(|line| matches!(line, Line::Text(text) if text.contains("Choose it again")))
    });
    let gear = &island.s.snapshot().play.as_ref().unwrap().fighters[id].gear;
    assert!(gear.worn.contains(&items::index("J01")));
    assert_eq!(&gear.pack[slot..], &[thing("T01"), thing("G05")]);
}

fn skipped_pictures(island: &mut Island, a: &mut Visitor) {
    let i = a.id();
    let f = &mut island.s.stage().1.fighters[i];
    f.events.push(Event::Level(Skill::Taming, 2));
    f.notice = Some(Notice {
        deed: Deed::Drank,
        item: items::index("T01").unwrap(),
        age: 0,
    });
    island.host.after(&island.world, &island.s);
    let told = island.s.snapshot().tick;
    for _ in 0..12 {
        island.tick();
    }
    let (mut levels, mut drinks) = (0, 0);
    island.until(|island| {
        let lines = a.send(Pad::default());
        drinks += lines
            .iter()
            .filter(|m| matches!(m, Line::Item(n) if n.deed == Deed::Drank))
            .count();
        levels +=
            a.s.snapshot()
                .controlled()
                .events
                .iter()
                .filter(|e| matches!(e, Event::Level(Skill::Taming, 2)))
                .count();
        let c = island.seat(i).unwrap().connection.as_ref().unwrap();
        c.ack > 15 && c.reports.iter().all(|r| r.tick > told)
    });
    assert_eq!((levels, drinks), (1, 1));
}

fn server_rejects_invalid_movement(island: &mut Island, token: &str) {
    let (window, first) = island
        .connect(token, |addr, cert, token| {
            let mut window = transport::Window::connect(addr, cert, token)?;
            let first = window.first()?;
            Ok((window, first))
        })
        .unwrap();
    let id = first.player;
    let at = island.s.snapshot().actors[id].at;
    let mut controls = Keys::new(
        1,
        first.turn,
        first.tick,
        island.s.snapshot(),
        movement(Vec2::X),
        None,
    );
    controls.pad.movement *= 5.;
    window.commands.try_send(controls).unwrap();
    island.until(|g| g.seat(id).is_none());
    drop(window);
    let a = island.enter(token).unwrap();
    assert!(a.s.snapshot().actors[a.id()].at.distance(at) < 0.001);
    let id = a.id();
    drop(a);
    island.until(|g| g.seat(id).is_none());
}

fn movement(way: Vec2) -> Pad {
    Pad {
        movement: way,
        aim: START + way * 5.,
        ..Pad::default()
    }
}

fn conducted_damage(island: &mut Island, mut a: Visitor, b: Visitor) {
    let (i, j) = (a.id(), b.id());
    // The fixed fight fixture gives no Arcana experience.
    let live = Balance::read(include_str!("../../assets/balance.txt")).unwrap();
    island.s.rebalance(live.into());
    let pond = crate::sim::land::POND;
    let (actors, _) = island.s.stage();
    (actors[i].at, actors[i].lift) = (pond + Vec2::X * 7., 0.);
    (actors[j].at, actors[j].lift) = (pond - Vec2::X * 3., 0.);
    assert!(actors[j].depth() > 0.);
    let hp = actors[j].hp;
    island.s.endless(i, true);
    let arcana = |s: &Snapshot| {
        s.play.as_ref().unwrap().fighters[i]
            .skills
            .experience(Skill::Arcana)
    };
    let before = arcana(island.s.snapshot());
    let strike = Pad {
        aim: pond,
        ground: pond,
        action: Some(Action::Cast(Spell::Strike)),
        power: 1,
        ..Default::default()
    };
    a.send(strike);
    let start = island.s.snapshot().tick;
    island.until(|g| {
        let s = g.s.snapshot();
        assert!(s.tick - start < 180, "no conducted strike");
        if s.play.as_ref().unwrap().fighters[j].conduct > 0 {
            return true;
        }
        a.send(strike);
        false
    });
    let s = island.s.snapshot();
    assert!(s.actors[j].hp < hp);
    let play = s.play.as_ref().unwrap();
    assert!(play.shocks.iter().any(|t| {
        t.by == i && t.id == j && t.with == Action::Cast(Spell::Strike) && t.amount > 0.
    }));
    assert!(!play.touches.iter().any(|t| t.by == i && t.id == j));
    let earned: f64 = play
        .shocks
        .iter()
        .filter(|t| t.by == i && t.id != i)
        .map(|t| f64::from(t.amount * play.balance.lessons.arcana))
        .sum();
    assert!(earned > 0.);
    assert_eq!(arcana(s), before + earned);
    for id in [i, j] {
        assert_eq!(island.seat(id).unwrap().combat, Some(s.tick));
    }
    drop((a, b));
    island.until(|g| {
        [i, j]
            .iter()
            .all(|&id| g.seat(id).unwrap().connection.is_none())
    });
    for id in [i, j] {
        assert!(island.seat(id).unwrap().expires >= start + GRACE);
    }
}

#[test]
fn controls_do_not_include_a_position_or_a_speed() {
    let mut keys = Keys {
        seq: 1,
        turn: 0,
        seen: 0,
        pad: movement(Vec2::X),
        target_life: None,
        bond: None,
        ..Keys::default()
    };
    assert!(keys.valid());
    for field in ["speed", "at", "lift", "actor", "id"] {
        let mut message = serde_json::to_value(&keys).unwrap();
        message["pad"][field] = 99.into();
        assert!(serde_json::from_value::<Keys>(message).is_err(), "{field}");
    }
    for pad in [
        movement(Vec2::X * 2.),
        movement(Vec2::NAN),
        Pad {
            own: Some(usize::MAX),
            ..Default::default()
        },
        Pad {
            work: Some(Vec2::INFINITY),
            ..Default::default()
        },
        Pad {
            pick: Some(Pick::Drink(u16::MAX)),
            ..Default::default()
        },
        Pad {
            ring: Some(2),
            ..Default::default()
        },
    ] {
        keys.pad = pad;
        assert!(!keys.valid());
    }
}

fn apart(test: &str) -> bool {
    if std::env::var_os("BELL_NET_TEST").is_none() {
        let path =
            std::env::temp_dir().join(format!("bellward-quic-{}-{test}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let status = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("net::tests::{test}"), "--nocapture"])
            .env("XDG_DATA_HOME", &path)
            .env("BELL_NET_TEST", "1")
            .status()
            .unwrap();
        fs::remove_dir_all(path).unwrap();
        assert!(status.success());
        return false;
    }
    true
}

#[test]
fn the_server_cancels_charges_when_a_window_misses_pictures() {
    if !apart("the_server_cancels_charges_when_a_window_misses_pictures") {
        return;
    }
    found();
    let mut island = Island::open();
    let (send, keys) = mpsc::channel(32);
    let (pictures, unread) = watch::channel(None);
    let (answer, mut result) = tokio::sync::oneshot::channel();
    island.host.admit(
        &mut island.world,
        &mut island.s,
        transport::Arrival {
            name: "Elm".into(),
            answer,
            keys,
            pictures,
        },
    );
    result.try_recv().unwrap().unwrap();
    let id = island.host.seats[0].id;
    let charge = Pad {
        aim: START + Vec2::Y * 4.,
        ground: START + Vec2::Y * 4.,
        action: Some(Action::Cast(Spell::Inferno)),
        power: 1,
        ..Default::default()
    };
    let mut seq = 0;
    let mut step = |island: &mut Island, pad, fresh, cancel| {
        seq += 1;
        send.try_send(Keys {
            seq,
            pad,
            fresh,
            cancel,
            ..Keys::default()
        })
        .unwrap();
        island.tick();
        assert!(!island.s.snapshot().effects.iter().any(|v| {
            v.owner == id
                && matches!(
                    v.kind,
                    Kind::Shot(Spell::Inferno) | Kind::Hit(Spell::Inferno)
                )
        }));
    };
    let initial = island.s.snapshot().clone();
    let reset = |island: &mut Island| {
        *island.s.screen() = initial.clone();
        island.s.endless(id, true);
        for name in ["P08", "C01", "D01"] {
            island.s.equip(id, name);
        }
    };
    for action in [Action::Cast(Spell::Inferno), Action::Bow] {
        reset(&mut island);
        for i in 0..26 {
            step(
                &mut island,
                Pad {
                    action: Some(action),
                    ..charge
                },
                i == 0,
                false,
            );
        }
        let f = &island.s.snapshot().play.as_ref().unwrap().fighters[id];
        assert_eq!(f.gesture.action, Some(action));
        assert!(f.gesture.age >= 20);
        step(&mut island, Pad::default(), false, true);
        let play = island.s.snapshot().play.as_ref().unwrap();
        assert!(play.arrows.is_empty());
        assert!(play.fighters[id].gesture.release > 0);
    }
    for phase in 0..INTERVAL {
        for which in 0..3 {
            reset(&mut island);
            for t in 0..(12 + phase) {
                step(
                    &mut island,
                    Pad {
                        sprint: which == 1 && t == 11 + phase,
                        ..charge
                    },
                    t == 0,
                    false,
                );
            }
            assert!(island.s.snapshot().actors[id].charge > 0.);
            step(
                &mut island,
                Pad {
                    roll: which == 0,
                    ring: (which == 2).then_some(0),
                    ..charge
                },
                false,
                false,
            );
            let f = &island.s.snapshot().play.as_ref().unwrap().fighters[id];
            assert!([f.roll == 1, f.dash == 1, f.blink_cd == BLINK_TICKS][which]);
            let stopped = island.seat(id).unwrap().connection.as_ref().unwrap().ack;
            for n in 0..36 {
                step(&mut island, charge, phase == 1 && n == 1, false);
                if phase != 1 {
                    assert_eq!(island.s.snapshot().actors[id].charge, 0.);
                }
            }
            let frame = unread.borrow().clone().unwrap();
            assert_eq!(frame.stopped, stopped);
            assert!(frame.ack > stopped);
            if phase != 1 {
                step(&mut island, Pad::default(), false, false);
                step(&mut island, charge, true, false);
            }
            assert!(island.s.snapshot().actors[id].charge > 0.);
            step(&mut island, Pad::default(), false, true);
        }
    }
    island.close();
}

#[test]
fn two_windows_in_one_saved_world() {
    if !apart("two_windows_in_one_saved_world") {
        return;
    }
    let [ash, elm, fir] = found();
    let mut island = Island::open();
    delayed_poses(&island.world);
    saddle_and_cargo(&island.world);
    mark_of_a_strike(&island.world);
    healing_for_a_newcomer(&island.world);
    server_rejects_invalid_movement(&mut island, &elm);
    let address = island.host.address();
    let cert = island.cert.clone();
    let refused =
        transport::Window::with_version(address, &cert, Token::read(&elm).unwrap(), u32::MAX)
            .err()
            .unwrap();
    assert!(
        refused.to_string().contains("protocol versions differ"),
        "{refused}"
    );
    let refused = transport::Window::connect(address, &cert, Token::read(&ash).unwrap())
        .err()
        .unwrap();
    assert!(refused.to_string().contains("window token"), "{refused}");

    let mut a = island.enter(&elm).unwrap();
    let refused = island.enter(&elm).err().unwrap();
    assert!(refused.to_string().contains("already here"), "{refused}");
    let mut b = island.enter(&fir).unwrap();
    let (i, j) = (a.id(), b.id());
    assert_ne!(i, 0);
    assert_ne!(j, i);
    assert_eq!(a.s.snapshot().controlled().name, "Elm");
    assert_eq!(b.s.snapshot().controlled().name, "Fir");
    assert!(a.s.snapshot().controlled().admin);
    assert!(!b.s.snapshot().controlled().admin);
    let others = b.s.snapshot().play.as_ref().unwrap();
    assert!(others.fighters[i].gear.pack.is_empty());
    assert!(!others.fighters[i].admin);
    let picture = Picture::of(&island.world, island.s.snapshot(), i, 0, 0, vec![]);
    let encoded = serde_json::to_vec(&picture).unwrap();
    let packed = block::pack(&encoded);
    println!(
        "{} visible bodies, {} bytes as JSON, {} on the wire",
        picture.people.len(),
        encoded.len(),
        packed.len()
    );
    assert!(packed.len() * 3 < encoded.len());
    assert_eq!(picture.people.len(), 101);
    let received: Picture = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(received.people.len(), picture.people.len());
    let start = a.s.snapshot().actors[i].at;
    a.send(movement(Vec2::Y));
    assert!(a.s.snapshot().actors[i].at.y > start.y);
    assert_eq!(island.s.snapshot().actors[i].at, start);
    for _ in 1..12 {
        a.send(movement(Vec2::Y));
    }
    island.until(|g| g.seat(i).unwrap().connection.as_ref().unwrap().ack == 12);
    let delta = island.s.snapshot().actors[i].at - start;
    assert!(
        delta.y > 0.2 && delta.length() <= 12. * 4.3 / 60. + 0.01,
        "{delta}"
    );
    skipped_pictures(&mut island, &mut a);
    delayed_pack_change(&mut island, &mut a);
    a.link.bond(Bond::Befriend("Fir".into()));
    a.send(Pad::default());
    a.send(Pad {
        pick: Some(Pick::Possess(Some(j))),
        ..Pad::default()
    });
    a.send(movement(-Vec2::X));
    island.until(|g| g.s.snapshot().leads(i) == j);
    assert!(island.world.bots.bonds.friend("Elm", "Fir"));
    island.until(|_| {
        a.send(Pad::default());
        b.send(Pad::default());
        a.s.snapshot().you() == j && b.s.snapshot().controlled().ridden == Some(i)
    });
    let at = island.s.snapshot().actors[j].at;
    for _ in 0..12 {
        a.send(movement(Vec2::Y));
        b.send(movement(-Vec2::Y));
        island.tick();
    }
    assert!(island.s.snapshot().actors[j].at.y > at.y);
    drop(a);
    island.until(|g| g.seat(i).is_none());
    assert!(
        island.s.snapshot().play.as_ref().unwrap().fighters[j]
            .ridden
            .is_none()
    );

    let life = island.s.snapshot().play.as_ref().unwrap().fighters[j].life;
    island.s.stage().1.touches.push(Touch {
        id: 0,
        by: j,
        amount: 2.,
        with: Action::Sword,
    });
    island.host.after(&island.world, &island.s);
    drop(b);
    island.until(|g| g.seat(j).unwrap().connection.is_none());
    assert_eq!(
        island.seat(j).unwrap().expires + 1 - island.s.snapshot().tick,
        GRACE
    );
    let b = island.enter(&fir).unwrap();
    assert_eq!(b.s.snapshot().controlled().life, life);
    let away = CRATER + vec2(86., 0.);
    island.s.stage().0[j].at = away;
    island
        .host
        .seats
        .iter_mut()
        .find(|s| s.id == j)
        .unwrap()
        .combat = None;
    drop(b);
    island.until(|g| g.seat(j).unwrap().connection.is_none());
    let left = island.seat(j).unwrap().expires - island.s.snapshot().tick;
    assert_eq!(left + 1, GRACE);
    let b = island.enter(&fir).unwrap();
    assert_eq!(b.id(), j);
    assert_eq!(b.s.snapshot().controlled().life, life);
    assert!(b.s.snapshot().actors[j].at.distance(away) < 2.);
    let item = items::index("T01").unwrap();
    island.s.stage().1.fighters[j]
        .gear
        .pack
        .push(items::Thing::new(item));
    drop(b);
    island.until(|g| g.seat(j).unwrap().connection.is_none());
    let end = island.seat(j).unwrap().expires;
    while island.s.snapshot().tick < end {
        island.tick();
    }
    assert!(island.seat(j).is_some());
    island.tick();
    assert!(island.seat(j).is_none());
    assert_eq!(island.s.snapshot().actors[j].kind, Body::Gone);
    island.close();
    let mut island = Island::open();
    assert_eq!(island.cert, cert);
    assert!(island.world.bots.bonds.friend("Elm", "Fir"));
    let b = island.enter(&fir).unwrap();
    assert_eq!(b.s.snapshot().controlled().gear.count(item), 1);
    let a = island.enter(&elm).unwrap();
    conducted_damage(&mut island, a, b);
    island.close();
}

/// Carries every packet between a window and the world late and unevenly, and loses some.
fn far_line(world: SocketAddr) -> SocketAddr {
    use std::{cmp::Reverse, collections::BinaryHeap, net::UdpSocket};
    let [near, far] = [0, 1].map(|_| {
        let socket = UdpSocket::bind(ADDRESS).unwrap();
        socket.set_nonblocking(true).unwrap();
        socket
    });
    let addr = near.local_addr().unwrap();
    thread::spawn(move || {
        let (mut window, mut chance, mut n) = (None, 7_u64, 0_u64);
        let mut waits = BinaryHeap::new();
        let mut bytes = [0; 65536];
        loop {
            for out in [true, false] {
                let from = if out { &near } else { &far };
                while let Ok((size, who)) = from.recv_from(&mut bytes) {
                    if out {
                        window = Some(who);
                    }
                    chance = chance
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    n += 1;
                    let dice = chance >> 33;
                    // One in fifty is lost once both know each other.
                    if n > 60 && dice % 50 == 0 {
                        continue;
                    }
                    let late = Duration::from_millis(35 + dice / 50 % 14);
                    waits.push(Reverse((
                        Instant::now() + late,
                        n,
                        out,
                        bytes[..size].to_vec(),
                    )));
                }
            }
            while waits.peek().is_some_and(|Reverse(w)| w.0 <= Instant::now()) {
                let Reverse((_, _, out, packet)) = waits.pop().unwrap();
                let _ = if out {
                    far.send_to(&packet, world)
                } else {
                    near.send_to(&packet, window.unwrap())
                };
            }
            thread::sleep(Duration::from_micros(500));
        }
    });
    addr
}
/// What a window shows of a body that falls.
#[derive(Clone, Copy, Debug)]
struct Shown {
    leap: Option<Leap>,
    at: Vec2,
    lift: f32,
}
fn shown(s: &Server, id: usize) -> Option<Shown> {
    let s = s.snapshot();
    let play = s.play.as_ref().unwrap();
    (s.actors[id].kind != Body::Gone).then(|| Shown {
        leap: play.fighters[id].leap,
        at: s.actors[id].at,
        lift: s.actors[id].lift,
    })
}
/// Looks at a whole fall as one window showed it, tick by tick. Gives how many ticks it saw of it.
fn even_fall(all: &[Shown], end: Vec2, who: &str) -> usize {
    let falls: Vec<_> = all.iter().filter(|a| a.leap.is_some()).collect();
    let (mut since, mut even) = (0, 0);
    for w in falls.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (l, m) = (a.leap.unwrap(), b.leap.unwrap());
        // A packet that was lost comes a round later, and the picture catches up.
        let step = m.age as i32 - l.age as i32;
        even += usize::from((0..=2).contains(&step));
        // Somebody who comes into view is shown from the newest picture first, then a little later than that.
        since = if l.below() == m.below() { since + 1 } else { 0 };
        if who == "other" && since < 8 {
            continue;
        }
        assert!((0..=30).contains(&step), "{who}: {} to {}", l.age, m.age);
        assert!(m.down >= l.down, "{who}: lies down again: {l:?} {m:?}");
        if l.below() {
            // Down only, and straight down.
            assert!(b.lift <= a.lift + 0.01, "{who}: {} to {} m", a.lift, b.lift);
            if m.busy() {
                assert!(b.at.distance(end) < 0.1, "{who}: {} not {end}", b.at);
            }
        } else if !m.below() {
            assert!(b.at.distance(a.at) < 1., "{who}: {} to {}", a.at, b.at);
        }
    }
    let n = falls.len().max(1);
    assert!(
        even * 10 >= n * 9,
        "{who}: only {even} of {n} ticks are even"
    );
    n
}

/// One jumps from the island over a slow line, and one sees it from the village, who also comes in while
/// the other falls or lies there.
#[test]
fn a_jump_looks_the_same_over_a_slow_line() {
    if !apart("a_jump_looks_the_same_over_a_slow_line") {
        return;
    }
    let [_, elm, fir] = found();
    let mut island = Island::open();
    // Each window has a line of its own. The world goes on while one comes in.
    let enter = |island: &Island, text: &str| {
        let line = far_line(island.host.address());
        let (cert, token) = (island.cert.clone(), Token::read(text).unwrap());
        thread::spawn(move || {
            let (mut s, mut bonds) = (Server::new(0), Bonds::default());
            let link = Remote::connect(line, &cert, token, &mut s, &mut bonds).unwrap();
            Visitor { s, bonds, link }
        })
    };
    let [mut a, b] = [&elm, &fir].map(|who| {
        let visitor = enter(&island, who);
        island.until(|_| visitor.is_finished());
        visitor.join().unwrap()
    });
    let mut b = Some(b);
    let (i, j) = (a.id(), b.as_ref().unwrap().id());
    let village = LANDING + vec2(5., 2.);
    for round in 0..3 {
        let (actors, play) = island.s.stage();
        (actors[i].at, actors[i].lift) = (vec2(300.5, -440.), 0.);
        (actors[j].at, actors[j].lift) = (village, WORLD.stand(village, 0.));
        play.fighters[i].pupil = Some(Pupil::new(false));
        let hp = actors[i].hp;
        let leap = |s: &Server| shown(s, i).and_then(|a| a.leap);
        let (mut own, mut other, mut truth) = (vec![], vec![], vec![]);
        let (mut next, mut comes, mut joins) = (Instant::now(), None, None);
        let (mut stood, mut walked) = (None, false);
        for t in 0..900 {
            let now = leap(&island.s);
            // The second time it comes in while the other falls, the third time while they lie.
            let late = match round {
                0 => false,
                1 => now.is_some_and(|l| l.below()),
                _ => now.is_some_and(|l| l.down > 0),
            };
            if round > 0 && t == 0 {
                b = None;
            }
            if late && b.is_none() && joins.is_none() {
                joins = Some(enter(&island, &fir));
            }
            if let Some(join) = joins.take_if(|j| j.is_finished()) {
                b = Some(join.join().unwrap());
                comes = leap(&b.as_ref().unwrap().s);
            }
            if now.is_some() {
                truth.push(now.unwrap());
            }
            let over = !truth.is_empty() && now.is_none();
            if over && stood.is_none() {
                stood = Some((t, island.s.snapshot().actors[i].at));
            }
            // It holds the key until it falls, and goes on once it has stood for a while.
            let goes = truth.is_empty() || stood.is_some_and(|(since, _)| t > since + 60);
            let at = a.s.snapshot().actors[i].at;
            a.send(Pad {
                movement: if goes { Vec2::X } else { Vec2::ZERO },
                aim: at + Vec2::X * 5.,
                ..Default::default()
            });
            if let Some(b) = &mut b {
                b.send(Pad::default());
                other.extend(shown(&b.s, i));
            }
            island.tick();
            own.extend(shown(&a.s, i));
            if let Some((since, at)) = stood {
                walked |= a.s.snapshot().actors[i].at.distance(at) > 1.;
                if t > since + 120 {
                    break;
                }
            }
            next += Duration::from_micros(16667);
            thread::sleep(next.saturating_duration_since(Instant::now()));
        }
        let (_, end) = stood.expect("it never stood up");
        assert!(end.distance(LANDING) < 1., "{end}");
        assert!(walked, "it cannot go on");
        assert_eq!(island.s.snapshot().actors[i].hp, hp);
        let (mine, theirs) = (even_fall(&own, end, "own"), even_fall(&other, end, "other"));
        println!(
            "round {round}: {} ticks of fall, {mine} on the own screen, {theirs} on the other, came in at {:?}",
            truth.len(),
            comes.map(|l| (l.age, l.down))
        );
        assert!(mine + 24 >= truth.len(), "{mine} of {}", truth.len());
        // Whoever comes in late sees all that is left.
        let since = comes.map_or(0, |l| l.age);
        let left = truth.iter().filter(|l| l.below() && l.age > since);
        let left = left.count();
        assert!(theirs + 24 >= left, "{theirs} of {left}");
        if round > 0 {
            let l = comes.expect("whoever comes in late sees nobody fall");
            assert!(l.below() && (round == 1) == (l.down == 0), "{l:?}");
        }
    }
    drop((a, b));
    island.close();
}
