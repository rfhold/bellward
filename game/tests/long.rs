//! Random input for both casters, repeatable by its seed, and what must hold after every tick.
//! The long version, 24 minutes of play:
//! `cargo test --release --test long -- --ignored --nocapture`
mod fixed;
use bellward_effects::{
    Frame,
    sim::{
        Action::Cast,
        Spell::*,
        items::{ITEMS, Page, Pick, Shelf, Slot, Thing, book_limit, element, index},
        rules::Event,
        *,
    },
};
use glam::Vec2;
use std::collections::{BTreeMap, BTreeSet};

const SPELLS: [Spell; 21] = [
    Beam, Orb, Nova, Fire, Spark, Inferno, Chain, Burst, Strike, Shield, Wall, Dome, Link, Mend,
    Revive, Push, Gust, Vortex, Ice, Flash, Lance,
];

struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 >> 11
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    /// True once in `n` times.
    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
    fn way(&mut self) -> Vec2 {
        Vec2::from_angle(self.below(6283) as f32 * 0.001)
    }
}

/// Everything that exists, by catalog index: pieces, or runes. And the uses left on all pages.
#[derive(Clone, Default, Debug, PartialEq)]
struct Stock {
    things: BTreeMap<u16, i64>,
    uses: BTreeMap<u16, i64>,
}
impl Stock {
    fn add(&mut self, t: &Thing) {
        *self.things.entry(t.item).or_default() += i64::from(t.count);
        if t.uses > 0 {
            *self.uses.entry(t.item).or_default() += i64::from(t.uses);
        }
        self.pages(&t.pages);
        for (e, &n) in t.runes.iter().enumerate().filter(|r| *r.1 > 0) {
            let rune = index(items::RUNES[e]).unwrap();
            *self.things.entry(rune).or_default() += i64::from(n);
        }
    }
    fn pages(&mut self, pages: &[Page]) {
        for p in pages {
            *self.things.entry(p.item).or_default() += 1;
            *self.uses.entry(p.item).or_default() += i64::from(p.uses);
        }
    }
    fn of(play: &Play) -> Self {
        let mut all = Self::default();
        for f in &play.fighters {
            let g = &f.gear;
            for (slot, item) in g.worn.iter().enumerate() {
                let Some(item) = item else { continue };
                // One piece in both hands.
                if slot != items::OFF || ITEMS[usize::from(*item)].slot != Slot::Both {
                    *all.things.entry(*item).or_default() += 1;
                }
            }
            for tool in g.belt.iter().flatten() {
                *all.things.entry(*tool).or_default() += 1;
            }
            all.pages(&g.book);
            g.pack.iter().for_each(|t| all.add(t));
        }
        play.items.iter().for_each(|l| all.add(&l.thing));
        all
    }
}

#[derive(Default)]
struct Seen {
    casts: BTreeSet<String>,
    worn: BTreeSet<u16>,
    ticks: u32,
    deaths: u32,
    resets: u32,
    rolls: u32,
    dashes: u32,
    blinks: u32,
    taken: u32,
    dropped: u32,
    moved: u32,
    drunk: u32,
    crumbled: u32,
    broken: u32,
    own: u32,
    felled: u32,
}

/// What one caster keeps doing for a while.
#[derive(Clone, Copy, Default)]
struct Wish {
    left: usize,
    pad: Pad,
    target: usize,
}

struct Game {
    s: Server,
    dice: Dice,
    wishes: [Wish; 2],
    stock: Stock,
    chunks: usize,
    /// The next spell and level, out of 63.
    next: usize,
    dead: [u32; 2],
    seen: Seen,
}
impl Game {
    fn new(seed: u32) -> Self {
        let mut g = Self {
            s: fixed::grounds(seed),
            dice: Dice(u64::from(seed).wrapping_mul(0x9e3779b97f4a7c15) | 1),
            wishes: Default::default(),
            stock: Stock::default(),
            chunks: 0,
            next: 0,
            dead: [0; 2],
            seen: Seen::default(),
        };
        g.start(seed);
        g
    }
    /// The start the R key gives, but the second caster pays as well.
    fn start(&mut self, seed: u32) {
        self.s = fixed::grounds(seed);
        self.s.endless(1, false);
        self.wishes = Default::default();
        let mut bag = Thing::new(index("R08").unwrap());
        bag.runes = [100; 7];
        self.s.stage().1.fighters[1].gear.pack.push(bag);
        self.supply();
    }
    /// More to use up and to wear, laid down or put in the pack from outside.
    fn supply(&mut self) {
        for id in 0..2 {
            let dice = &mut self.dice;
            let play = self.s.stage().1;
            let gear = &mut play.fighters[id].gear;
            // Often to the last place.
            let places = [20, 28][dice.below(2)];
            for _ in 0..28 {
                let mut thing = Thing::new(dice.below(ITEMS.len()) as u16);
                if element(thing.item).is_some() {
                    thing.count = 60;
                }
                if gear.pack.len() < places {
                    let _ = gear.stow(thing);
                }
            }
            if !gear.pack.iter().any(|t| t.item == index("R08").unwrap()) {
                gear.pack.truncate(27);
                let _ = gear.stow(Thing::new(index("R08").unwrap()));
            }
            for e in 0..7 {
                if gear.runes()[e] < 60 {
                    let rune = index(items::RUNES[e]).unwrap();
                    let _ = gear.stow(Thing {
                        count: 60,
                        ..Thing::new(rune)
                    });
                }
            }
            if gear.worn[items::RING].is_none() {
                gear.equip(index("P08").unwrap());
            }
            if gear.held_limit() == 0 || dice.one_in(2) {
                let book = ["G01", "G02", "G03"][dice.below(3)];
                // What it takes the place of is lost here, before the stock is counted.
                gear.equip(index(book).unwrap());
            }
            while gear.book.len() < gear.held_limit() {
                let page = ["X01", "X02", "X03", "X04", "X05", "X06"][dice.below(6)];
                let mut page = Page::new(page);
                page.uses = 1 + dice.below(usize::from(page.uses)) as u8;
                gear.book.push(page);
            }
        }
        self.stock = Stock::of(self.play());
        self.chunks = self.play().chunks().count();
    }
    fn play(&self) -> &Play {
        self.s.snapshot().play.as_ref().unwrap()
    }
    fn wish(&mut self, id: usize) -> Pad {
        let v = self.s.snapshot();
        let play = v.play.as_ref().unwrap();
        let gear = &play.fighters[id].gear;
        let me = v.actors[id].at;
        let dice = &mut self.dice;
        if self.wishes[id].left == 0 {
            // Every spell at every level comes round, in a mixed order.
            let n = self.next % 63;
            let mut power = 1 + dice.below(3) as u8;
            let action = match dice.below(10) {
                0..=6 => {
                    self.next += 26;
                    power = 1 + (n / 21) as u8;
                    Some(Cast(SPELLS[n % 21]))
                }
                7 | 8 => gear.action(dice.below(2)),
                _ => None,
            };
            let mut movement = Vec2::ZERO;
            if !dice.one_in(3) {
                // Never far from the pond, the people and the trees around them.
                let home = (Vec2::new(0., 4.) - me) * 0.08;
                movement = (dice.way() + home).clamp_length_max(1.);
            }
            let most = if dice.one_in(4) { 200 } else { 50 };
            self.wishes[id] = Wish {
                left: 1 + usize::from(action.is_some()) * 20 + dice.below(most),
                pad: Pad {
                    action,
                    power,
                    movement,
                    sprint: dice.one_in(3),
                    off: dice.one_in(2),
                    ..Default::default()
                },
                target: if dice.one_in(3) {
                    dice.below(v.actors.len())
                } else {
                    1 - id
                },
            };
        }
        let w = &mut self.wishes[id];
        w.left -= 1;
        let mut pad = w.pad;
        pad.aim = v.actors[w.target].at + dice.way() * 0.2;
        if w.target == id {
            pad.aim = me + pad.movement * 3. + Vec2::X * 0.01;
        }
        pad.ground = pad.aim;
        pad.roll = dice.one_in(120);
        if dice.one_in(90) {
            // Shift tapped.
            w.pad.sprint = !w.pad.sprint;
        }
        pad.ring = dice.one_in(100).then_some(dice.below(2));
        pad.own = dice.one_in(100).then_some(dice.below(7));
        pad.quaff = dice.one_in(200);
        pad.drop = dice.one_in(400);
        pad.pickup = dice.one_in(20);
        let place = dice.below(gear.pack.len() + 1);
        let shelf = |dice: &mut Dice| {
            let books: Vec<_> = (0..gear.pack.len())
                .filter(|&i| book_limit(gear.pack[i].item) > 0)
                .collect();
            if books.is_empty() || dice.one_in(2) {
                Shelf::Held
            } else {
                Shelf::Packed(books[dice.below(books.len())])
            }
        };
        if dice.one_in(40) {
            pad.pick = Some(match dice.below(12) {
                0 => Pick::DropWorn(dice.below(12)),
                1 => Pick::DropPack(place),
                2 => Pick::DropStack(place),
                3 => Pick::DropRunes(dice.below(7)),
                4 => Pick::DropPage {
                    from: shelf(dice),
                    page: dice.below(8),
                },
                5 => Pick::Drink(index(["T01", "T02"][dice.below(2)]).unwrap()),
                6 => Pick::Stow(dice.below(12)),
                7 | 8 => Pick::Wear(place),
                9 => Pick::Shelve {
                    place,
                    into: shelf(dice),
                },
                10 => Pick::Unshelve {
                    from: shelf(dice),
                    page: dice.below(8),
                },
                _ => Pick::Rebind {
                    from: shelf(dice),
                    page: dice.below(8),
                    into: shelf(dice),
                },
            });
            // Two drinks in one tick would leave only one notice to count by.
            pad.quaff &= !matches!(pad.pick, Some(Pick::Drink(_)));
        }
        pad
    }
    fn tick(&mut self) {
        // Carried to something on the ground from time to time, so that everything gets worn.
        for id in 0..2 {
            if self.dice.one_in(300) && !self.play().items.is_empty() {
                let n = self.dice.below(self.play().items.len());
                let at = self.play().items[n].at;
                self.s.stage().0[id].at = at;
            }
        }
        // Someone who lay dead for three seconds gets up again.
        for id in 0..2 {
            let up = self.s.snapshot().actors[id].hp > 0.;
            self.dead[id] = if up { 0 } else { self.dead[id] + 1 };
            if self.dead[id] > 180 {
                self.s.stage().0[id].hp = 100.;
            }
        }
        // Now and then one holds a shield against the other's beam until it breaks.
        if self.dice.one_in(1500) {
            let id = self.dice.below(2);
            let shield = self.play().fighters[id].gear.action(items::OFF);
            let shield = shield.filter(|a| *a == Action::Block);
            let guard = shield.unwrap_or(Cast(Shield));
            let actors = self.s.stage().0;
            actors[id].at = Vec2::ZERO;
            actors[1 - id].at = Vec2::X * 3.;
            for (who, action, power) in [(id, guard, 1), (1 - id, Cast(Beam), 3)] {
                self.wishes[who] = Wish {
                    left: 300,
                    pad: Pad {
                        action: Some(action),
                        power,
                        ..Default::default()
                    },
                    target: 1 - who,
                };
            }
        }
        let pads = [self.wish(0), self.wish(1)];
        let before: Vec<_> = self.s.snapshot().actors.clone();
        let gear = [0, 1].map(|id| self.play().fighters[id].gear.clone());
        self.s.play_step(pads);
        self.check(&before);
        self.settle(&pads, &gear);
        for (was, now) in before.iter().zip(&self.s.snapshot().actors).take(2) {
            self.seen.deaths += u32::from(was.hp > 0. && now.hp <= 0.);
        }
    }
    /// What must hold whatever was pressed.
    fn check(&self, before: &[Actor]) {
        let v = self.s.snapshot();
        let play = v.play.as_ref().unwrap();
        for (i, a) in v.actors.iter().enumerate() {
            let numbers = [
                a.at.x,
                a.at.y,
                a.dir.x,
                a.dir.y,
                a.velocity.x,
                a.velocity.y,
                a.locomotion.x,
                a.locomotion.y,
                a.hp,
                a.chill,
                a.heat,
                a.charge,
                a.heal,
                a.speed,
            ];
            assert!(numbers.iter().all(|n| n.is_finite()), "{i}: {a:?}");
            assert!((0. ..=100.).contains(&a.hp), "{i}: {}", a.hp);
            assert!(a.chill >= 0. && a.heat >= 0. && a.charge >= 0., "{i}");
            assert!(a.at.abs().max_element() <= 21.5, "{i}: {}", a.at);
        }
        assert_eq!(before.len(), v.actors.len());
        for e in &v.effects {
            let numbers = [e.a.x, e.a.y, e.b.x, e.b.y, e.age, e.life, e.height];
            assert!(numbers.iter().all(|n| n.is_finite()), "{e:?}");
        }
        for (i, f) in play.fighters.iter().enumerate() {
            assert!((0. ..=100.).contains(&f.stamina), "{i}: {}", f.stamina);
            assert!(f.wet.is_finite() && f.wet >= 0. && f.frozen >= 0. && f.winded >= 0.);
            assert!(f.gear.rests.iter().all(|&r| r <= 300));
            for q in f.joints(&v.actors[i], v.tick) {
                assert!(q.is_finite(), "{i}: joints");
            }
            let g = &f.gear;
            assert!(g.pack.len() <= 28, "{i}: {} places", g.pack.len());
            assert!(g.book.len() <= g.held_limit(), "{i}: held book");
            assert!(!g.two_handed() || g.worn[items::MAIN] == g.worn[items::OFF]);
            let shelves = g.pack.iter().map(|t| &t.pages).chain([&g.book]);
            for p in shelves.flatten() {
                let fresh = Page::new(ITEMS[usize::from(p.item)].id).uses;
                assert!((1..=fresh).contains(&p.uses), "{i}: {p:?}");
            }
        }
        let packed = play.fighters.iter().flat_map(|f| &f.gear.pack);
        for t in packed.chain(play.items.iter().map(|l| &l.thing)) {
            assert!(t.count > 0, "{t:?}");
            assert!(t.pages.len() <= book_limit(t.item), "{t:?}");
            assert!(t.uses <= Thing::new(t.item).uses, "{t:?}");
        }
        for l in &play.items {
            // Someone at the edge of the grounds can still take it.
            let reach =
                l.at.distance(l.at.clamp(Vec2::splat(-21.), Vec2::splat(21.)));
            assert!(reach <= items::PICKUP_REACH, "{} at {}", l.item, l.at);
        }
    }
    /// What there was before, less what the rules used up, is what there is now.
    fn settle(&mut self, pads: &[Pad; 2], old: &[items::Gear; 2]) {
        let v = self.s.snapshot();
        let play = v.play.as_ref().unwrap();
        let mut now = Stock::of(play);
        let chunks = play.chunks().count();
        let seen = &mut self.seen;
        seen.ticks += 1;
        // Logs and stones count wherever they are. Only a fallen tree or a worn rock makes more.
        let [log, stone] = ["U05", "U06"].map(|id| index(id).unwrap());
        let pieces = |s: &Stock| [log, stone].map(|i| s.things.get(&i).copied().unwrap_or(0));
        let count = |s: &Stock, n: usize| pieces(s).iter().sum::<i64>() + n as i64;
        let (had, has) = (count(&self.stock, self.chunks), count(&now, chunks));
        assert!(
            (had..=had + 16).contains(&has),
            "logs and stones: {had} to {has}"
        );
        seen.felled += (has - had) as u32;
        let mut due = self.stock.clone();
        for id in 0..2 {
            let f = &play.fighters[id];
            for (slot, item) in f.gear.worn.iter().enumerate() {
                if let Some(item) = item {
                    seen.worn.insert(*item);
                    seen.taken += u32::from(old[id].worn[slot] != Some(*item));
                }
            }
            for e in &f.events {
                match *e {
                    Event::Crumbled(page) => {
                        seen.crumbled += 1;
                        *due.things.get_mut(&page).unwrap() -= 1;
                    }
                    Event::GuardBroke => seen.broken += 1,
                    // Ore out of a boulder. Logs and stones are counted above.
                    Event::Found {
                        item: Some(item),
                        count,
                        ..
                    } => *due.things.entry(item).or_default() += i64::from(count),
                    _ => {}
                }
            }
            if let Some(n) = f.notice.filter(|n| n.age == 0) {
                match n.deed {
                    play::Deed::Drank | play::Deed::Ate => {
                        seen.drunk += u32::from(n.deed == play::Deed::Drank);
                        *due.things.get_mut(&n.item).unwrap() -= 1;
                    }
                    play::Deed::Dropped => seen.dropped += 1,
                    play::Deed::Took => {}
                }
            }
            seen.rolls += u32::from(f.roll == 1);
            seen.dashes += u32::from(f.dash == 1);
            seen.blinks += u32::from(f.blink_cd == 300);
            seen.moved += u32::from(pads[id].pick.is_some() && f.gear != old[id]);
            seen.own += u32::from(pads[id].own.is_some() && f.gear.runes() != old[id].runes());
            if let Some(Cast(spell)) = f.gesture.action {
                seen.casts.insert(format!("{spell:?} {}", f.gesture.power));
            }
        }
        // Runes only go down, by 1, 3 or 7 for a cast or its upkeep and 1 for a hit, each caster.
        for id in items::RUNES.map(|id| index(id).unwrap()) {
            let (a, b) = (due.things.remove(&id), now.things.remove(&id));
            let used = a.unwrap_or(0) - b.unwrap_or(0);
            assert!((0..=22).contains(&used), "{used} runes at once");
        }
        // A page that was cast loses one use.
        for (page, uses) in &due.uses {
            let used = uses - now.uses.get(page).unwrap_or(&0);
            assert!((0..=2).contains(&used), "{used} uses of {page}");
        }
        for s in [&mut due, &mut now] {
            s.uses.clear();
            s.things
                .retain(|item, n| *n != 0 && ![log, stone].contains(item));
        }
        assert_eq!(due.things, now.things, "tick {}", v.tick);
        self.stock = Stock::of(play);
        self.chunks = chunks;
    }
    fn run(&mut self, seed: u32, seconds: u32) -> String {
        let mut frame = Frame::default();
        for t in 0..seconds * 60 {
            self.tick();
            if t % 1200 == 1199 {
                self.supply();
            }
            if t % 5400 == 5399 {
                self.seen.resets += 1;
                self.start(seed + t);
            }
            if t % 97 == 0 {
                let v = self.s.snapshot();
                frame.cam.update(LIVE, v);
                frame.paint(v);
                for vertex in &frame.fx {
                    assert!(vertex.position.iter().all(|n| n.is_finite()), "drawing");
                }
            }
        }
        format!("{:?}", self.s.snapshot())
    }
}

fn play(seeds: std::ops::Range<u32>, seconds: u32) -> Seen {
    let mut all = Seen::default();
    for seed in seeds {
        let begun = std::time::Instant::now();
        let mut g = Game::new(seed);
        g.run(seed, seconds);
        let s = &g.seen;
        println!(
            "seed {seed}: {} s of play in {:.1} s, {} spells by level, {} kinds worn, {} resets, \
             {} deaths, {} rolls, {} dashes, {} blinks, {} put on, {} dropped, {} moves in the pack, \
             {} drunk, {} pages used up, {} guards broken, {} on oneself, {} logs and stones",
            s.ticks / 60,
            begun.elapsed().as_secs_f32(),
            s.casts.len(),
            s.worn.len(),
            s.resets,
            s.deaths,
            s.rolls,
            s.dashes,
            s.blinks,
            s.taken,
            s.dropped,
            s.moved,
            s.drunk,
            s.crumbled,
            s.broken,
            s.own,
            s.felled
        );
        all.ticks += s.ticks;
        all.deaths += s.deaths;
        all.resets += s.resets;
        all.casts.extend(g.seen.casts);
        all.worn.extend(g.seen.worn);
    }
    println!(
        "{} s of play, {} of 63 spells by level, {} kinds worn",
        all.ticks / 60,
        all.casts.len(),
        all.worn.len()
    );
    all
}

#[test]
fn random_play_keeps_every_rule() {
    let all = play(1..4, 60);
    assert!(all.casts.len() > 50 && all.worn.len() > 40);
}
#[test]
fn the_same_seed_ends_the_same() {
    let end = || Game::new(9).run(9, 25);
    assert_eq!(end(), end());
}
#[test]
#[ignore = "24 minutes of play"]
fn long_random_play_keeps_every_rule() {
    let all = play(100..108, 180);
    assert_eq!(all.casts.len(), 63);
    let wearable = ITEMS.iter().filter(|i| i.slot != Slot::Pack).count();
    assert_eq!(all.worn.len(), wearable);
    assert!(all.deaths > 0 && all.resets > 0);
    assert_eq!(Game::new(100).run(100, 180), Game::new(100).run(100, 180));
}
