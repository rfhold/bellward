use super::*;
use crate::{
    bots::{Bond, Bonds},
    link::sheet::{Folder, Ground, Sheet},
    sim::{
        Action, Beast, Body, Deed, Part, Skill, Touch,
        items::{self, Pick},
        mounts::{Mount, Order},
        start::START,
    },
    terrain::CRATER,
};
use bellward_gate::{Token, Tokens};
use glam::{Vec2, vec2};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    process::Command,
    thread,
    time::{Duration, Instant},
};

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

fn delayed_poses(world: &World) {
    let mut server = Server::river(&[person(0), person(1)]);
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

#[test]
fn controls_do_not_include_a_position_or_a_speed() {
    let mut keys = Keys {
        seq: 1,
        turn: 0,
        seen: 0,
        pad: movement(Vec2::X),
        target_life: None,
        bond: None,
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

#[test]
fn two_windows_in_one_saved_world() {
    if std::env::var_os("BELL_NET_TEST").is_none() {
        let path = std::env::temp_dir().join(format!("bellward-quic-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let status = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "net::tests::two_windows_in_one_saved_world",
                "--nocapture",
            ])
            .env("XDG_DATA_HOME", &path)
            .env("BELL_NET_TEST", "1")
            .status()
            .unwrap();
        fs::remove_dir_all(path).unwrap();
        assert!(status.success());
        return;
    }
    let [ash, elm, fir] = found();
    let mut island = Island::open();
    delayed_poses(&island.world);
    saddle_and_cargo(&island.world);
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
    drop(b);
    island.close();
}
