//! Work with the key held down: at trees and rocks with the strokes of axe and pickaxe, at plants
//! with a sickle or bare hands. What comes of it, and what it teaches.
use super::{
    items::{BELT, ITEMS, Item, Kind, Thing},
    land,
    play::{CHEST, CHOP_CONTACT, Pad},
    solid::reaches,
    *,
};
use crate::{
    sim::{bell::PLUCKS, items::ItemIndex},
    terrain::TERRAIN,
};
use glam::Vec2;

/// Work that goes on at a spot.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Toil {
    pub spot: Spot,
    pub sort: Sort,
    /// Ticks since it began.
    pub age: u32,
    /// Health of the worker in the last tick. A blow stops the work.
    health: f32,
    /// The key is up, but the stroke still lands.
    ending: bool,
    /// Bare hands do it.
    pub bare: bool,
    /// Ticks for each cut or pull at a plant, so that the last one ends the work.
    pub beat: f32,
    /// Metres to the middle of the spot.
    pub far: f32,
}
/// Ticks for a cut or a pull, more or less.
const BEAT: f32 = 54.;
/// How far a plant can be from who picks it.
const PLANT_REACH: f32 = 1.3;
/// Turning toward a spot counts as this many metres.
const TURNING: f32 = 0.8;
/// Half the width of a plant.
const PLANT: f32 = 0.4;

fn stroke_of(kind: Kind) -> Option<Action> {
    match kind {
        Kind::Axe => Some(Action::Axe),
        Kind::Pick => Some(Action::Pick),
        _ => None,
    }
}
fn stroke_at(sort: Sort) -> Option<Action> {
    match sort {
        _ if sort.tree() => Some(Action::Axe),
        _ if sort.rock() => Some(Action::Pick),
        _ => None,
    }
}

impl Fighter {
    /// What a hand holds now, with a tool of the belt in place of the weapon.
    pub fn held(&self, slot: usize) -> Option<&'static Item> {
        match self.tool {
            Some(tool) => (slot == items::MAIN).then(|| &ITEMS[usize::from(tool)]),
            None if self.slung() => None,
            None => self.gear.item(slot),
        }
    }
    /// The work at a plant, which the body does without a stroke of its own.
    pub fn picks(&self) -> Option<&Toil> {
        self.toil.as_ref().filter(|t| t.sort.plant())
    }
    /// Whether what the hands usually hold is on the back for work.
    pub fn slung(&self) -> bool {
        self.gathering.is_some_and(|g| g.target.cow.is_some())
            || self.tool.is_some()
            || self.picks().is_some_and(|t| t.bare)
            || self.bare()
    }
    /// The hand that performs an action, preferring the requested one.
    pub(crate) fn hand_for(&self, action: Action, off: bool) -> Option<usize> {
        let tool = self.tool.map(|t| ITEMS[usize::from(t)].kind);
        if tool.and_then(stroke_of) == Some(action) {
            return Some(items::MAIN);
        }
        self.gear.hand_for(action, off)
    }
    /// The held item that is a tool of this place of the belt.
    fn wields(&self, place: usize) -> Option<&'static Item> {
        [items::MAIN, items::OFF]
            .into_iter()
            .filter_map(|slot| self.held(slot))
            .find(|item| item.kind == BELT[place].1)
    }
    /// Which tool of the belt somebody takes to work there. None: what is in the hands will do.
    pub fn means(&self, sort: Sort, n: &Balance) -> Result<Option<ItemIndex>, Refusal> {
        let work = n.work(sort);
        if self.level(work.skill, n) < work.level {
            return Err(Refusal::Level(sort));
        }
        match work.tool {
            Some(place) if self.wields(place).is_none() => {
                self.gear.belt[place].map(Some).ok_or(Refusal::Tool(sort))
            }
            _ => Ok(None),
        }
    }
    /// Which tool somebody would use there, in the hand or on the belt.
    pub fn tool_for(&self, sort: Sort, n: &Balance) -> Option<&'static Item> {
        let place = n.work(sort).tool?;
        self.wields(place).or_else(|| self.gear.tool(place))
    }
}

impl Play {
    /// The nearest ripe spot within reach of somebody. The one they turn to counts as nearer.
    pub fn spot(&self, id: usize, actors: &[Actor]) -> Option<Spot> {
        let (p, f) = (actors.get(id)?, self.fighters.get(id)?);
        if f.depth > CHEST {
            return None;
        }
        let aim = f.aim.normalize_or(p.dir);
        let near = land::around(Some(&self.land), actors.len(), p.at, p.at, 2.6).into_iter();
        let rooted = near.map(Spot::Rooted);
        let plants = (0..self.plants.len()).map(Spot::Plant);
        rooted
            .chain(plants)
            .filter_map(|spot| {
                let gap = self.gap(spot, p, actors)?;
                let (_, at) = self.spot_at(spot, actors)?;
                let way = (at - p.at).normalize_or(aim);
                Some((spot, gap + TURNING * (1. - way.dot(aim))))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(spot, _)| spot)
    }
    /// The ripe spot at a place, if somebody reaches it.
    fn named(&self, at: Vec2, p: &Actor, actors: &[Actor]) -> Option<Spot> {
        let near = land::around(Some(&self.land), actors.len(), at, at, 1.).into_iter();
        let plants = (0..self.plants.len()).map(Spot::Plant);
        (near.map(Spot::Rooted).chain(plants)).find(|spot| {
            let there = self.spot_at(*spot, actors);
            there.is_some_and(|(_, q)| q.distance(at) < 0.3) && self.gap(*spot, p, actors).is_some()
        })
    }
    /// Metres to the skin of a ripe spot, if a hand or a tool gets there.
    fn gap(&self, spot: Spot, p: &Actor, actors: &[Actor]) -> Option<f32> {
        match spot {
            Spot::Rooted(id) => {
                let a = &actors[id];
                let far = a.at.distance(p.at);
                (a.kind.rooted()
                    && a.hp > 0.
                    && far <= Action::Axe.reach() + a.radius() * 0.62
                    && reaches(self.land.solid, p.at, p.lift, a.at, a.lift))
                .then_some(far - a.radius())
            }
            Spot::Plant(i) => {
                let plant = &self.plants[i];
                let far = plant.at.distance(p.at);
                (plant.gone.is_none()
                    && far <= PLANT_REACH
                    && reaches(self.land.solid, p.at, p.lift, plant.at, plant.lift))
                .then_some(far - PLANT)
            }
        }
    }
    /// Begin, go on with or stop the work of somebody. It takes over the pad while it lasts.
    /// `able`: they can use their hands. `here`: something lies there to be picked up first.
    pub(super) fn toil(
        &mut self,
        id: usize,
        pad: &mut Pad,
        actors: &mut [Actor],
        able: bool,
        here: bool,
    ) {
        let f = &mut self.fighters[id];
        let asked = pad.pickup || pad.work.is_some();
        if !pad.hold && !asked && !f.eager && f.toil.is_none() && f.tool.is_none() {
            return;
        }
        let n = self.balance.clone();
        let p = actors[id];
        if pad.pickup {
            (f.eager, f.wish) = (!here, None);
        }
        if pad.work.is_some() {
            (f.eager, f.wish) = (true, pad.work);
        }
        f.eager &= pad.hold || asked;
        let able = able && f.depth <= CHEST && pad.action.is_none();
        let still = pad.movement == Vec2::ZERO;
        if let Some(t) = f.toil {
            let stopped = !able || !still || p.hp < t.health.min(f.most_health(&n)) - 0.001;
            let there = self.gap(t.spot, &p, actors).is_some();
            let f = &mut self.fighters[id];
            let h = f.gesture;
            let swings =
                h.release == 0 && h.action.is_some_and(Action::tool) && h.age < CHOP_CONTACT + 3;
            if stopped {
                if swings && h.action != pad.action {
                    f.cancel();
                    f.cooldown = f.cooldown.min(4);
                }
                (f.toil, f.eager) = (None, false);
            } else if !there {
                // Somebody else has emptied it. As a blow the stroke would hurt whoever is behind.
                if swings && h.age < CHOP_CONTACT {
                    f.cancel();
                    f.cooldown = f.cooldown.min(4);
                }
                f.toil = None;
            } else if !pad.hold && !swings {
                f.toil = None;
            } else if !pad.hold {
                f.toil.as_mut().unwrap().ending = true;
            }
        }
        let f = &self.fighters[id];
        if f.toil.is_none()
            && f.eager
            && able
            && still
            && f.cooldown == 0
            && f.gesture.action.is_none()
            && let Some(spot) = match f.wish {
                Some(at) => self.named(at, &p, actors),
                None => self.spot(id, actors),
            }
            && let Some((sort, at)) = self.spot_at(spot, actors)
        {
            let left = match spot {
                Spot::Plant(i) => 1. - self.plants[i].done,
                Spot::Rooted(_) => 1.,
            };
            let f = &mut self.fighters[id];
            // The tool of the last stroke is not their own.
            (f.eager, f.tool) = (false, None);
            let means = f.means(sort, &n);
            let full = f.pupil.is_some_and(|p| p.plucked >= PLUCKS) && TERRAIN.sky(at);
            let means = if full { Err(Refusal::Share) } else { means };
            match means {
                Ok(tool) => {
                    f.tool = tool;
                    let work = n.work(sort);
                    let metal = work.tool.and_then(|place| f.wields(place));
                    let speed = metal.map_or(1., |tool| n.speed(tool.tier));
                    let ticks = left * work.seconds / speed / DT;
                    f.toil = Some(Toil {
                        spot,
                        sort,
                        age: 0,
                        health: p.hp,
                        ending: false,
                        bare: work.tool.is_none(),
                        beat: ticks / (ticks / BEAT).round().max(1.),
                        far: at.distance(p.at),
                    });
                }
                Err(why) => f.events.push(Event::Refused(why)),
            }
        }
        if let Some(t) = &mut self.fighters[id].toil {
            t.age += 1;
            t.health = p.hp;
            let t = *t;
            if let Some((_, at)) = self.spot_at(t.spot, actors) {
                (pad.aim, pad.ground) = (at, at);
            }
            pad.sprint = false;
            pad.off = false;
            match t.spot {
                Spot::Rooted(_) => pad.action = stroke_at(t.sort).filter(|_| !t.ending),
                Spot::Plant(i) => self.pick(id, i, actors, &n),
            }
        }
        let f = &mut self.fighters[id];
        let swung = f.tool.and_then(|t| stroke_of(ITEMS[usize::from(t)].kind));
        if f.toil.is_none() && (swung.is_none() || f.gesture.action != swung) {
            f.tool = None;
        }
    }
    /// One tick of work at a plant.
    fn pick(&mut self, id: usize, i: usize, actors: &[Actor], n: &Balance) {
        let sort = self.plants[i].sort;
        let work = n.work(sort);
        let f = &mut self.fighters[id];
        let tool = work.tool.and_then(|place| f.wields(place));
        let speed = tool.map_or(1., |tool| n.speed(tool.tier));
        let plant = &mut self.plants[i];
        plant.done += DT * speed / work.seconds;
        if plant.done < 0.9999 {
            return;
        }
        (plant.done, plant.gone) = (0., Some(0));
        let (at, lift) = (plant.at, plant.lift);
        f.toil = None;
        let Some(item) = sort.gives().and_then(items::index) else {
            return;
        };
        if let Some(p) = f.pupil.as_mut().filter(|_| TERRAIN.sky(at)) {
            p.plucked = p.plucked.saturating_add(work.pieces as u8);
        }
        let gain = work.lesson(&n.levels, None) * work.pieces as f64;
        let left = self.give(id, Some(item), work.pieces, sort, gain);
        self.leave(item, left, at, lift, actors);
    }
    /// How fast the strokes of a tool come at what it would hit. Only spots know the metal.
    pub(super) fn speed(&self, id: usize, tool: Action, aim: Vec2, actors: &[Actor]) -> f32 {
        let (p, f) = (&actors[id], &self.fighters[id]);
        let ahead = land::around(Some(&self.land), actors.len(), p.at, p.at, 3.5)
            .into_iter()
            .filter(|&j| {
                let way = actors[j].at - p.at;
                j != id
                    && actors[j].hp > 0.
                    && level(actors[j].lift, p.lift)
                    && way.length() <= tool.reach() + actors[j].radius() * 0.62
                    && way.dot(aim) > way.length() * 0.86
            })
            .min_by(|a, b| {
                let far = |j: usize| actors[j].at.distance_squared(p.at);
                far(*a).total_cmp(&far(*b))
            });
        let sort = ahead.and_then(|j| self.land.sort(j, actors[j].kind));
        if sort.and_then(stroke_at) != Some(tool) {
            return 1.;
        }
        let place = usize::from(tool == Action::Pick);
        f.wields(place)
            .map_or(1., |item| self.balance.speed(item.tier))
    }
    /// A stroke of an axe or a pickaxe lands on a tree or a rock.
    pub(super) fn strike(
        &mut self,
        id: usize,
        j: usize,
        tool: Action,
        dir: Vec2,
        actors: &mut [Actor],
    ) {
        let n = self.balance.clone();
        let Some(sort) =
            (self.land.sort(j, actors[j].kind)).filter(|s| stroke_at(*s) == Some(tool))
        else {
            return;
        };
        let work = n.work(sort);
        let f = &mut self.fighters[id];
        if f.held(items::MAIN).is_some_and(|i| i.kind == Kind::Maul) {
            return;
        }
        let level = f.level(work.skill, &n);
        if level < work.level {
            // Once is enough, however long somebody hammers at it.
            if f.balked != Some(j) {
                f.events.push(Event::Refused(Refusal::Level(sort)));
            }
            f.balked = Some(j);
            return;
        }
        f.balked = None;
        let pieces = self.land.hit(actors, j, tool, dir, work.stroke(), &n);
        if pieces == 0 {
            return;
        }
        let a = actors[j];
        if sort.tree() {
            let Some(item) = sort.gives().and_then(items::index) else {
                return;
            };
            let gain = work.lesson(&n.levels, None) * pieces as f64;
            let left = self.give(id, Some(item), pieces, sort, gain);
            if sort == Sort::Tree {
                // They fall out of the trunk when it breaks.
                self.land.damage[j].logs = left;
            } else {
                self.leave(item, left, a.at - dir * (a.radius() + 1.), a.lift, actors);
            }
            return;
        }
        for _ in 0..pieces {
            let luck = self.roll();
            let found = work.find(level, n.levels.top, luck);
            let gain = work.lesson(&n.levels, found);
            let left = self.give(id, found, 1, sort, gain);
            if let Some(item) = found {
                self.leave(item, left, a.at - dir * (a.radius() + 0.45), a.lift, actors);
            }
        }
    }
    /// Teach and fill the pack. Returns how many had no room.
    fn give(
        &mut self,
        id: usize,
        item: Option<ItemIndex>,
        count: usize,
        of: Sort,
        gain: f64,
    ) -> usize {
        let n = self.balance.clone();
        let skill = n.work(of).skill;
        let f = &mut self.fighters[id];
        f.events.push(Event::Found {
            item,
            count: if item.is_some() { count as u8 } else { 0 },
            skill,
            gain: gain.round() as u16,
        });
        f.skills.learn(skill, gain, &n, &mut f.events);
        let Some(item) = item else { return 0 };
        let mut left = count;
        while left > 0 && f.gear.stow(Thing::new(item)).is_ok() {
            left -= 1;
        }
        if left > 0 {
            f.events.push(Event::Refused(Refusal::PackFull));
        }
        left
    }
    fn leave(&mut self, item: ItemIndex, count: usize, at: Vec2, lift: f32, actors: &[Actor]) {
        for _ in 0..count {
            self.lay(Thing::new(item), at, lift, actors);
        }
    }
    /// The next throw of the dice, 0 to 1.
    pub(super) fn roll(&mut self) -> f32 {
        self.dice = self.dice.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.dice;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / (1_u64 << 24) as f32
    }
}
