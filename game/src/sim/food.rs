//! Meals, milking and the shoals visible from the banks.
use super::{
    items::{self, ITEMS, ItemIndex, Thing},
    solid::reaches,
    *,
};
use crate::terrain::cave;
use glam::{Vec2, vec2};
use std::sync::LazyLock;

pub const LASTS: u32 = 4 * 60 * 60;

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Meal {
    pub peak: u8,
    pub left: u32,
}
impl Meal {
    pub fn extra(self) -> f32 {
        f32::from(self.peak) * self.left as f32 / LASTS as f32
    }
}

pub fn raw(item: ItemIndex) -> bool {
    ITEMS
        .get(usize::from(item))
        .is_some_and(|i| ("T10"..="T25").contains(&i.id))
}
pub fn dish(item: ItemIndex) -> bool {
    ITEMS
        .get(usize::from(item))
        .is_some_and(|i| ("T30"..="T45").contains(&i.id))
}
pub fn edible(item: ItemIndex) -> bool {
    raw(item) || dish(item)
}

impl Fighter {
    pub(crate) fn healing(&self) -> f32 {
        if self.meal.left > 0 { 0.5 } else { 1. }
    }
    pub(super) fn digest(
        &mut self,
        id: usize,
        p: &mut Actor,
        n: &Balance,
        trace: &mut trace::Trace,
    ) {
        if self.meal.left == 0 {
            return;
        }
        let hp = match &mut self.wisp {
            Some(w) => &mut w.health,
            None => &mut p.hp,
        };
        self.meal.left -= 1;
        if *hp <= 0. || self.meal.left == 0 {
            self.meal = Meal::default();
        }
        let cap = self.most_health(n);
        let hp = match &mut self.wisp {
            Some(w) => &mut w.health,
            None => &mut p.hp,
        };
        let before = *hp;
        *hp = hp.min(cap);
        trace.health(id, before, *hp, id, trace::Via::MealFade);
    }
    pub(super) fn eat(&mut self, p: &mut Actor, item: ItemIndex, tick: u32, n: &Balance) -> bool {
        if self.beast.is_some() || p.hp <= 0. || self.gear.count(item) == 0 {
            return false;
        }
        if raw(item) {
            p.hurt(4.);
            p.flinch = 0.15;
            self.hurt = true;
        } else if let Some(&peak) = n.meals.get(&item) {
            // Compare the original portions. A second skewer cannot refresh the first one.
            if self.meal.peak >= peak {
                self.events.push(Event::Refused(Refusal::Full));
                return false;
            }
            p.hp += f32::from(peak - self.meal.peak);
            self.meal = Meal { peak, left: LASTS };
            p.heal_glow(1, tick);
        } else {
            return false;
        }
        self.gear.spend(item);
        self.tell(Deed::Ate, item);
        true
    }
    pub fn rod(&self) -> bool {
        self.gear
            .item(items::MAIN)
            .is_some_and(|i| i.kind == items::Kind::Rod)
    }
}

pub fn source(item: ItemIndex) -> Option<&'static str> {
    Some(match ITEMS.get(usize::from(item))?.id {
        "T18" | "T19" => "River",
        "T20" => "Swamp",
        "T21" => "Sea",
        "T22" => "Ice",
        "T23" => "Cave",
        "T24" => "Lava",
        "Z41" => "Cow",
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Harvest {
    pub item: ItemIndex,
    pub at: Vec2,
    pub lift: f32,
    pub cow: Option<usize>,
}
impl Harvest {
    pub fn name(self) -> &'static str {
        ITEMS[usize::from(self.item)].name
    }
    pub fn reach(self) -> f32 {
        if self.cow.is_some() { 2.15 } else { 4.5 }
    }
    pub fn can(self, f: &Fighter) -> bool {
        self.cow.is_some() || f.rod()
    }
    pub fn cow(id: usize, a: &Actor) -> Option<Self> {
        (a.kind == Body::Beast(Beast::Cow) && a.hp > 0.).then(|| Self {
            item: items::index("Z41").unwrap(),
            at: a.at,
            lift: a.lift,
            cow: Some(id),
        })
    }
}

pub static SHOALS: LazyLock<Vec<Harvest>> = LazyLock::new(|| {
    [
        ("T18", 0., 42.),
        ("T18", 25., 46.),
        ("T18", -37., 39.),
        ("T19", -70., 30.),
        ("T19", -97., -12.),
        ("T19", 36., 56.),
        ("T20", -383., -38.),
        ("T20", -443., 22.),
        ("T20", -454., 71.),
        ("T21", 106., 76.),
        ("T21", 92., 106.),
        ("T21", -81., 174.),
        ("T21", -131., 172.),
        ("T22", -55., -367.),
        ("T22", -44., -372.),
        ("T22", -202., -319.),
        ("T23", -385., -215.),
        ("T23", -393., -215.),
        ("T24", -170., -173.),
        ("T24", -154., -169.),
        ("T24", -143., -155.),
    ]
    .into_iter()
    .map(|(id, x, z)| Harvest {
        item: items::index(id).unwrap(),
        at: vec2(x, z),
        lift: if id == "T23" { cave::FLOOR } else { 0. },
        cow: None,
    })
    .collect()
});

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Gathering {
    pub target: Harvest,
    pub age: u32,
    pub span: u32,
    health: f32,
}
impl Play {
    pub fn harvest(&self, id: usize, actors: &[Actor], named: Option<Vec2>) -> Option<Harvest> {
        if self.balance.harvest.is_empty() || self.land.solid.is_none() {
            return None;
        }
        let p = &actors[id];
        let cows = land::around(Some(&self.land), actors.len(), p.at, p.at, 2.2)
            .into_iter()
            .filter_map(|j| Harvest::cow(j, &actors[j]));
        SHOALS
            .iter()
            .copied()
            .chain(cows)
            .filter(|t| {
                p.at.distance_squared(t.at) <= t.reach().powi(2)
                    && named.is_none_or(|at| {
                        at.distance(t.at) < if t.cow.is_some() { 0.85 } else { 0.3 }
                    })
                    && reaches(self.land.solid, p.at, p.lift, t.at, t.lift)
            })
            .min_by(|a, b| {
                a.at.distance_squared(p.at)
                    .total_cmp(&b.at.distance_squared(p.at))
            })
    }
    pub(super) fn gather_food(
        &mut self,
        id: usize,
        pad: &mut Pad,
        actors: &[Actor],
        able: bool,
        here: bool,
    ) -> bool {
        let p = &actors[id];
        let f = &mut self.fighters[id];
        let old = f.gathering.take();
        if !able
            || !pad.hold
            || f.beast.is_some()
            || f.depth > play::CHEST
            || pad.movement != Vec2::ZERO
            || pad.action.is_some()
            || pad.own.is_some()
            || pad.pick.is_some()
            || f.gesture.action.is_some()
            || here
        {
            return false;
        }
        let mut g = if let Some(mut g) = old {
            if let Some(j) = g.target.cow {
                let Some(cow) = actors.get(j).and_then(|a| Harvest::cow(j, a)) else {
                    return false;
                };
                g.target = cow;
            }
            let t = g.target;
            if !self.balance.harvest.contains_key(&t.item)
                || p.hp < g.health.min(f.most_health(&self.balance)) - 0.001
                || !t.can(f)
                || p.at.distance(t.at) > t.reach()
                || !reaches(self.land.solid, p.at, p.lift, t.at, t.lift)
            {
                return false;
            }
            g
        } else {
            if !(pad.pickup || pad.work.is_some()) {
                return false;
            }
            let Some(t) = self.harvest(id, actors, pad.work) else {
                return false;
            };
            if !t.can(&self.fighters[id]) {
                if pad.work.is_none() && self.spot(id, actors).is_some() {
                    return false;
                }
                self.fighters[id].events.push(Event::Refused(Refusal::Rod));
                return true;
            }
            let Some(&seconds) = self.balance.harvest.get(&t.item) else {
                return false;
            };
            let speed = if t.cow.is_some() {
                1.
            } else {
                1. + 0.01 * f32::from(self.fighters[id].level(Skill::Fishing, &self.balance) - 1)
            };
            Gathering {
                target: t,
                age: 0,
                span: (seconds / (speed * DT)).round() as u32,
                health: p.hp,
            }
        };
        let f = &mut self.fighters[id];
        (f.toil, f.tool, f.eager, f.wish) = (None, None, false, None);
        pad.aim = g.target.at;
        pad.ground = pad.aim;
        pad.sprint = false;
        g.age += 1;
        g.health = p.hp;
        if g.age < g.span {
            f.gathering = Some(g);
            return true;
        }
        let item = g.target.item;
        let skill = if g.target.cow.is_some() {
            Skill::Foraging
        } else {
            Skill::Fishing
        };
        let gain = f64::from(self.balance.harvest[&item]) * self.balance.levels.worth(1);
        f.events.push(Event::Found {
            item: Some(item),
            count: 1,
            skill,
            gain: gain.round() as u16,
        });
        f.skills.learn(skill, gain, &self.balance, &mut f.events);
        if let Err(thing) = f.gear.stow(Thing::new(item)) {
            f.events.push(Event::Refused(Refusal::PackFull));
            self.lay(thing, p.at, p.lift, actors);
        }
        true
    }
}
