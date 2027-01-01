//! Somebody leads each kind of mob and does all that it can do, with nothing but the keys.
use super::*;
use crate::sim::{
    ails::{Ail, Bout},
    land,
    play::Natural,
    rules::{Event, Refusal},
};

/// A mob that is led, and a person who stands where they are put.
pub(super) struct Led {
    pub s: Server,
    pub key: Option<Button>,
    pub aim: Vec2,
    pub go: Vec2,
    pub haste: bool,
    /// The keys of the person.
    pub them: Pad,
    /// All that was rooted in the field.
    pub trees: Vec<(usize, Actor)>,
    possessed: bool,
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
    pub fn new(kind: Beast, kit: &[&'static str]) -> Self {
        let people = [
            part("One", AT, &[]),
            part("Two", AT + Vec2::X * 6., kit),
            part("Three", AT + Vec2::X * 9., &[]),
        ];
        let mut s = Server::crowd(5, &people);
        (0..3).for_each(|i| s.endless(i, true));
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
        let mut out = Self::of(s);
        out.trees = trees;
        out.stand(dry(9.));
        out.put(out.me().at - Vec2::ONE * 8.);
        out.seat(2, out.me().at + vec2(8., -8.), 0.);
        out
    }
    pub(super) fn possessed(kind: Beast, kit: &[&'static str]) -> Self {
        let mut t = Self::new(kind, kit);
        t.seat(2, vec2(-18., -18.), 0.);
        assert!(t.s.stage().1.mark(2, true));
        let mut pads = [Pad::default(); 3];
        pads[2].pick = Some(items::Pick::Possess(Some(0)));
        t.s.play_step(pads);
        assert_eq!(t.s.snapshot().leads(2), 0);
        t.possessed = true;
        t
    }
    /// Among houses, rivers and the wild herds.
    pub fn outside(kind: Beast) -> Self {
        let near = [Vec2::ZERO, Vec2::X * 2.].map(|by| part("One", START + by, &[]));
        let mut s = Server::river(&near);
        (0..2).for_each(|i| s.endless(i, true));
        s.become_beast(kind);
        Self::of(s)
    }
    fn of(s: Server) -> Self {
        Self {
            s,
            key: None,
            aim: Vec2::ZERO,
            go: Vec2::ZERO,
            haste: false,
            them: Pad::default(),
            trees: vec![],
            possessed: false,
        }
    }
    /// Puts the mob there, so that it looks along X.
    pub fn stand(&mut self, at: Vec2) {
        self.seat(0, at, 0.);
        self.s.stage().0[0].dir = Vec2::X;
        self.aim = at + Vec2::X * 20.;
    }
    /// Puts the person there.
    pub fn put(&mut self, at: Vec2) {
        self.seat(1, at, self.other().lift);
    }
    pub fn seat(&mut self, id: usize, at: Vec2, lift: f32) {
        let (actors, play) = self.s.stage();
        (actors[id].at, actors[id].lift) = (at, lift);
        play.fighters[id].previous_at = at;
    }
    pub fn me(&self) -> Actor {
        self.s.snapshot().actors[0]
    }
    pub fn other(&self) -> Actor {
        self.s.snapshot().actors[1]
    }
    pub fn play(&self) -> &crate::sim::play::Play {
        self.s.snapshot().play.as_ref().unwrap()
    }
    /// The part that only a mob has.
    pub fn part(&mut self) -> &mut Animal {
        self.s.stage().1.fighters[0].beast.as_mut().unwrap()
    }
    pub fn told(&self, why: Refusal) -> bool {
        let mut all = self.play().fighters[0].events.iter();
        all.any(|e| *e == Event::Refused(why))
    }
    pub fn body(&self) -> &Animal {
        self.play().fighters[0].beast.as_ref().unwrap()
    }
    pub fn holds(&self) -> bool {
        self.play().fighters[1].ails.has(Ail::Hold)
    }
    pub fn tick(&mut self) {
        let pad = Pad {
            aim: self.aim,
            ground: self.aim,
            movement: self.go,
            sprint: self.haste,
            press: self.key,
            ..Default::default()
        };
        if self.possessed {
            assert_eq!(self.s.snapshot().leads(2), 0);
            self.s.play_step([Pad::default(), self.them, pad]);
        } else {
            self.s.play_step([pad, self.them]);
        }
    }
    pub fn wait(&mut self, ticks: usize) {
        (0..ticks).for_each(|_| self.tick());
    }
    /// Goes on until this is so. False if it takes longer than that.
    pub fn until(&mut self, most: usize, done: impl Fn(&Self) -> bool) -> bool {
        (0..most).any(|_| {
            self.tick();
            done(self)
        })
    }
    pub fn tap(&mut self, key: Button) {
        self.key = Some(key);
        self.tick();
        self.key = None;
    }
    pub fn is_at(&self, place: Place) -> bool {
        let b = self.body();
        let goal = match place {
            Place::Ground | Place::Sand => 0.,
            Place::Air => b.kind.row().flies.unwrap().height,
            Place::Thread => 3.,
            Place::Under => -1.55,
        };
        b.place == place && b.act.is_none() && (self.me().lift - goal).abs() < 0.06
    }
    /// Puts it where it can go there from, and says with which key.
    fn before(&mut self, place: Place) -> Button {
        match place {
            Place::Ground | Place::Air | Place::Sand => {}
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
        let mut all = self.body().kind.row().moves.iter();
        let way = all.find(|m| matches!(m.what, What::Go(to) if to == place));
        self.wait(30);
        way.unwrap().button
    }
    /// Brings it there with its own keys.
    pub fn bring(&mut self, place: Place) {
        if place == Place::Ground {
            return;
        }
        let (kind, key) = (self.body().kind, self.before(place));
        self.tap(key);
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
        // At somebody behind it, to whom it turns.
        Way::Front if clip == Clip::Backhand => -Vec2::X * (tip.unwrap_or(front) + blow.reach),
        Way::Front => Vec2::X * (tip.unwrap_or(front) + blow.reach + blow.far * 0.6),
        Way::Rear => -Vec2::X * (tip.unwrap_or(-rear) + blow.reach),
        Way::Round => Vec2::Y * (blow.reach * 0.7 + blow.far.min(8.) * 0.6),
    }
}
/// Does this one, and looks at what comes of it.
pub(super) fn try_it(kind: Beast, number: usize) {
    let row = kind.row();
    let m = &row.moves[number];
    let might = Numbers::default().animal(kind).moves[number];
    let name = format!("{} of a {}", m.name, kind.name());
    let casts = matches!(m.what, What::Brace | What::Go(Place::Under));
    let kit: &[&'static str] = if casts { &["G04"] } else { &[] };
    let mut t = Led::possessed(kind, kit);
    t.bring(m.from);
    match m.needs {
        Some(Action::Bow) => arm(&mut t.s, &["C01", "D01"]),
        Some(_) => arm(&mut t.s, &["A01", "H01"]),
        None => {}
    }
    let from = t.me().at;
    match m.what {
        What::Hoof(Hoof::Burst) => {
            t.tap(m.button);
            t.wait(25);
            assert!(t.me().at.distance(from) > row.paces[2] * 26. * DT);
            assert!(t.until(45, |t| t.body().free()));
        }
        What::Hoof(Hoof::Climb) => {
            t.tap(m.button);
            assert!(t.until(80, |t| t.me().lift > kind.model().rise(m.clip) * 0.85));
            assert!(t.until(120, |t| t.body().free() && t.me().lift == 0.));
            assert!(t.me().at.distance(from) > 1.);
        }
        What::Hoof(Hoof::Charge) => {
            t.put(from + Vec2::X * 7.);
            t.aim = t.other().at;
            t.tap(m.button);
            t.wait(80);
            assert_eq!(t.me().at, from);
            assert!(t.until(80, |t| t.other().hp < 100.));
            assert!(t.me().at.distance(from) > 4.);
            t.wait(60);
            assert_eq!(100. - t.other().hp, might.damage);
        }
        What::Hoof(Hoof::Flash) => {
            t.put(from + Vec2::X * 5.);
            t.tap(m.button);
            let blind = |t: &Led| t.play().fighters[1].ails.has(Ail::Blind);
            assert!(!t.until(40, blind));
            assert!(t.until(10, blind));
            assert!(!t.play().fighters[0].ails.has(Ail::Blind));
            assert!(t.until(130, |t| !blind(t)));
        }
        What::Hoof(Hoof::Heal) => {
            let hurt = whole(kind) * 0.5;
            t.s.stage().0[0].hp = hurt;
            t.key = Some(m.button);
            t.wait(40);
            assert_eq!(t.me().hp, hurt);
            t.wait(200);
            assert!((t.me().hp - hurt - might.damage).abs() < 0.05);
        }
        What::Wing(which) => super::wings::exercise(t, which, m.button),
        What::Boss(skill) => super::boss::try_skill(t, m.button, skill),
        What::Upright(u) => upright::try_it(&mut t, m, u, might.damage),
        What::Leap => {
            t.tap(m.button);
            assert!(t.body().leaping(), "{name}");
            t.wait(90);
            assert!(t.me().at.distance(from) > 0.2 * row.paces[1], "{name}");
        }
        What::Hop(far) => {
            let dir = t.me().dir;
            t.tap(m.button);
            t.wait(90);
            let back = (from - t.me().at).dot(dir);
            assert!((back - far).abs() < 0.3, "{name} goes {back:.2} m back");
            assert!(t.body().free(), "{name} never ends");
        }
        What::Blow(blow) => {
            let at = from + mark(kind, m.clip, blow);
            if m.clip == Clip::Claw {
                // It follows another one.
                t.aim = at;
                t.tap(m.button);
                assert!(t.until(90, |t| t.body().links()), "{name}");
            }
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
            if let Some((ail, _, _)) = might.leaves {
                assert!(
                    t.play().fighters[1].ails.has(ail),
                    "{name} leaves no {ail:?}"
                );
            }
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
                let mut t = Led::possessed(kind, kit);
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
        What::Spit => {
            let at = from + Vec2::X * 5.;
            t.put(at);
            t.aim = at;
            t.tap(m.button);
            let slow = |t: &Led| t.play().fighters[1].ails.has(Ail::Slow);
            assert!(t.until(60, |t| !t.play().webs.is_empty()));
            assert!(!slow(&t));
            assert!(t.until(30, slow));
            assert!(t.play().webs.is_empty());
            t.them.movement = Vec2::Y;
            t.wait(60);
            let pace = t.other().locomotion.length();
            assert!(pace > 0.);
            assert!(t.until(130, |t| !slow(t)));
            t.wait(15);
            assert!(t.other().locomotion.length() > pace * 1.6);
        }
        What::Web => {
            let (_, holds, _) = might.leaves.expect("a web holds");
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
                t.until(holds as usize, |t| t.other().at.distance(at) > 1.),
                "{name} never ends"
            );
        }
        What::Go(Place::Ground) => {
            t.tap(m.button);
            if m.from == Place::Sand {
                assert_eq!(t.body().act.unwrap().clip, Clip::Emerge);
                assert!(!t.body().buried());
            }
            assert!(
                t.until(700, |t| t.is_at(Place::Ground)),
                "{name}: {}",
                t.me().lift
            );
        }
        What::Go(to) => {
            t.bring(to);
            let from = t.me().at;
            if to == Place::Sand {
                t.go = Vec2::X;
                t.tap(Button::Left);
                t.wait(60);
                assert!(t.body().buried());
                assert_eq!(t.me().at, from);
            }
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
                let mut t = Led::possessed(kind, &["A01"]);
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
            // At the bones, wherever the body fell.
            let there = t.me().at;
            t.them = Pad {
                aim: there,
                ground: there,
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
        assert_eq!(t.me().hp, whole(kind) * 0.25);
        let up = |t: &Led| {
            let f = &t.play().fighters[0];
            f.doll.is_none() && f.recovery == 0
        };
        assert!(t.until(150, up));
        assert_ne!(t.body().doing, Doing::Down);
        t.s.stage().0[0].hp = 0.;
        assert!(!t.until(300, |t| t.me().hp > 0.), "it stands a second time");
    }
}
#[test]
fn a_possessed_scorpion_sinks_and_rises_without_changing_floors() {
    let mut t = Led::possessed(Beast::Scorpion, &[]);
    let start = t.me();
    let hips = |t: &Led| t.body().limbs(&t.me(), 0.)[0].at.y;
    let standing = hips(&t);
    t.go = Vec2::X;
    t.tap(Button::Space);
    t.wait(80);
    assert_eq!(t.body().act.unwrap().clip, Clip::Dig);
    assert!(hips(&t) < standing - 0.35);
    assert!(t.until(20, |t| t.body().buried()));
    t.tap(Button::Space);
    assert!(hips(&t) < standing - 0.35);
    t.wait(65);
    assert!(hips(&t) > standing - 0.15);
    assert_eq!(t.me().at, start.at);
    assert_eq!(t.me().lift, start.lift);
    assert!(t.until(20, |t| t.is_at(Place::Ground)));
    t.wait(30);
    assert!(t.me().at.x > start.at.x + 0.1);
}
#[test]
fn death_exposes_a_buried_scorpion_and_releases_its_leader() {
    let mut t = Led::possessed(Beast::Scorpion, &[]);
    t.bring(Place::Sand);
    t.s.stage().0[0].hp = 0.;
    t.tick();
    assert_eq!(t.s.snapshot().leads(2), 2);
    assert!(!t.body().buried());
    assert!(t.play().fighters[0].doll.is_some());
}
#[test]
fn missed_spit_never_lies_in_wait_like_a_web() {
    let mut t = Led::possessed(Beast::Camel, &[]);
    t.aim = t.me().at + Vec2::X * 6.;
    t.tap(Button::Right);
    assert!(t.until(60, |t| !t.play().webs.is_empty()));
    assert!(t.until(40, |t| t.play().webs.is_empty()));
    t.put(t.aim);
    t.wait(5);
    assert!(!t.play().fighters[1].ails.has(Ail::Slow));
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
        assert!(t.told(Refusal::Nowhere(place)), "a {}", kind.name());
        t.wait(30);
        assert!(t.is_at(Place::Ground), "a {}", kind.name());
    }
}

/// Even the shortest press lasts for more than a tick.
#[test]
fn a_key_that_stays_down_goes_there_and_not_back_again() {
    for (kind, place) in [
        (Beast::Spider, Place::Thread),
        (Beast::Raven, Place::Air),
        (Beast::Dragon, Place::Air),
        (Beast::Crocodile, Place::Under),
        (Beast::Scorpion, Place::Sand),
    ] {
        let name = kind.name();
        let mut t = Led::new(kind, &[]);
        let key = t.before(place);
        t.key = Some(key);
        assert!(
            t.until(700, |t| t.is_at(place)),
            "a {name} never gets there"
        );
        t.wait(200);
        assert!(t.is_at(place), "a {name} goes back by itself");
        t.key = None;
        t.tick();
        t.key = Some(key);
        assert!(t.until(700, |t| t.is_at(Place::Ground)), "a {name} stays");
        t.wait(200);
        assert!(t.is_at(Place::Ground), "a {name} goes there again");
    }
}
#[test]
fn a_key_pressed_during_the_last_move_works_after_it() {
    let mut t = Led::new(Beast::Donkey, &[]);
    t.aim = t.me().at - Vec2::X * 3.;
    t.tap(Button::Left);
    let name = |t: &Led| t.body().current().map(|m| m.name);
    assert_eq!(name(&t), Some("kick"));
    t.wait(10);
    t.key = Some(Button::Right);
    t.tick();
    assert_eq!(name(&t), Some("kick"));
    assert!(t.until(140, |t| name(t) == Some("stand firm")));
    // It is told once why nothing comes of a key, not in every tick.
    let mut t = Led::new(Beast::Spider, &[]);
    t.key = Some(Button::Space);
    let mut told = 0;
    for _ in 0..90 {
        t.tick();
        told += usize::from(t.told(Refusal::Nowhere(Place::Thread)));
    }
    assert_eq!(told, 1);
}
#[test]
fn teeth_that_close_on_a_short_press_open_again() {
    let mut t = Led::new(Beast::Crocodile, &[]);
    let at = t.me().at + Vec2::X * (t.body().kind.model().tip(Clip::Striking).unwrap() + 0.2);
    t.put(at);
    t.aim = at;
    t.tap(Button::Left);
    assert!(t.until(120, Led::holds), "no hold");
    assert!(t.until(20, |t| !t.holds()), "nobody holds, and still held");
}
#[test]
fn the_roll_after_a_lunge_goes_on_with_its_key() {
    let kind = Beast::Crocodile;
    let mut t = Led::new(kind, &[]);
    let lunge = kind.row().moves.iter().find(|m| m.name == "lunge").unwrap();
    let What::Blow(blow) = lunge.what else {
        panic!("the lunge is a blow");
    };
    let at = t.me().at + mark(kind, lunge.clip, blow);
    t.put(at);
    (t.aim, t.key) = (at, Some(lunge.button));
    let rolls = |t: &Led| t.body().act.is_some_and(|a| a.clip == Clip::Roll);
    assert!(t.until(200, rolls), "no roll");
    let round = (kind.model().length(Clip::Roll) / DT) as usize;
    t.wait(round * 2);
    assert!(rolls(&t) && t.holds(), "one round, and the key is down");
}
/// A wolf next to a person, and it has just got hold of them.
fn grabbed(kit: &[&'static str]) -> Led {
    let mut t = Led::new(Beast::Wolf, kit);
    let grab = (Beast::Wolf.row().moves.iter())
        .find(|m| m.name == "grab")
        .unwrap();
    let What::Blow(blow) = grab.what else {
        panic!("the grab is a blow");
    };
    let at = t.me().at + mark(Beast::Wolf, grab.clip, blow);
    t.put(at);
    (t.aim, t.key) = (at, Some(grab.button));
    assert!(t.until(120, Led::holds), "no hold");
    t
}
#[test]
fn a_wolf_hangs_on_to_a_person_and_tears() {
    let mut t = grabbed(&[]);
    let (at, hp) = (t.other().at, t.other().hp);
    let (mut away, mut hurts) = (0_f32, 0);
    for k in 0..200 {
        t.key = t.key.filter(|_| k < 60);
        t.tick();
        hurts += usize::from(t.play().touches.iter().any(|x| x.id == 1 && x.amount > 0.));
        away = away.max(t.other().at.distance(at));
        assert!(t.play().fighters[1].doll.is_none(), "it throws them over");
    }
    assert!(hurts >= 2 && t.other().hp < hp, "{hurts} rounds");
    assert!(!t.holds(), "it never lets go");
    assert!((0.03..0.8).contains(&away), "jerked {away} m");
}
#[test]
fn whoever_pulls_or_strikes_back_is_out_of_the_teeth() {
    let mut t = grabbed(&[]);
    let mut ticks = 0;
    while t.holds() && ticks < 200 {
        t.them.roll = ticks % 8 < 4;
        t.tick();
        ticks += 1;
    }
    assert!(ticks < 100, "{ticks} ticks of pulling");

    let mut t = grabbed(&[]);
    let (me, (_, play)) = (t.me(), t.s.stage());
    let n = play.balance.clone();
    let most = play.fighters[0].most_health(&n);
    play.fighters[0].jolt(&me, most * 0.1, 10_000, &n);
    t.wait(3);
    assert!(!t.holds(), "a hard hit does not open its teeth");
}
#[test]
fn a_shield_that_strikes_drives_somebody_back() {
    let mut t = Led::new(Beast::Skeleton, &[]);
    arm(&mut t.s, &["A01", "H01"]);
    let at = t.me().at + Vec2::X * 1.1;
    t.put(at);
    t.aim = at;
    let hp = t.other().hp;
    t.tap(Button::Two);
    t.wait(70);
    let far = t.other().at.distance(at);
    assert!(t.other().hp < hp && far > 0.5, "{far} m");
}
/// Each of those that strike with the whole body, and somebody next to what is in the way.
#[test]
fn a_blow_all_round_goes_past_a_tree_and_a_shield() {
    let moves = |k: &'static Beast| k.row().moves.iter().map(move |m| (*k, m));
    let mut names = vec![];
    for (kind, m) in Beast::ALL.iter().flat_map(moves) {
        let What::Blow(blow) = m.what else { continue };
        if !blow.sweep {
            continue;
        }
        let name = format!("{} of a {}", m.name, kind.name());
        for shield in [false, true] {
            let mut t = Led::new(kind, &["A01"]);
            let field = t.me().at;
            t.bring(m.from);
            if m.from == Place::Air {
                t.wait(30);
                t.stand(field);
                t.s.stage().0[0].lift = 6.;
            }
            let (from, back) = (t.me().at, -t.me().dir);
            let mut range = blow.reach;
            if blow.way == Way::Round {
                t.aim = from;
            } else {
                range += kind.model().tip(m.clip).unwrap();
            }
            // What is in the way stands a little nearer, on the other side.
            let at = |side: f32, far: f32| from + Vec2::from_angle(side).rotate(back) * far;
            let near = at(0.6, range - 0.2);
            if shield {
                t.put(near);
                let gear = &mut t.s.stage().1.fighters[1].gear;
                gear.equip(items::index("H01").unwrap());
                t.them = Pad {
                    aim: from,
                    ground: from,
                    action: Some(Action::Block),
                    ..Default::default()
                };
            } else {
                let (i, mut tree) = *t.trees.last().unwrap();
                tree.at = near;
                t.s.stage().0[i] = tree;
            }
            t.seat(2, at(-0.6, range - 0.05), 0.);
            t.wait(20);
            t.tap(m.button);
            let hit = t.until(300, |t| t.s.snapshot().actors[2].hp < 100.);
            let what = if shield { "shield" } else { "tree" };
            assert!(hit, "a {what} stops the {name}");
            assert!(
                !shield || t.other().hp == 100.,
                "no shield helps against the {name}"
            );
        }
        names.push(name);
    }
    assert!(names.contains(&"stomp of a bull".to_string()));
    assert_eq!(names.len(), 8, "{names:?}");
}
#[test]
fn no_breath_begins_behind_a_ward() {
    let mut t = Led::new(Beast::Dragon, &["G04"]);
    let from = t.me().at;
    // The rim of the dome is nearer than the mouth.
    let at = from + Vec2::X * 6.4;
    t.put(at);
    t.aim = at;
    t.them = Pad {
        aim: from,
        ground: from,
        power: 1,
        action: Some(Action::Cast(Spell::Dome)),
        ..Default::default()
    };
    let ward = |t: &Led| {
        let mut all = t.s.snapshot().effects.iter();
        all.any(|e| e.owner == 1 && matches!(e.kind, crate::sim::Kind::Ward(Spell::Dome)))
    };
    assert!(t.until(200, ward), "no dome");
    t.key = Some(Button::Right);
    let burns = |t: &Led| t.body().current().is_some_and(|m| m.name == "breath");
    assert!(t.until(30, burns));
    let begins = Beast::Dragon.model().hold(Clip::Breath).unwrap()[0];
    t.wait((begins / DT) as usize + 2);
    let mut behind = 0;
    while ward(&t) && behind < 200 {
        assert_eq!(
            t.other().hp,
            100.,
            "burned after {behind} ticks in the dome"
        );
        t.tick();
        behind += 1;
    }
    println!("the dome stood for {behind} ticks");
    assert!(behind > 20, "{behind}");
}
#[test]
fn bites_in_a_row_do_not_put_off_the_poison() {
    let mut t = Led::new(Beast::Spider, &[]);
    let bout = Bout::new(360, 0, Action::Natural(Natural::Bite), 2.5);
    for k in 0..240 {
        if k % 20 == 0 {
            t.s.stage().1.fighters[1].ails.give(Ail::Poison, bout);
        }
        t.tick();
    }
    let took = 100. - t.other().hp;
    assert!((took - 10.).abs() < 1.3, "{took} in four seconds");
}
#[test]
fn haste_costs_a_mob_what_it_costs_a_person() {
    for &kind in Beast::ALL {
        let name = kind.name();
        let mut t = Led::new(kind, &[]);
        t.haste = true;
        let stamina = |t: &Led, id: usize| t.play().fighters[id].stamina;
        let round = |t: &mut Led, k: usize| {
            t.go = Vec2::from_angle(k as f32 * 0.03);
            t.them = Pad {
                movement: Vec2::from_angle(k as f32 * 0.05),
                sprint: true,
                ..Default::default()
            };
            t.tick();
        };
        (0..60).for_each(|k| round(&mut t, k));
        let (mine, other) = (stamina(&t, 0), stamina(&t, 1));
        assert!(
            mine < 97. && (mine - other).abs() < 2.,
            "{name}: {mine} and {other}"
        );
        let mut k = 60;
        while t.play().fighters[0].sprinting && k < 6000 {
            round(&mut t, k);
            k += 1;
        }
        println!("a {name} runs for {:.1} s", k as f32 * DT);
        assert!(k < 6000, "a {name} runs for ever");
        // The key that is still down does not wake it again.
        (0..60).for_each(|i| round(&mut t, k + i));
        assert!(!t.play().fighters[0].sprinting, "{name}");
    }
}
#[test]
fn nobody_gets_tired_on_a_thread() {
    let mut t = Led::new(Beast::Spider, &[]);
    t.bring(Place::Thread);
    t.s.stage().1.fighters[0].stamina = 100.;
    (t.haste, t.go) = (true, t.me().dir);
    t.wait(120);
    assert_eq!(t.play().fighters[0].stamina, 100.);
}
/// Before a move goes on for another round, that is paid.
#[test]
fn no_round_of_a_move_is_free() {
    let stamina = |t: &mut Led, much: f32| t.s.stage().1.fighters[0].stamina = much;
    let left = |t: &Led| t.play().fighters[0].stamina;
    for plenty in [false, true] {
        let mut t = Led::new(Beast::Dragon, &[]);
        let breath = t
            .body()
            .kind
            .row()
            .moves
            .iter()
            .position(|m| m.name == "breath");
        let cost = Numbers::default().animal(Beast::Dragon).moves[breath.unwrap()].stamina;
        t.key = Some(Button::Right);
        let (mut rounds, mut paid, mut tired) = (0, vec![], false);
        for _ in 0..1200 {
            let has = match t.body().act {
                _ if plenty => 100.,
                None if rounds == 0 => cost * 1.01,
                _ => 0.,
            };
            stamina(&mut t, has);
            t.tick();
            paid.extend(Some(has - left(&t)).filter(|p| *p > 1.));
            rounds = t.body().act.map_or(rounds, |a| rounds.max(a.rounds + 1));
            tired |= t.told(Refusal::Tired);
        }
        assert_eq!(paid.len(), rounds as usize, "{paid:?}");
        assert!(paid.iter().all(|p| *p == paid[0]), "{paid:?}");
        assert!(
            if plenty { rounds > 3 } else { rounds == 1 },
            "{rounds} rounds"
        );
        assert_ne!(tired, plenty);
    }
    let rolls = |t: &Led| t.body().act.is_some_and(|a| a.clip == Clip::Roll);
    for has in [0., 100.] {
        let mut t = Led::new(Beast::Crocodile, &[]);
        let tip = t.body().kind.model().tip(Clip::Striking).unwrap();
        let at = t.me().at + Vec2::X * (tip + 0.2);
        t.put(at);
        (t.aim, t.key) = (at, Some(Button::Left));
        let (mut held, mut tired) = (0, false);
        for _ in 0..240 {
            stamina(&mut t, has);
            t.tick();
            held += usize::from(t.holds());
            tired |= t.told(Refusal::Tired);
            if rolls(&t) {
                break;
            }
        }
        assert!(held > 0, "no hold");
        assert_eq!(rolls(&t), has > 0.);
        assert_eq!(tired, has == 0.);
        assert!(has == 0. || left(&t) < 95., "the first round is free");
    }
}
/// Space tears at what holds a body. Once it is free, only another press does what Space does else.
#[test]
fn a_press_that_tears_at_a_hold_does_nothing_else() {
    for &kind in Beast::ALL.iter().filter(|k| !k.upright()) {
        let name = kind.name();
        let mut t = Led::new(kind, &[]);
        t.wait(20);
        let bite = Bout::new(50, 1, Action::Natural(Natural::Bite), 0.);
        t.s.stage().1.fighters[0].ails.give(Ail::Hold, bite);
        let caught = |t: &Led| t.play().fighters[0].ails.has(Ail::Hold);
        let moves = |t: &Led| t.body().act.is_some() || t.body().place != Place::Ground;
        let mut pulls = 0;
        while caught(&t) {
            t.key = Some(Button::Space);
            for _ in 0..6 {
                t.tick();
                assert!(!moves(&t), "a {name} does something else too");
            }
            pulls += 1;
            if caught(&t) {
                t.key = None;
                t.wait(3);
            }
        }
        assert!(pulls > 1, "one pull is enough for a {name}");
        for _ in 0..60 {
            t.tick();
            assert!(!moves(&t), "a {name} goes on with the same press");
        }
        t.key = None;
        t.wait(3);
        t.key = Some(Button::Space);
        t.wait(3);
        let nowhere = t.told(Refusal::Nowhere(Place::Thread)) || kind == Beast::Spider;
        let space = kind.row().moves.iter().any(|m| m.button == Button::Space);
        assert_eq!(moves(&t) || nowhere, space, "Space on a {name}");
    }
}
#[test]
fn a_tree_stops_a_web() {
    for tree in [false, true] {
        let mut t = Led::new(Beast::Spider, &[]);
        let from = t.me().at;
        t.put(from + Vec2::X * 5.);
        t.aim = t.other().at;
        if tree {
            let (i, mut tree) = t.trees[0];
            tree.at = from + Vec2::X * 3.;
            t.s.stage().0[i] = tree;
        }
        t.tap(Button::Right);
        assert_eq!(t.until(150, Led::holds), !tree);
    }
}
/// A push or a step back saves nobody from teeth that are about to close.
#[test]
fn a_snap_goes_after_whoever_gives_way() {
    for kind in [Beast::Wolf, Beast::Spider, Beast::Crocodile] {
        let hits = |far: f32| {
            let mut t = Led::new(kind, &[]);
            t.put(t.me().at + Vec2::X * far);
            t.aim = t.other().at;
            t.key = Some(Button::Left);
            t.until(70, |t| t.other().hp < 100.)
        };
        let far = (10..40).map(|k| k as f32 * 0.1).filter(|d| hits(*d)).last();
        let far = far.expect("it never hits");
        let skin = Led::new(kind, &[]).other().radius() * 0.62;
        let still = kind.model().tip(Clip::Striking).unwrap() + 0.35 + skin;
        println!(
            "a {} gets {far:.1} m far, {still:.1} without a step",
            kind.name()
        );
        assert!((0.25..0.9).contains(&(far - still)), "{}", kind.name());
    }
}
#[test]
fn a_hard_hit_breaks_a_wind_up_but_not_that_of_a_bear() {
    for (kind, button) in [
        (Beast::Spider, Button::Left),
        (Beast::Goblin, Button::Left),
        (Beast::Imp, Button::Left),
        (Beast::Crocodile, Button::Two),
        (Beast::Zombie, Button::One),
        (Beast::Bear, Button::One),
    ] {
        let mut t = Led::new(kind, &[]);
        t.tap(button);
        t.wait(8);
        let me = t.me();
        let (_, play) = t.s.stage();
        let n = play.balance.clone();
        assert!(
            play.fighters[0].beast.as_ref().unwrap().act.is_some(),
            "{kind:?}"
        );
        let most = play.fighters[0].most_health(&n);
        play.fighters[0].jolt(&me, most * 0.3, 10_000, &n);
        let breaks = play.fighters[0].stagger > 0;
        assert_eq!(breaks, kind != Beast::Bear, "{kind:?}");
    }
}
