//! Three stand-ins that keep a saved world from running dry, because nothing in it starts anew.
//! Crafting and gathering will replace them: then this file goes.
use crate::sim::{
    Body, Server, Snapshot,
    items::{Kind, Loose},
    rules::START_RUNES,
    start::GOODS_LAID,
};
use glam::Vec2;
use std::collections::{BTreeMap, HashMap};

/// Seconds without a blow until runes come back, one of each element a second.
const PEACE: u32 = 10;
/// Seconds until a tree or rock stands again, and how far everybody has to be from it.
const REGROW: u32 = 300;
const FAR: f32 = 15.;
/// Seconds until the empty place of one of the goods has its thing again.
const REFILL: u32 = 600;
/// Seconds until something that was dropped is gone.
const VANISH: u32 = 1800;

/// How long things have been as they are, in seconds.
#[derive(Clone, Debug, Default)]
pub struct Ages {
    /// Since a tree or rock was felled, by actor.
    pub gone: BTreeMap<usize, u32>,
    /// Since a place of the goods was emptied, by item.
    pub empty: BTreeMap<String, u32>,
    /// Of what lies anywhere else. Things on the ground never move, so a place names one.
    pub(super) lying: HashMap<Key, u32>,
}
type Key = (u8, [u32; 3]);
fn key(l: &Loose) -> Key {
    (l.item, [l.at.x, l.at.y, l.lift].map(f32::to_bits))
}
impl Ages {
    pub fn of(&self, l: &Loose) -> u32 {
        self.lying.get(&key(l)).copied().unwrap_or(0)
    }
    pub fn put(&mut self, l: &Loose, age: u32) {
        self.lying.insert(key(l), age);
    }
}

pub struct StandIn {
    pub ages: Ages,
    rows: Vec<Loose>,
    /// The last blow of each character, dealt or taken.
    blow: Vec<Option<u32>>,
}
impl StandIn {
    pub fn new(ages: Ages) -> Self {
        Self {
            ages,
            rows: GOODS_LAID.clone(),
            blow: vec![],
        }
    }
    /// After every tick. The work is done once a second.
    pub fn tick(&mut self, server: &mut Server) {
        let s = server.snapshot();
        let Some(play) = &s.play else {
            return;
        };
        self.blow.resize(play.fighters.len(), None);
        for t in play.touches.iter().filter(|t| t.amount > 0.) {
            for id in [t.id, t.by] {
                if let Some(blow) = self.blow.get_mut(id) {
                    *blow = Some(s.tick);
                }
            }
        }
        if !s.tick.is_multiple_of(60) {
            return;
        }
        let back = self.regrown(s);
        server.regrow(&back);
        self.runes(server);
        self.things(server);
    }
    fn regrown(&mut self, s: &Snapshot) -> Vec<usize> {
        let play = s.play.as_ref().unwrap();
        let mut back = vec![];
        for (id, a) in s.actors.iter().enumerate() {
            if !a.kind.rooted() || a.hp > 0. {
                self.ages.gone.remove(&id);
                continue;
            }
            let gone = self.ages.gone.entry(id).or_default();
            *gone = gone.saturating_add(1);
            let near = |at: Vec2| at.distance(a.at) < FAR;
            let people = 0..play.fighters.len();
            // Animals do not count.
            let mut people = people
                .into_iter()
                .filter(|i| play.fighters[*i].beast.is_none());
            let watched = people.any(|i| {
                near(s.self_of(i).at) || s.actors[i].kind == Body::Person && near(s.actors[i].at)
            });
            let covered = play.graves.iter().any(|g| g.at.distance(a.at) < 3.);
            if *gone >= REGROW && !watched && !covered {
                back.push(id);
            }
        }
        back
    }
    fn runes(&mut self, server: &mut Server) {
        let tick = server.snapshot().tick;
        let (actors, play) = server.field();
        for (id, f) in play.fighters.iter_mut().enumerate() {
            let calm = self.blow[id].is_none_or(|t| tick - t >= PEACE * 60);
            if actors[id].hp <= 0. || !calm {
                continue;
            }
            // The first bag only, or two of them would bring twice as many.
            if let Some(bag) = (f.gear.pack.iter_mut()).find(|t| t.info().kind == Kind::Bag) {
                bag.runes = bag.runes.map(|n| n.max((n + 1).min(START_RUNES)));
            }
        }
    }
    fn things(&mut self, server: &mut Server) {
        let (_, play) = server.field();
        let mut here = vec![false; self.rows.len()];
        let old = std::mem::take(&mut self.ages.lying);
        play.items.retain(|l| {
            // Not everything in the catalog has a place in the rows.
            let row = self.rows.iter().position(|r| r.item == l.item);
            if let Some(row) = row.filter(|&row| key(&self.rows[row]) == key(l)) {
                here[row] = true;
                return true;
            }
            let age = old.get(&key(l)).map_or(0, |a| a.saturating_add(1));
            self.ages.lying.insert(key(l), age);
            age < VANISH
        });
        play.land.drops.retain_mut(|d| {
            d.age = d.age.saturating_add(1);
            d.age < VANISH
        });
        for (row, here) in here.into_iter().enumerate() {
            let id = self.rows[row].info().id;
            if here {
                self.ages.empty.remove(id);
                continue;
            }
            let empty = self.ages.empty.entry(id.into()).or_default();
            *empty += 1;
            if *empty >= REFILL {
                self.ages.empty.remove(id);
                play.items.push(self.rows[row].clone());
            }
        }
    }
}
