//! Making things at a station: piece by piece, for as long as the material lasts and nobody
//! disturbs it. What it takes, how long and what can go wrong is in `assets/balance.txt`.
use super::{
    balance::{Mishap, Recipe},
    items::{self, BELT, ITEMS, Thing},
    play::Pad,
    solid,
    stations::{BENCHES, Bench, REACH, Station},
    *,
};
use crate::sim::items::ItemIndex;
use glam::{Vec2, Vec3Swizzles};

/// What a pad wants of a station.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Make {
    /// So many pieces of a thing, at the station whose grid point is nearest to `at`.
    Begin {
        item: ItemIndex,
        count: u16,
        at: Vec2,
    },
    Stop,
}
/// More than this nobody makes in one go.
pub const MOST: u16 = 99;

/// Why somebody cannot make a thing, or cannot go on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Lack {
    /// The skill is too low for this item.
    Level(ItemIndex),
    /// Neither hand nor belt has the tool of this place of the belt.
    Tool(usize),
    /// A piece needs so many of this item.
    Item(ItemIndex, u16),
    /// The furnace is cold and the pack has no log.
    Fuel,
    /// No such station in reach.
    Away(Station),
    /// Nobody knows how to make this item.
    Unknown(ItemIndex),
}

fn name(item: ItemIndex) -> &'static str {
    ITEMS[usize::from(item)].name
}
/// A tool of the belt in a sentence.
pub fn a_tool(place: usize) -> String {
    let name = BELT[place].0;
    let article = if name.starts_with('a') { "an" } else { "a" };
    format!("{article} {name}")
}
impl Lack {
    /// What is missing, in plain words.
    pub fn words(self, n: &Balance) -> String {
        match self {
            Lack::Level(item) => match n.recipe(item) {
                Some(r) => format!("needs {} {}", r.skill.name(), r.level),
                None => Lack::Unknown(item).words(n),
            },
            Lack::Tool(place) => format!("needs {}", a_tool(place)),
            Lack::Item(item, count) => format!("needs {count} {}", name(item)),
            Lack::Fuel => "the furnace is cold and there is no Log to heat it".into(),
            Lack::Away(station) => {
                format!("no {} is in reach", station.name().to_lowercase())
            }
            Lack::Unknown(item) => format!("nobody knows how to make {}", name(item)),
        }
    }
}
impl Mishap {
    /// What happened to the thing in work, and what is gone.
    pub fn words(self, item: ItemIndex, lost: ItemIndex) -> String {
        let what = match self {
            Mishap::Burns => format!("{} became a Burnt meal", name(item)),
            Mishap::Spills => {
                let metal = name(item).strip_suffix(" bar");
                let metal = metal.or_else(|| name(lost).split(' ').next());
                format!("The {} spilled", metal.unwrap_or("metal").to_lowercase())
            }
            Mishap::BoilsOver => "The brew boiled over".into(),
            Mishap::Shatters => "The stone shattered".into(),
            Mishap::Snaps => {
                let last = name(item).split(' ').next_back();
                format!("The {} snapped", last.unwrap_or("wood"))
            }
        };
        format!("{what}, 1 {} lost", name(lost))
    }
}

/// Work that goes on at a station.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Making {
    /// Place in `BENCHES`.
    pub bench: usize,
    pub item: ItemIndex,
    /// Pieces asked for.
    pub count: u16,
    /// The pieces so far: made or lost.
    pub past: Vec<bool>,
    /// Ticks into the piece in work and how many it takes. 0 while they walk up to it.
    pub age: u32,
    pub span: u32,
    /// Where the feet go.
    pub stand: Vec2,
    /// The tool it takes, as a place of the belt. The hands are empty without one.
    pub tool: Option<usize>,
    /// The tool is in the left hand.
    pub left: bool,
    /// Ticks since the work began, with the way to it.
    pub since: u32,
    /// Health in the last tick. A blow stops the work.
    health: f32,
    /// A new balance counts from the next piece on.
    #[serde(skip)]
    numbers: Numbers,
    /// The heat for this piece was taken from the furnace.
    hot: bool,
}
impl Making {
    pub fn station(&self) -> Station {
        BENCHES[self.bench].station
    }
    /// How far the piece in work is, from 0 to 1.
    pub fn done(&self) -> f32 {
        (self.age as f32 / self.span.max(1) as f32).min(1.)
    }
    /// The feet have come to their place.
    pub fn works(&self) -> bool {
        self.age > 0 || !self.past.is_empty()
    }
    pub fn made(&self) -> usize {
        self.past.iter().filter(|m| **m).count()
    }
}

/// What went wrong lies about at the station for a while.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mess {
    pub kind: Mishap,
    pub bench: usize,
    /// What was to be made, and what was lost.
    pub item: ItemIndex,
    pub lost: ItemIndex,
    pub age: u32,
}
/// Ticks until a mess is gone.
pub const MESS: u32 = 300;

/// Near enough to the place for the feet.
const THERE: f32 = 0.07;
/// Who has not come to it after so many ticks works from where they are.
const PATIENCE: u32 = 80;
/// Fire this near to the wall of a furnace gets in.
const LICKS: f32 = 0.5;
/// Half the width and the depth of a furnace.
const FURNACE: Vec2 = Vec2::new(1.3, 1.8);

fn log() -> ItemIndex {
    items::named("Log").expect("no item is called Log")
}

impl Fighter {
    /// What of a recipe is missing in the pack.
    pub fn missing(&self, r: &Recipe) -> Option<(ItemIndex, u16)> {
        r.needs.iter().copied().find(|(item, n)| {
            // Lent for another lesson, it is no material.
            let making = [super::bell::Step::Cook, super::bell::Step::Craft];
            let lent = self.pupil.map_or(0, |p| p.lent(*item, &making));
            self.gear.count(*item).saturating_sub(lent) < *n
        })
    }
    /// Whether their work at a station needs empty hands.
    pub(super) fn bare(&self) -> bool {
        self.making
            .as_ref()
            .is_some_and(|m| m.tool.is_none() && m.works())
    }
    /// The tool of a place of the belt, in the hand or on the belt, and whether it hangs there.
    pub fn at_hand(&self, place: usize) -> Option<(&'static items::Item, bool)> {
        let held = self.gear.wields(place).map(|item| (item, false));
        held.or_else(|| Some((self.gear.tool(place)?, true)))
    }
}

impl Play {
    /// The nearest station that somebody can work at from where they stand.
    pub fn bench(&self, p: &Actor) -> Option<usize> {
        self.land.solid?;
        let near = BENCHES.iter().enumerate().filter_map(|(i, b)| {
            let (_, far) = b.nearest(p.at)?;
            if far < REACH
                && !self
                    .balance
                    .recipes
                    .iter()
                    .any(|r| r.station == b.station.recipes())
            {
                return None;
            }
            // Only what is near is worth a look through the walls.
            (far < REACH && b.within_reach(p.at, p.lift)).then(|| {
                let way = (b.work.xz() - p.at).normalize_or(p.dir);
                (i, far + 0.5 * (1. - way.dot(p.dir)))
            })
        });
        near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
    }
    /// How many pieces a furnace is still hot for, with the ones in work.
    pub fn heat(&self, bench: usize) -> u16 {
        let working = |f: &&Fighter| {
            let hot = f.making.as_ref().filter(|m| m.hot);
            hot.is_some_and(|m| m.bench == bench)
        };
        let working = self.fighters.iter().filter(working).count() as u16;
        self.heat.get(bench).copied().unwrap_or(0) + working
    }
    pub fn warm(&mut self, bench: usize, pieces: u16) {
        if self.heat.len() <= bench {
            self.heat.resize(BENCHES.len(), 0);
        }
        self.heat[bench] = pieces;
    }
    fn left(&self, bench: usize) -> u16 {
        self.heat.get(bench).copied().unwrap_or(0)
    }
    /// Whether somebody could begin a piece there now.
    pub fn can_make(&self, f: &Fighter, item: ItemIndex, bench: usize) -> Result<(), Lack> {
        let at = BENCHES[bench].station;
        self.requirements(f, item, Some(at))?;
        if at == Station::LogFire && f.gear.count(log()) == 0 {
            return Err(Lack::Item(log(), 1));
        }
        if at == Station::Furnace && self.left(bench) == 0 && f.gear.count(log()) == 0 {
            return Err(Lack::Fuel);
        }
        Ok(())
    }
    pub(crate) fn requirements(
        &self,
        f: &Fighter,
        item: ItemIndex,
        at: Option<Station>,
    ) -> Result<(), Lack> {
        let n = &self.balance;
        let r = n.recipe(item).ok_or(Lack::Unknown(item))?;
        let trade = n.trade(r.station, r.skill).ok_or(Lack::Unknown(item))?;
        if at.is_some_and(|station| station.recipes() != r.station) {
            return Err(Lack::Away(r.station));
        }
        if f.level(r.skill, n) < r.level {
            return Err(Lack::Level(item));
        }
        if let Some(place) = trade.tool.filter(|p| f.at_hand(*p).is_none()) {
            return Err(Lack::Tool(place));
        }
        if let Some((item, count)) = f.missing(r) {
            return Err(Lack::Item(item, count));
        }
        Ok(())
    }
    /// The place for the feet that nobody else has.
    fn stand(&self, id: usize, bench: usize, actors: &[Actor]) -> Vec2 {
        let at = actors[id].at;
        let taken = |s: &Vec2| {
            let others = self.fighters.iter().enumerate().filter(|(i, _)| *i != id);
            others.into_iter().any(|(i, f)| {
                let theirs = f.making.as_ref().is_some_and(|m| m.stand == *s);
                theirs || actors[i].hp > 0. && actors[i].at.distance(*s) < 0.45
            })
        };
        let all = &BENCHES[bench].stands;
        let fussy = BENCHES[bench].station.fussy();
        let free = all.iter().enumerate().filter(|(_, s)| !taken(s));
        let way = |(i, s): &(usize, &Vec2)| s.distance(at) + fussy * *i as f32;
        free.min_by(|a, b| way(a).total_cmp(&way(b)))
            .map_or(at, |(_, s)| *s)
    }
    /// Ends the work of somebody. Nothing is lost: the heat stays in the furnace.
    pub(super) fn rest(&mut self, id: usize, why: Option<Lack>) {
        let f = &mut self.fighters[id];
        let Some(m) = f.making.take() else { return };
        f.tool = None;
        if let Some(why) = why {
            f.events.push(Event::Refused(Refusal::Lacks(why)));
        }
        if m.hot {
            self.warm(m.bench, self.left(m.bench) + 1);
        }
    }
    /// Begin, go on with or stop the work of somebody at a station. It takes over the pad while it
    /// lasts and then says true. `able`: they can use their hands.
    pub(super) fn craft(
        &mut self,
        id: usize,
        pad: &mut Pad,
        actors: &mut [Actor],
        able: bool,
    ) -> bool {
        if pad.make.is_none() && self.fighters[id].making.is_none() {
            return false;
        }
        let p = actors[id];
        let free = able
            && self.fighters[id].depth < 0.1
            && pad.action.is_none()
            && pad.own.is_none()
            && pad.work.is_none()
            && pad.movement == Vec2::ZERO;
        match pad.make {
            Some(Make::Begin { item, count, at }) if free => {
                self.rest(id, None);
                self.begin(id, item, count, at, actors);
            }
            Some(Make::Stop) => self.rest(id, None),
            _ => {}
        }
        let Some(m) = &self.fighters[id].making else {
            return false;
        };
        let bench = &BENCHES[m.bench];
        let far = p.at.distance(m.stand);
        let there = far < REACH + 0.4 && (p.lift - bench.at.y).abs() < 1.;
        if !free
            || !there
            || p.hp < m.health.min(self.fighters[id].most_health(&self.balance)) - 0.001
        {
            self.rest(id, None);
            return false;
        }
        let f = &mut self.fighters[id];
        (f.toil, f.eager, f.wish) = (None, false, None);
        let m = f.making.as_mut().unwrap();
        m.since += 1;
        m.health = p.hp;
        pad.aim = bench.work.xz();
        pad.ground = pad.aim;
        (pad.sprint, pad.off) = (false, false);
        if !m.works() && far > THERE && m.since < PATIENCE {
            pad.movement = ((m.stand - p.at) * 2.4).clamp_length_max(1.);
            return true;
        }
        if !m.works() && p.velocity.length() > 0.2 {
            return true;
        }
        if m.age == 0
            && let Err(why) = self.start_piece(id)
        {
            self.rest(id, Some(why));
            return false;
        }
        let m = self.fighters[id].making.as_mut().unwrap();
        m.age += 1;
        if m.age >= m.span
            && let Err(why) = self.end_piece(id, actors)
        {
            self.rest(id, Some(why));
        }
        true
    }
    fn begin(&mut self, id: usize, item: ItemIndex, count: u16, at: Vec2, actors: &[Actor]) {
        let p = &actors[id];
        let f = &mut self.fighters[id];
        let Some(station) = self.balance.recipe(item).map(|r| r.station) else {
            let why = Refusal::Lacks(Lack::Unknown(item));
            return f.events.push(Event::Refused(why));
        };
        // The recipe may ask for another station than the one that stands there.
        let near =
            |b: &&(usize, &Bench)| b.1.at.xz().distance(at) < 0.5 && b.1.within_reach(p.at, p.lift);
        let named = BENCHES.iter().enumerate().collect::<Vec<_>>();
        let named = named.iter().find(near);
        let solid = self.land.solid.is_some();
        let Some((bench, _)) = named.filter(|(_, b)| solid && b.within_reach(p.at, p.lift)) else {
            let why = Refusal::Lacks(Lack::Away(station));
            return f.events.push(Event::Refused(why));
        };
        if let Err(why) = self.can_make(&self.fighters[id], item, *bench) {
            let f = &mut self.fighters[id];
            return f.events.push(Event::Refused(Refusal::Lacks(why)));
        }
        let stand = self.stand(id, *bench, actors);
        self.fighters[id].making = Some(Making {
            bench: *bench,
            item,
            count: count.clamp(1, MOST),
            past: vec![],
            age: 0,
            span: 0,
            stand,
            tool: None,
            left: false,
            since: 0,
            health: p.hp,
            numbers: self.balance.clone(),
            hot: false,
        });
    }
    /// Take the tool and see to the fire. The material stays in the pack until the piece is done.
    fn start_piece(&mut self, id: usize) -> Result<(), Lack> {
        let n = self.balance.clone();
        let m = self.fighters[id].making.as_ref().unwrap();
        let (item, bench) = (m.item, m.bench);
        self.can_make(&self.fighters[id], item, bench)?;
        let r = n.recipe(item).ok_or(Lack::Unknown(item))?;
        let place = n.trade(r.station, r.skill).and_then(|t| t.tool);
        let hot = r.station == Station::Furnace;
        if hot {
            if self.left(bench) == 0 {
                self.fighters[id].gear.spend(log());
                self.warm(bench, n.fuel);
            }
            self.warm(bench, self.left(bench) - 1);
        }
        let f = &mut self.fighters[id];
        let tool = place.and_then(|place| f.at_hand(place));
        f.tool = tool
            .filter(|t| t.1)
            .and(place.and_then(|place| f.gear.belt[place]));
        let speed = tool.map_or(1., |(tool, _)| n.speed(tool.tier));
        let right = f.gear.item(items::MAIN).map(|i| i.kind);
        let left = f.tool.is_none() && place.is_some_and(|p| right != Some(BELT[p].1));
        let m = f.making.as_mut().unwrap();
        m.span = ((n.seconds(r) / speed / DT).round() as u32).max(2);
        m.tool = place;
        m.left = left;
        m.hot = hot;
        m.numbers = n;
        Ok(())
    }
    /// The piece is made or spoiled, and only now is the material gone.
    fn end_piece(&mut self, id: usize, actors: &[Actor]) -> Result<(), Lack> {
        let m = self.fighters[id].making.as_ref().unwrap();
        let (n, item, bench) = (m.numbers.clone(), m.item, m.bench);
        let r = n.recipe(item).ok_or(Lack::Unknown(item))?;
        if let Some((item, count)) = self.fighters[id].missing(r) {
            return Err(Lack::Item(item, count));
        }
        let station = m.station();
        if station == Station::LogFire && !self.fighters[id].gear.spend(log()) {
            return Err(Lack::Item(log(), 1));
        }
        let risk = n.risk(r, self.fighters[id].level(r.skill, &n));
        let risk = if station == Station::LogFire {
            risk * 2.
        } else {
            risk
        };
        let spoiled = risk > 0. && self.roll() < risk;
        let f = &mut self.fighters[id];
        // The heat went into the metal either way.
        let m = f.making.as_mut().unwrap();
        (m.age, m.hot) = (0, false);
        m.past.push(!spoiled);
        let over = m.past.len() >= usize::from(m.count);
        if spoiled && let Some((kind, all)) = &r.risk {
            let one = if all.len() > 1 {
                (self.roll() * all.len() as f32) as usize
            } else {
                0
            };
            let lost = all[one.min(all.len() - 1)];
            let f = &mut self.fighters[id];
            f.gear.spend(lost);
            f.events.push(Event::Lost {
                item,
                lost,
                how: *kind,
            });
            if *kind == Mishap::Burns {
                let burnt = Thing::new(items::index("T46").unwrap());
                if let Err(thing) = f.gear.stow(burnt) {
                    self.lay(thing, actors[id].at, actors[id].lift, actors);
                }
            } else {
                self.messes.push(Mess {
                    kind: *kind,
                    bench,
                    item,
                    lost,
                    age: 0,
                });
            }
        } else {
            for (item, count) in &r.needs {
                match items::element(*item) {
                    Some(e) => {
                        f.gear.spend_runes(e, *count);
                    }
                    None => (0..*count).for_each(|_| {
                        f.gear.spend(*item);
                    }),
                }
            }
            let stacks = ITEMS[usize::from(item)].kind.counted();
            let (things, each) = if stacks { (1, r.count) } else { (r.count, 1) };
            let mut lies = vec![];
            for _ in 0..things {
                let thing = Thing {
                    count: each,
                    ..Thing::new(item)
                };
                lies.extend(f.gear.stow(thing).err());
            }
            let gain = n.gain(r);
            f.events.push(Event::Made {
                item,
                count: r.count,
                skill: r.skill,
                gain: gain.round() as u16,
                lies: !lies.is_empty(),
            });
            f.skills.learn(r.skill, gain, &n, &mut f.events);
            let p = &actors[id];
            for thing in lies {
                self.lay(thing, p.at, p.lift, actors);
            }
        }
        if over {
            self.rest(id, None);
        }
        Ok(())
    }
    /// A Fire spell on a furnace heats it like a log. Messes grow old.
    pub(super) fn stations(&mut self, effects: &[Effect], flames: &[flame::Parcel], tick: u32) {
        self.messes.retain_mut(|m| {
            m.age += 1;
            m.age < MESS
        });
        if self.land.solid.is_none() {
            return;
        }
        // A stream ends at the wall without a hit of its own.
        let ended = |f: &&flame::Parcel| !f.quenched && f.stopped.is_some_and(|t| tick - t < 2);
        let streams = flames.iter().filter(ended).map(|f| (f.ray, LICKS));
        let bursts = effects.iter().filter_map(|fx| match fx.kind {
            Kind::Hit(Spark | Inferno) if fx.age == 0. => Some((*fx, fx.size().max(LICKS))),
            _ => None,
        });
        for (fx, wide) in streams.chain(bursts) {
            let at = if matches!(fx.kind, Kind::Ray(Fire | Breath)) {
                fx.b
            } else {
                fx.a
            };
            for (i, b) in BENCHES.iter().enumerate() {
                if b.station != Station::Furnace
                    || self.left(i) >= self.balance.fuel
                    || b.at.xz().distance(at) > 4.
                    || !solid::level(b.at.y, fx.lift)
                {
                    continue;
                }
                let own = Vec2::from_angle(b.turn).rotate(at - b.at.xz());
                let wall = own.clamp(vec2(-FURNACE.x, 0.), FURNACE);
                if own.distance(wall) < wide {
                    self.warm(i, self.balance.fuel);
                }
            }
        }
    }
}
impl Gear {
    /// What a hand holds for this place of the belt.
    fn wields(&self, place: usize) -> Option<&'static items::Item> {
        let hands = [items::MAIN, items::OFF];
        let mut held = hands.into_iter().filter_map(|slot| self.item(slot));
        held.find(|item| item.kind == BELT[place].1)
    }
}
