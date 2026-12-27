//! Skills that grow with use. Only experience is kept; levels follow from the balance.
use super::{
    Server, Spell,
    balance::{Balance, Numbers},
    play::{Action, Fighter, Pad, Play},
    rules::Event,
};

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Skill {
    Health,
    Strength,
    Defense,
    Archery,
    Arcana,
    Devotion,
    Mining,
    Forestry,
    Foraging,
    Smithing,
    Fletching,
    Tailoring,
    Goldsmithing,
    Enchanting,
    Alchemy,
    Taming,
    Cooking,
    Fishing,
}
impl Skill {
    pub const ALL: [Self; 18] = [
        Self::Health,
        Self::Strength,
        Self::Defense,
        Self::Archery,
        Self::Arcana,
        Self::Devotion,
        Self::Mining,
        Self::Forestry,
        Self::Foraging,
        Self::Smithing,
        Self::Fletching,
        Self::Tailoring,
        Self::Goldsmithing,
        Self::Enchanting,
        Self::Alchemy,
        Self::Taming,
        Self::Cooking,
        Self::Fishing,
    ];
    /// The race keeps the fifteen skills it started with.
    pub const RACE: [Self; 15] = *Self::ALL.first_chunk().unwrap();
    pub fn name(self) -> &'static str {
        match self {
            Self::Health => "Health",
            Self::Strength => "Strength",
            Self::Defense => "Defense",
            Self::Archery => "Archery",
            Self::Arcana => "Arcana",
            Self::Devotion => "Devotion",
            Self::Mining => "Mining",
            Self::Forestry => "Forestry",
            Self::Foraging => "Foraging",
            Self::Smithing => "Smithing",
            Self::Fletching => "Fletching",
            Self::Tailoring => "Tailoring",
            Self::Goldsmithing => "Goldsmithing",
            Self::Enchanting => "Enchanting",
            Self::Alchemy => "Alchemy",
            Self::Taming => "Taming",
            Self::Cooking => "Cooking",
            Self::Fishing => "Fishing",
        }
    }
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }
    /// Which skill a spell belongs to: wards and life are Devotion.
    pub fn of(spell: Spell) -> Self {
        Self::of_element(spell.element())
    }
    pub fn of_element(element: usize) -> Self {
        match element {
            3 | 4 => Self::Devotion,
            _ => Self::Arcana,
        }
    }
}

/// Experience in each skill, in the order of `Skill::ALL`.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Skills([f64; Skill::ALL.len()]);
impl Skills {
    pub fn experience(&self, skill: Skill) -> f64 {
        self.0[skill as usize]
    }
    pub fn set(&mut self, skill: Skill, experience: f64) {
        self.0[skill as usize] = experience.max(0.);
    }
    pub fn level(&self, skill: Skill, b: &Balance) -> u8 {
        b.levels.of(self.experience(skill))
    }
    /// All levels together.
    pub fn total(&self, b: &Balance) -> u32 {
        Skill::ALL.map(|s| u32::from(self.level(s, b))).iter().sum()
    }
    /// Learn something. A new level is told.
    pub(crate) fn learn(
        &mut self,
        skill: Skill,
        amount: f64,
        b: &Balance,
        events: &mut Vec<Event>,
    ) {
        if amount <= 0. {
            return;
        }
        let before = self.level(skill, b);
        self.0[skill as usize] += amount;
        let after = self.level(skill, b);
        if after > before {
            events.push(Event::Level(skill, after));
        }
    }
}

impl Fighter {
    pub fn level(&self, skill: Skill, n: &Balance) -> u8 {
        self.skills.level(skill, n)
    }
    /// A lesson of a fight: points of damage or health. Animals learn nothing.
    pub(crate) fn learn(&mut self, skill: Skill, points: f32, n: &Balance) {
        if self.beast.is_some() {
            return;
        }
        let l = &n.lessons;
        let each = match skill {
            Skill::Strength => l.strength,
            Skill::Archery => l.archery,
            Skill::Arcana => l.arcana,
            Skill::Devotion => l.devotion,
            Skill::Defense => l.defense,
            _ => return,
        };
        let amount = f64::from(points * each);
        self.skills.learn(skill, amount, n, &mut self.events);
        let body = amount * f64::from(l.health);
        self.skills.learn(Skill::Health, body, n, &mut self.events);
    }
    /// The most runes that a cast of this skill gets.
    pub fn most_runes(&self, skill: Skill, n: &Balance) -> u8 {
        if self.endless {
            return super::MAX_STACK;
        }
        n.most_runes(self.level(skill, n))
    }
    /// Full health.
    pub fn most_health(&self, n: &Balance) -> f32 {
        if let Some(most) = self.shown_health {
            return most;
        }
        match &self.beast {
            Some(b) => n.animal(b.kind).health,
            None => n.health(self.level(Skill::Health, n)) + self.meal.extra(),
        }
    }
    /// The part of damage that practice in Defense leaves.
    pub(crate) fn suffers(&self, n: &Balance) -> f32 {
        n.suffered(self.level(Skill::Defense, n))
    }
    /// A cast gets as many runes as its skill allows. What more would need is told once.
    pub(crate) fn count_runes(&mut self, pad: &mut Pad, n: &Balance) {
        if pad.power < 2 {
            return;
        }
        let cast = match pad.action {
            Some(Action::Cast(spell)) => Some(Skill::of(spell)),
            _ => None,
        };
        for skill in pad.own.map(Skill::of_element).into_iter().chain(cast) {
            let most = self.most_runes(skill, n);
            if pad.power <= most {
                continue;
            }
            pad.power = most;
            let bit = 1 << (u8::from(skill == Skill::Devotion) * 2 + most - 1);
            if self.hinted & bit == 0 {
                self.hinted |= bit;
                let need = n.fighting.runes[usize::from(most)];
                self.events.push(Event::Fewer(skill, need));
            }
        }
    }
}
impl Play {
    /// What practice adds to the damage of somebody's spells.
    pub(crate) fn gain(&self, id: usize, spell: Spell) -> f32 {
        let n = &self.balance;
        (self.fighters.get(id)).map_or(1., |f| n.sharper(f.level(Skill::of(spell), n)))
    }
    pub fn most_health(&self, id: usize) -> f32 {
        (self.fighters.get(id)).map_or(100., |f| f.most_health(&self.balance))
    }
    pub(crate) fn suffered(&self, id: usize) -> f32 {
        (self.fighters.get(id)).map_or(1., |f| f.suffers(&self.balance))
    }
    /// Everybody learns from what they did to others in this tick.
    pub(crate) fn teach(&mut self) {
        let n = self.balance.clone();
        for t in self.touches.iter().filter(|t| t.id != t.by) {
            let skill = match t.with {
                _ if t.amount < 0. => Skill::Devotion,
                Action::Cast(_) => Skill::Arcana,
                Action::Bow => Skill::Archery,
                Action::Punch => continue,
                _ => Skill::Strength,
            };
            if let Some(f) = self.fighters.get_mut(t.by) {
                f.learn(skill, t.amount.abs(), &n);
            }
        }
    }
}
impl Server {
    /// Other numbers from the next tick on. Nobody loses experience or things over it.
    pub fn rebalance(&mut self, n: Numbers) {
        let s = &mut self.state;
        let Some(play) = &mut s.play else { return };
        for (f, a) in play.fighters.iter_mut().zip(&mut s.actors) {
            let most = f.most_health(&n);
            a.hp = a.hp.min(most);
            if let Some(w) = &mut f.wisp {
                w.health = w.health.min(most);
            }
            f.stamina = f.stamina.min(f.stamina_limit(&n));
            if f.gathering
                .is_some_and(|g| !n.harvest.contains_key(&g.target.item))
            {
                f.gathering = None;
            }
        }
        play.balance = n;
    }
}
