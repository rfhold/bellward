//! World PvP only. A directed pair of stays shares an incident until either dies
//! or 30 seconds pass without hostile contact. Leaving ends a stay; saves keep
//! the score, not open fights. A miss or a work stroke never reaches this code.
use super::{
    Play,
    items::{self, Kind, PACK_SLOTS, Thing},
};
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

const QUIET: u32 = 30 * 60;

#[derive(Clone, Debug, Default)]
pub(super) struct Incidents {
    pub(super) enabled: bool,
    tick: u32,
    active: BTreeMap<(u32, u32), Incident>,
}

#[derive(Clone, Debug)]
struct Incident {
    start: (u32, usize),
    last: u32,
}

impl Incidents {
    pub(super) fn begin(&mut self, tick: u32) {
        self.tick = tick;
        self.active
            .retain(|_, fight| tick.wrapping_sub(fight.last) < QUIET);
    }
}

/// Ordered observations for the current tick. (tick, ordinal) identifies a resolution.
#[derive(Clone, Copy, Debug, serde::Serialize)]
pub(crate) struct Judgment {
    tick: u32,
    ordinal: usize,
    incident: (u32, usize),
    by: usize,
    target: usize,
    killed: bool,
    attacker: [i8; 2],
    victim: [i8; 2],
}

impl Play {
    /// Whether somebody carries the seal of the watch. What a dead one owns lies in its grave.
    fn sealed(&self, id: usize) -> bool {
        let grave = self.graves.iter().find(|g| g.owner == id);
        let gear = grave.map_or(&self.fighters[id].gear, |g| &g.gear);
        items::index(items::SEAL).is_some_and(|seal| gear.count(seal) > 0)
    }
    /// Gives a guard the seal of the watch, once. In a full pack the last thing makes room and waits
    /// with what the steward keeps.
    pub fn seal(&mut self, id: usize) {
        let seal = items::index(items::SEAL).unwrap();
        if self.sealed(id) {
            return;
        }
        let f = &mut self.fighters[id];
        let grave = self.graves.iter_mut().find(|g| g.owner == id);
        let pack = &mut grave.map_or(&mut f.gear, |g| &mut g.gear).pack;
        if pack.len() >= PACK_SLOTS
            && let Some(i) = pack.iter().rposition(|t| t.info().kind != Kind::Relic)
        {
            f.trade.owed.push(pack.remove(i));
        }
        pack.push(Thing::new(seal));
    }
    /// Resolve once at contact, after armor and blocking, before clamping to remaining HP.
    pub(super) fn hostile(&mut self, by: usize, target: usize, hp: f32, damage: f32) -> f32 {
        if let Some(left) = self.ring_blow(by, target, hp, damage) {
            return left;
        }
        if let Some(left) = self.sheltered(by, target, hp, damage) {
            return left;
        }
        if !self.incidents.enabled || by == target || hp <= 0. {
            return damage;
        }
        let Some(source) = self.fighters.get(by) else {
            return damage;
        };
        let Some(victim) = self.fighters.get(target) else {
            return damage;
        };
        if source.beast.is_some() || victim.beast.is_some() {
            return damage;
        }
        let pair = (source.life, victim.life);
        let before = source.reputation;
        let mark = victim.reputation;
        let damage = if mark == 3 { damage * 0.95 } else { damage };
        let killed = damage >= hp;
        let tick = self.incidents.tick;
        let ordinal = self.judgments.len();
        let fight = self.incidents.active.entry(pair).or_insert(Incident {
            start: (tick, ordinal),
            last: tick,
        });
        fight.last = tick;
        let incident = fight.start;
        if incident != (tick, ordinal) && !killed {
            return damage;
        }
        let after = match (mark < 0, killed) {
            (true, false) => before,
            (true, true) => (before + 1).min(3),
            (false, false) => (before - 1).max(-3),
            (false, true) if before <= -2 => -3,
            (false, true) => -2,
        };
        let fixed = [by, target].map(|id| self.fighters[id].outlaw);
        let sealed = [by, target].map(|id| self.sealed(id));
        let after = if fixed[0] || sealed[0] && after < before {
            before
        } else {
            after
        };
        self.fighters[by].reputation = after;
        if killed {
            if !fixed[1] && !(sealed[1] && mark > 0) {
                self.fighters[target].reputation = mark - mark.signum();
            }
            self.incidents
                .active
                .retain(|&(a, b), _| a != pair.1 && b != pair.1);
        }
        self.judgments.push(Judgment {
            tick,
            ordinal,
            incident,
            by,
            target,
            killed,
            attacker: [before, after],
            victim: [mark, self.fighters[target].reputation],
        });
        damage
    }
}
