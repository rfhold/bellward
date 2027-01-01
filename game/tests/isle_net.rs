//! The jump from the island in the sky, the landing and the way back, between the program `world` in a
//! process of its own and two windows that only know what comes over QUIC.
#![cfg(feature = "minds")]
use bellward_effects::{
    bots::Bonds,
    net::Remote,
    sim::{
        Pad, Server,
        bell::Step,
        isle::LANDING,
        items::{self, Pick},
    },
    terrain::TERRAIN,
};
use bellward_gate::Token;
use glam::{Vec2, vec2};
use std::{
    env, fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const NAME: &str = "Fall";

fn world(home: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_world"));
    c.env("XDG_DATA_HOME", home);
    c
}
/// Runs one order and gives the last word it prints, which is a path.
fn order(home: &Path, args: &[&str]) -> PathBuf {
    let out = world(home).args(args).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let bad = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{args:?}: {text}{bad}");
    text.split_whitespace().last().unwrap().into()
}
/// Ends with the test, however that ends.
struct Runs(Child, PathBuf);
impl Drop for Runs {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
        let _ = fs::remove_dir_all(&self.1);
    }
}

struct Window {
    link: Remote,
    s: Server,
    bonds: Bonds,
}
impl Window {
    fn step(&mut self, pad: Pad) {
        self.link.step(&mut self.s, &mut self.bonds, pad).unwrap();
    }
    fn id(&self) -> usize {
        self.s.snapshot().local
    }
}
/// One tick of the pupil as a window shows it.
#[derive(Clone, Copy, Debug)]
struct Seen {
    at: Vec2,
    lift: f32,
    hp: f32,
    /// Ticks of the fall, whether it is below the cloud, and ticks since the thud.
    leap: Option<(u32, bool, u32)>,
    /// Ticks of the teleport, and in all.
    travel: Option<(u32, u32)>,
}
fn seen(s: &Server, id: usize) -> Option<Seen> {
    let s = s.snapshot();
    let f = s.play.as_ref()?.fighters.get(id)?;
    let a = s.actors.get(id)?;
    (a.kind != bellward_effects::sim::Body::Gone).then(|| Seen {
        at: a.at,
        lift: a.lift,
        hp: a.hp,
        leap: f.leap.map(|l| (l.age, l.below(), l.down)),
        travel: f.travel.map(|t| (t.age, t.span)),
    })
}

struct Both {
    ivy: Window,
    bo: Window,
    next: Instant,
    /// What Bo saw of Ivy.
    told: Vec<Seen>,
}
impl Both {
    fn ivy(&self) -> Seen {
        seen(&self.ivy.s, self.ivy.id()).unwrap()
    }
    /// Both send at 60 Hz, as a window does.
    fn tick(&mut self, pad: Pad) -> Seen {
        let at = self.ivy().at;
        let aim = at + Vec2::X * 5.;
        self.ivy.step(Pad { aim, ..pad });
        self.bo.step(Pad::default());
        self.told.extend(seen(&self.bo.s, self.ivy.id()));
        self.next += Duration::from_micros(16667);
        thread::sleep(self.next.saturating_duration_since(Instant::now()));
        self.ivy()
    }
    fn walk(&mut self, to: Vec2) {
        for _ in 0..900 {
            let way = to - self.ivy().at;
            if way.length() < 0.6 {
                return;
            }
            let movement = way.normalize();
            self.tick(Pad {
                movement,
                ..Pad::default()
            });
        }
        panic!("{:?} does not come to {to}", self.ivy());
    }
    fn has(&self) -> bool {
        let play = self.ivy.s.snapshot().play.as_ref().unwrap();
        let tablet = items::index(items::ISLAND).unwrap();
        play.fighters[self.ivy.id()].gear.owned(tablet) == 1
    }
    fn left(&self) -> usize {
        let play = self.ivy.s.snapshot().play.as_ref().unwrap();
        play.fighters[self.ivy.id()].pupil.unwrap().left().count()
    }
    fn wait(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.tick(Pad::default());
        }
    }
    /// Over the edge, down, and until it stands. Gives where that is.
    fn jump(&mut self, name: &str) -> Vec2 {
        self.walk(vec2(296.8, -441.));
        self.told.clear();
        let hp = self.ivy().hp;
        let (mut own, mut ticks) = (vec![], 0);
        while self.ivy().leap.is_none() {
            ticks += 1;
            assert!(ticks < 900, "it does not fall: {:?}", self.ivy());
            let movement = Vec2::X;
            self.tick(Pad {
                movement,
                ..Pad::default()
            });
        }
        while self.ivy().leap.is_some() {
            assert!(own.len() < 900, "it never stands");
            own.push(self.tick(Pad::default()));
        }
        let end = self.ivy();
        assert_eq!(end.hp, hp);
        assert!(!TERRAIN.sky(end.at) && self.told.len() > 60);
        self.wait(12);
        let told: Vec<_> = (self.told.iter().copied())
            .filter(|s| s.leap.is_some_and(|l| l.1))
            .collect();
        for (who, all) in [("own", &own), ("other", &told)] {
            let below: Vec<_> = all.iter().filter_map(|s| Some((s, s.leap?))).collect();
            let below: Vec<_> = below.into_iter().filter(|(_, l)| l.1).skip(8).collect();
            let lies = below.iter().filter(|(_, l)| l.2 > 0).count();
            let last = below.last().unwrap();
            assert!(last.0.at.distance(end.at) < 0.6, "{who}: {last:?} {end:?}");
            assert!(
                (60..130).contains(&lies),
                "{who}: {lies} ticks on the ground"
            );
            // A window corrects its own body with each picture. The two clocks are not the same, so that can
            // be a tick or two back, as it is for walking. Others are only blended from picture to picture.
            let most = if who == "own" { 2 } else { 0 };
            let (mut even, mut backs) = (0, 0);
            for w in below.windows(2) {
                let ((a, l), (b, m)) = (w[0], w[1]);
                let step = m.0 as i32 - l.0 as i32;
                assert!((-most..=30).contains(&step), "{who}: {l:?} {m:?}");
                assert!(m.2 as i32 >= l.2 as i32 - most, "{who}: {l:?} {m:?}");
                let up = 0.01 + 0.3 * (-step).max(0) as f32;
                assert!(b.lift <= a.lift + up, "{who}: {a:?} {b:?}");
                assert!(b.at.distance(a.at) < 0.5, "{who}: {a:?} {b:?}");
                even += usize::from((0..=2).contains(&step));
                backs += usize::from(step < 0);
            }
            let n = below.len() - 1;
            println!(
                "{name}, {who}: {} ticks seen, {lies} on the ground, {even} of {n} even, {backs} back",
                all.len()
            );
            assert!(even * 10 >= n * 9, "{who}: only {even} of {n} are even");
        }
        end.at
    }
    fn travel(&mut self) {
        let tablet = items::index(items::ISLAND).unwrap();
        let pick = Some(Pick::Travel {
            tablet,
            party: false,
        });
        self.tick(Pad {
            pick,
            ..Pad::default()
        });
        self.wait(20);
        assert!(
            self.ivy().travel.is_some(),
            "it does not begin: {:?}",
            self.ivy()
        );
    }
}

#[test]
fn a_window_jumps_lands_and_comes_back_with_the_tablet() {
    let home = env::temp_dir().join(format!("bellward-isle-net-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    order(&home, &["plant", NAME]);
    let ivy = order(&home, &["add-player", NAME, "Ivy"]);
    let bo = order(&home, &["add-player", NAME, "Bo", "--at", "50,-5"]);
    // Any free ports, never those of a world that somebody plays in.
    let mut child = world(&home)
        .args(["run", NAME, "--port", "0", "--listen", "127.0.0.1:0"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut runs = Runs(child, home);
    let open = |l: &String| l.starts_with("Windows can join at ");
    let first = lines.by_ref().map(Result::unwrap).find(open).unwrap();
    let words: Vec<_> = first.split_whitespace().collect();
    let addr = words[4].parse().unwrap();
    let cert = fs::read(words.last().unwrap()).unwrap();
    println!("{first}");
    let enter = |token: &Path| {
        let token = Token::read(fs::read_to_string(token).unwrap().trim()).unwrap();
        let (mut s, mut bonds) = (Server::new(0), Bonds::default());
        let link = Remote::connect(addr, &cert, token, &mut s, &mut bonds).unwrap();
        Window { link, s, bonds }
    };
    let mut both = Both {
        ivy: enter(&ivy),
        bo: enter(&bo),
        next: Instant::now(),
        told: vec![],
    };
    both.wait(60);
    assert!(TERRAIN.sky(both.ivy().at) && !both.has());
    assert_eq!(both.left(), Step::ALL.len());

    let end = both.jump("first jump");
    assert!(end.distance(LANDING) < 1., "{end}");
    both.wait(30);
    assert!(both.has());

    // A step ends the teleport. It is not used up.
    both.travel();
    both.walk(end + vec2(3., 0.));
    both.wait(30);
    assert!(both.ivy().travel.is_none() && both.has());

    let from = both.ivy().at;
    both.told.clear();
    both.travel();
    let mut ticks = 20;
    while !TERRAIN.sky(both.ivy().at) {
        let now = both.tick(Pad::default());
        ticks += 1;
        assert!(ticks < 2000, "it does not arrive: {now:?}");
    }
    assert!((1740..1900).contains(&ticks), "{ticks} ticks");
    let cast = both.told.iter().filter(|s| s.travel.is_some()).count();
    assert!(cast > 1600, "the other saw {cast} ticks of it");
    println!("back on the island after {ticks} ticks, {cast} of them seen by the other");
    both.wait(30);
    assert!(both.has() && both.left() == Step::ALL.len());
    assert!(
        seen(&both.bo.s, both.ivy.id()).is_none(),
        "it is still below"
    );

    // Each later jump ends where the tablet was used.
    let end = both.jump("second jump");
    assert!(end.distance(from) < 1., "{end} and not {from}");
    drop(both);

    let pid = runs.0.id().to_string();
    assert!(
        Command::new("kill")
            .args(["-INT", &pid])
            .status()
            .unwrap()
            .success()
    );
    assert!(runs.0.wait().unwrap().success());
}
