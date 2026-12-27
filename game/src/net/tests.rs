use super::*;
use crate::{
    bots::{Bond, Bonds},
    link::sheet::{Folder, Ground, Sheet},
    sim::{
        Body,
        items::{self, Pick},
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
    fn send(&mut self, pad: Pad) {
        self.link.step(&mut self.s, &mut self.bonds, pad).unwrap();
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
        let (addr, cert, token) = (
            self.host.address(),
            self.cert.clone(),
            Token::read(text).unwrap(),
        );
        let visitor = thread::spawn(move || {
            let (mut s, mut bonds) = (Server::new(0), Bonds::default());
            let link = Remote::connect(addr, &cert, token, &mut s, &mut bonds)?;
            Ok(Visitor { s, bonds, link })
        });
        self.until(|_| visitor.is_finished());
        visitor.join().unwrap()
    }

    fn close(self) {
        drop(self.host);
        self.world.try_close(&self.s).unwrap();
    }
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
    let picture = Picture::of(&island.world, island.s.snapshot(), i, 0, 0, vec![], None);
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
    a.link.bond(Bond::Befriend("Fir".into()));
    a.send(Pad::default());
    a.send(Pad {
        pick: Some(Pick::Possess(Some(j))),
        ..Pad::default()
    });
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

    let away = CRATER + vec2(86., 0.);
    island.s.stage().0[j].at = away;
    let life = island.s.snapshot().play.as_ref().unwrap().fighters[j].life;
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
    let b = island.enter(&fir).unwrap();
    assert_eq!(b.s.snapshot().controlled().gear.count(item), 1);
    drop(b);
    island.close();
}
