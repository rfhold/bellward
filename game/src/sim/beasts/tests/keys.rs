//! Somebody leads each kind of mob and does all that it can do, with nothing but the keys.
use super::*;
use crate::sim::{
    ails::Ail,
    land,
    rules::{Event, Refusal},
};

/// A mob that is led, and a person who stands where they are put.
struct Led {
    s: Server,
    key: Option<Button>,
    aim: Vec2,
    go: Vec2,
    /// The keys of the person.
    them: Pad,
    /// All that was rooted in the field.
    trees: Vec<(usize, Actor)>,
}
/// Every metre of the small field.
fn field() -> impl Iterator<Item = Vec2> {
    (-20..=20).flat_map(|z| (-20..=20).map(move |x| vec2(x as f32, z as f32)))
}
/// The place closest to the middle with so many metres of dry ground around it.
fn dry(room: f32) -> Vec2 {
    let wet: Vec<Vec2> = field().filter(|p| land::depth(*p) > 0.).collect();
    let free =
        |p: &Vec2| p.abs().max_element() + room < 20.5 && wet.iter().all(|w| w.distance(*p) > room);
    let all = field().filter(free);
    let first = all.min_by(|a, b| a.length().total_cmp(&b.length()));
    first.expect("no dry ground")
}
/// The middle of the deepest water.
fn pond() -> Vec2 {
    let deep = |p: &Vec2| -> f32 {
        let round = (0..8).map(|k| *p + Vec2::from_angle(k as f32 * 0.785) * 1.5);
        round.map(land::depth).sum::<f32>() + land::depth(*p)
    };
    field().max_by(|a, b| deep(a).total_cmp(&deep(b))).unwrap()
}
impl Led {
    fn new(kind: Beast, kit: &[&'static str]) -> Self {
        let people = [part("One", AT, &[]), part("Two", AT + Vec2::X * 6., kit)];
        let mut s = Server::crowd(5, &people);
        (0..2).for_each(|i| s.endless(i, true));
        let (actors, play) = s.stage();
        play.items.clear();
        let mut trees = vec![];
        for (i, a) in actors
            .iter_mut()
            .enumerate()
            .filter(|(_, a)| a.kind.rooted())
        {
            trees.push((i, *a));
            (a.kind, a.hp) = (Body::Gone, 0.);
        }
        s.become_beast(kind);
        let mut out = Self {
            s,
            key: None,
            aim: Vec2::ZERO,
            go: Vec2::ZERO,
            them: Pad::default(),
            trees,
        };
        out.stand(dry(9.));
        out.put(out.me().at - Vec2::ONE * 8.);
        out
    }
    /// Puts the mob there, so that it looks along X.
    fn stand(&mut self, at: Vec2) {
        let (actors, play) = self.s.stage();
        (actors[0].at, actors[0].dir, actors[0].lift) = (at, Vec2::X, 0.);
        play.fighters[0].previous_at = at;
        self.aim = at + Vec2::X * 20.;
    }
    /// Puts the person there.
    fn put(&mut self, at: Vec2) {
        let (actors, play) = self.s.stage();
        actors[1].at = at;
        play.fighters[1].previous_at = at;
    }
    fn me(&self) -> Actor {
        self.s.snapshot().actors[0]
    }
    fn other(&self) -> Actor {
        self.s.snapshot().actors[1]
    }
    fn play(&self) -> &crate::sim::play::Play {
        self.s.snapshot().play.as_ref().unwrap()
    }
    fn body(&self) -> &Animal {
        self.play().fighters[0].beast.as_ref().unwrap()
    }
    fn holds(&self) -> bool {
        self.play().fighters[1].ails.has(Ail::Hold)
    }
    fn tick(&mut self) {
        let pad = Pad {
            aim: self.aim,
            ground: self.aim,
            movement: self.go,
            press: self.key,
            ..Default::default()
        };
        self.s.play_step([pad, self.them]);
    }
    fn wait(&mut self, ticks: usize) {
        (0..ticks).for_each(|_| self.tick());
    }
    /// Goes on until this is so. False if it takes longer than that.
    fn until(&mut self, most: usize, done: impl Fn(&Self) -> bool) -> bool {
        (0..most).any(|_| {
            self.tick();
            done(self)
        })
    }
    fn tap(&mut self, key: Button) {
        self.key = Some(key);
        self.tick();
        self.key = None;
    }
    fn is_at(&self, place: Place) -> bool {
        let b = self.body();
        let goal = match place {
            Place::Ground => 0.,
            Place::Air => b.kind.row().flies.unwrap().height,
            Place::Thread => 3.,
            Place::Under => -1.55,
        };
        b.place == place && b.act.is_none() && (self.me().lift - goal).abs() < 0.06
    }
    /// Brings it there with its own keys.
    fn bring(&mut self, place: Place) {
        match place {
            Place::Ground => return,
            Place::Air => {}
            Place::Under => self.stand(pond()),
            Place::Thread => {
                let free = |t: &&(usize, Actor)| {
                    let at = t.1.at + Vec2::Y * 2.;
                    (0..5).all(|k| land::depth(at + Vec2::Y * k as f32) == 0.)
                        && at.y < 15.
                        && t.1.kind == Body::Post
                };
                let &(i, tree) = self.trees.iter().find(free).expect("no tree");
                self.s.stage().0[i] = tree;
                self.stand(tree.at + Vec2::Y * 2.);
            }
        }
        let kind = self.body().kind;
        let mut all = kind.row().moves.iter();
        let way = all.find(|m| matches!(m.what, What::Go(to) if to == place));
        self.wait(30);
        self.tap(way.unwrap().button);
        let there = self.until(700, |t| t.is_at(place));
        let (b, p) = (self.body(), self.me());
        assert!(
            there,
            "a {} is at {} in {:?}, {:?}",
            kind.name(),
            p.lift,
            b.place,
            b.act
        );
    }
}
/// Where somebody has to stand for this blow, as seen from the middle of the body.
fn mark(kind: Beast, clip: Clip, blow: Blow) -> Vec2 {
    let tip = kind.model().tip(clip);
    let [rear, front] = kind.model().reach;
    match blow.way {
        Way::Front => Vec2::X * (tip.unwrap_or(front) + blow.reach + blow.far * 0.6),
        Way::Rear => -Vec2::X * (tip.unwrap_or(-rear) + blow.reach),
        Way::Round => Vec2::Y * (blow.reach * 0.7 + blow.far.min(8.) * 0.6),
    }
}
/// Does this one, and looks at what comes of it.
fn try_it(kind: Beast, number: usize) {
    let row = kind.row();
    let m = &row.moves[number];
    let might = Numbers::default().animal(kind).moves[number];
    let name = format!("{} of a {}", m.name, kind.name());
    let casts = matches!(m.what, What::Brace | What::Go(Place::Under));
    let kit: &[&'static str] = if casts { &["G04"] } else { &[] };
    let mut t = Led::new(kind, kit);
    t.bring(m.from);
    let from = t.me().at;
    match m.what {
        What::Leap => {
            t.tap(m.button);
            assert!(t.body().leaping(), "{name}");
            t.wait(90);
            assert!(t.me().at.distance(from) > 0.2 * row.paces[1], "{name}");
        }
        What::Blow(blow) => {
            let at = from + mark(kind, m.clip, blow);
            t.put(at);
            (t.aim, t.key) = (at, Some(m.button));
            let hit = t.until(500, |t| t.other().hp < 100.);
            let (p, q) = (t.me(), t.other());
            let gap = p.at.distance(q.at);
            assert!(
                hit,
                "{name} misses at {gap:.2} m, {} {:?}",
                p.lift,
                t.body().act
            );
            let took = 100. - q.hp;
            println!(
                "{name}: {took} at {gap:.2} m after a way of {:.2} m",
                p.at.distance(from)
            );
            assert!((took - might.damage).abs() < 0.01, "{name} takes {took}");
            t.key = None;
            assert!(
                t.until(400, |t| t.is_at(Place::Ground)),
                "{name} never ends"
            );
        }
        What::Roll => {
            let bite = row.moves.iter().find_map(|m| match m.what {
                What::Blow(blow) if blow.grips => Some(blow),
                _ => None,
            });
            let at = from + mark(kind, Clip::Striking, bite.unwrap());
            t.put(at);
            (t.aim, t.key) = (at, Some(m.button));
            assert!(t.until(200, |t| t.holds()), "{name}: no hold");
            let (mut old, mut lost, mut far) = (t.other().hp, vec![], 0f32);
            for k in 0..240 {
                t.tick();
                let hp = t.other().hp;
                if hp < old {
                    lost.push(old - hp);
                }
                old = hp;
                if k > 40 && t.holds() {
                    far = far.max(t.other().at.distance(t.me().at));
                }
            }
            println!("{name}: {lost:?}, at most {far:.2} m away");
            // The next bite may already have come.
            assert!(lost.len() >= 3, "{name}: {lost:?}");
            assert!(
                lost[..3].iter().all(|l| (l - might.damage).abs() < 0.01),
                "{lost:?}"
            );
            assert!(
                far < kind.model().tip(Clip::Striking).unwrap() + 0.9,
                "{name}: {far}"
            );
            t.key = None;
            t.wait(120);
            assert!(!t.holds() && t.body().act.is_none(), "{name} never ends");
        }
        What::Brace => {
            let pushed = |firm: bool| {
                let mut t = Led::new(kind, kit);
                let from = t.me().at;
                t.put(from + Vec2::X * 3.);
                t.key = firm.then_some(m.button);
                t.wait(40);
                t.them = Pad {
                    aim: from,
                    ground: from,
                    power: 1,
                    action: Some(Action::Cast(Spell::Push)),
                    ..Default::default()
                };
                let far = (0..150).fold(0f32, |far, k| {
                    if k == 60 {
                        // It gathers for as long as the key is down.
                        t.them.action = None;
                    }
                    t.tick();
                    far.max(t.me().at.distance(from))
                });
                (far, t.play().fighters[0].doll.is_some())
            };
            let (loose, firm) = (pushed(false), pushed(true));
            println!("{name}: a push moves it {loose:?}, and {firm:?} when it stands firm");
            assert!(loose.0 > 0.3 && firm.0 < 0.05 && !firm.1, "{name}");
        }
        What::Cry(what, _) => {
            t.tap(m.button);
            let heard = |t: &Led| t.play().cries.iter().any(|c| c.what == what && c.by == 0);
            assert!(t.until(200, heard), "nobody hears the {name}");
            assert!(
                t.until(200, |t| t.is_at(Place::Ground) && !heard(t)),
                "{name} never ends"
            );
        }
        What::Take => {
            let thing = Thing::new(items::index("A02").unwrap());
            let at = from + Vec2::X * kind.model().tip(m.clip).unwrap();
            let (actors, play) = t.s.stage();
            play.lay(thing, at, 0., actors);
            t.tap(m.button);
            t.wait(120);
            assert!(
                t.body().holds.is_some() && t.play().items.is_empty(),
                "{name}"
            );
            t.tap(m.button);
            t.wait(120);
            assert!(
                t.body().holds.is_none() && t.play().items.len() == 1,
                "{name}"
            );
        }
        What::Web => {
            let at = from + Vec2::X * 5.;
            t.put(at);
            t.aim = at;
            t.tap(m.button);
            assert!(t.until(150, Led::holds), "the {name} meets nobody");
            t.them = Pad {
                movement: Vec2::Y,
                aim: at + Vec2::Y * 9.,
                sprint: true,
                ..Default::default()
            };
            let at = t.other().at;
            t.wait(60);
            let gone = t.other().at.distance(at);
            assert!(gone < 0.1, "{name}: {gone} m");
            assert!(
                t.until(150, |t| t.other().at.distance(at) > 1.),
                "{name} never ends"
            );
        }
        What::Go(Place::Ground) => {
            t.tap(m.button);
            assert!(
                t.until(700, |t| t.is_at(Place::Ground)),
                "{name}: {}",
                t.me().lift
            );
        }
        What::Go(to) => {
            t.bring(to);
            let from = t.me().at;
            if to == Place::Air {
                t.go = Vec2::X;
                t.wait(60);
                let (way, pace) = (t.me().at.distance(from), row.flies.unwrap().pace);
                println!("{name}: {way:.1} m in the first second up there");
                assert!(way > pace * 0.4, "{name}: {way}");
            }
            if to == Place::Under {
                // What bursts and burns above it does not get to it.
                let bank = field().filter(|p| land::depth(*p) == 0.);
                let near = bank.min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
                t.put(near.unwrap());
                t.them = Pad {
                    aim: from,
                    ground: from,
                    power: 1,
                    action: Some(Action::Cast(Spell::Beam)),
                    ..Default::default()
                };
                t.wait(180);
                assert_eq!(t.me().hp, whole(kind), "{name}");
                t.tap(m.button);
                assert!(
                    t.until(200, |t| t.body().place == Place::Ground),
                    "{name} never ends"
                );
                assert!(
                    t.until(200, |t| t.me().hp < whole(kind)),
                    "{name}: safe up there too"
                );
            }
        }
        What::Breath(_) => {
            let at = from + Vec2::X * (kind.model().tip(m.clip).unwrap() + 3.);
            t.put(at);
            (t.aim, t.key) = (at, Some(m.button));
            let [begins, ends] = kind.model().hold(m.clip).unwrap();
            t.wait((begins / DT) as usize);
            assert_eq!(t.other().hp, 100., "{name} comes without a sign");
            let (mut old, mut most, mut hot) = (100., 0f32, 0);
            for _ in 0..((ends - begins) / DT) as usize {
                t.tick();
                let now = t.other().hp;
                (most, hot) = (most.max(old - now), hot + u32::from(now < old));
                old = now;
            }
            let second = most / DT;
            println!(
                "{name}: {:.1} in {hot} ticks, at most {second:.1} a second",
                100. - old
            );
            assert!(
                (second - might.damage).abs() < 0.02 * might.damage,
                "{name}: {second}"
            );
            assert!(hot > 12, "{name} meets nobody");
        }
        What::Arm(Action::Block) => {
            let hurt = |guard: bool| {
                let mut t = Led::new(kind, &["A01"]);
                arm(&mut t.s, &["A01", "H01"]);
                let from = t.me().at;
                t.put(from + Vec2::X * 1.3);
                t.key = guard.then_some(m.button);
                t.wait(20);
                t.them = Pad {
                    aim: from,
                    ground: from,
                    action: Some(Action::Sword),
                    ..Default::default()
                };
                t.wait(40);
                whole(kind) - t.me().hp
            };
            let (open, shut) = (hurt(false), hurt(true));
            println!("{name}: a blow takes {open}, and {shut} behind the shield");
            assert!(open > 5. && shut == 0., "{name}: {open} and {shut}");
        }
        What::Arm(weapon) => {
            let far = weapon == Action::Bow;
            let ids = if far { ["C01", "D01"] } else { ["A01", "H01"] };
            arm(&mut t.s, &ids);
            let at = from + Vec2::X * if far { 6. } else { 1.3 };
            t.put(at);
            (t.aim, t.key) = (at, Some(m.button));
            if far {
                // The arrow flies when the key comes up.
                t.wait(100);
                assert_eq!(t.other().hp, 100., "{name} comes too early");
                t.key = None;
            }
            assert!(t.until(120, |t| t.other().hp < 100.), "{name} misses");
            let took = 100. - t.other().hp;
            assert!((took - might.damage).abs() < 0.01, "{name} takes {took}");
        }
        What::Cast(_) => {
            let at = from + Vec2::X * (kind.model().reach[1] + 4.);
            t.put(at);
            t.aim = at;
            t.tap(m.button);
            t.wait((kind.model().length(m.clip) / DT) as usize);
            let (took, far) = (100. - t.other().hp, t.other().at.distance(at));
            println!("{name}: thrown {far:.1} m, takes {took:.1}");
            let beats = took / might.damage;
            let whole = (beats - beats.round()).abs() < 0.01 && beats > 0.5;
            assert!(far > 1. && whole, "{name}: {far} m, {took}");
        }
    }
}
#[test]
fn somebody_leads_each_kind_and_does_all_that_it_can_do() {
    let mut wrong = vec![];
    for &kind in Beast::ALL {
        for number in 0..kind.row().moves.len() {
            // One look shows everything that is wrong.
            if let Err(e) = std::panic::catch_unwind(|| try_it(kind, number)) {
                let text = e.downcast_ref::<String>().cloned();
                wrong.push(text.unwrap_or_else(|| format!("{} {number}", kind.name())));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
/// Puts these into its hands.
pub(super) fn arm(s: &mut Server, ids: &[&str]) {
    let gear = &mut s.stage().1.fighters[0].gear;
    *gear = items::Gear::default();
    for id in ids {
        gear.equip(items::index(id).unwrap());
    }
}
#[test]
fn bones_gather_once_unless_a_push_scatters_them() {
    let kind = Beast::Skeleton;
    for push in [false, true] {
        let mut t = Led::new(kind, &["G04"]);
        let from = t.me().at;
        t.put(from + Vec2::X * 3.);
        t.wait(10);
        t.s.stage().0[0].hp = 0.;
        t.wait(60);
        assert!(t.play().fighters[0].doll.is_some());
        if push {
            t.them = Pad {
                aim: from,
                ground: from,
                power: 1,
                action: Some(Action::Cast(Spell::Push)),
                ..Default::default()
            };
            t.wait(40);
            t.them.action = None;
        }
        let stands = t.until(240, |t| t.me().hp > 0.);
        assert_eq!(stands, !push);
        let f = &t.play().fighters[0];
        if push {
            // A shin and its foot are not held together any more.
            let j = f.joints(&t.me(), t.s.snapshot().tick);
            let apart = [(5, 6), (11, 12), (8, 9), (14, 15), (3, 4)];
            let most = apart
                .map(|(a, b)| j[a].distance(j[b]))
                .into_iter()
                .fold(0., f32::max);
            assert!(most > 0.7, "{most}");
            continue;
        }
        assert_eq!(t.me().hp, whole(kind) * 0.5);
        let up = |t: &Led| {
            let f = &t.play().fighters[0];
            f.doll.is_none() && f.recovery == 0
        };
        assert!(t.until(150, up));
        t.s.stage().0[0].hp = 0.;
        assert!(!t.until(300, |t| t.me().hp > 0.), "it stands a second time");
    }
}
#[test]
fn a_mob_is_told_where_it_cannot_go() {
    for (kind, place) in [
        (Beast::Spider, Place::Thread),
        (Beast::Crocodile, Place::Under),
    ] {
        let mut t = Led::new(kind, &[]);
        let mut all = kind.row().moves.iter();
        let way = all.find(|m| matches!(m.what, What::Go(to) if to == place));
        t.tap(way.unwrap().button);
        let told = t.play().fighters[0]
            .events
            .iter()
            .any(|e| matches!(e, Event::Refused(Refusal::Nowhere(to)) if *to == place));
        assert!(told, "a {}", kind.name());
        t.wait(30);
        assert!(t.is_at(Place::Ground), "a {}", kind.name());
    }
}
