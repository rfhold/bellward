//! What lies on the ground of a saved world. The goods of the balance come back to their places,
//! and what somebody dropped goes after a while, so that the ground never fills up.
use crate::sim::{
    Server,
    balance::Good,
    items::{ITEMS, Loose},
    start,
};
use std::collections::{BTreeMap, HashMap};

/// Seconds until something that was dropped is gone.
pub(super) const VANISH: u32 = 1800;

/// How long things have been as they are, in seconds.
#[derive(Clone, Debug, Default)]
pub struct Ages {
    /// Since one of the goods was last missing or came back, by item.
    pub empty: BTreeMap<String, u32>,
    /// Of what lies there. Things on the ground never move, so a place names one. 0 belongs to
    /// the world and stays until somebody takes it.
    pub(super) lying: HashMap<Key, u32>,
}
type Key = (u8, [u32; 3]);
fn key(l: &Loose) -> Key {
    (l.item, [l.at.x, l.at.y, l.lift].map(f32::to_bits))
}
impl Ages {
    /// What nobody has looked at yet was dropped just now.
    pub fn of(&self, l: &Loose) -> u32 {
        self.lying.get(&key(l)).copied().unwrap_or(1)
    }
    pub fn put(&mut self, l: &Loose, age: u32) {
        self.lying.insert(key(l), age);
    }
}

#[derive(Default)]
pub struct Goods {
    pub ages: Ages,
    /// The list that the places belong to. A new balance may bring another one.
    list: Vec<Good>,
    places: Vec<Loose>,
}
impl Goods {
    pub fn new(ages: Ages) -> Self {
        Self {
            ages,
            ..Self::default()
        }
    }
    /// After every tick. The work is done once a second.
    pub fn tick(&mut self, server: &mut Server) {
        if !server.snapshot().tick.is_multiple_of(60) || server.snapshot().play.is_none() {
            return;
        }
        let (_, play) = server.field();
        if self.list != play.balance.goods {
            self.list = play.balance.goods.clone();
            self.places = start::goods(&play.balance);
        }
        let old = std::mem::take(&mut self.ages.lying);
        play.items.retain(|l| {
            let age = match old.get(&key(l)) {
                Some(0) => 0,
                Some(age) => age.saturating_add(1),
                None => 1,
            };
            if age < VANISH {
                self.ages.put(l, age);
            }
            age < VANISH
        });
        play.land.drops.retain_mut(|d| {
            d.age = d.age.saturating_add(1);
            d.age < VANISH
        });
        let listed = |id: &String| (self.list.iter()).any(|g| ITEMS[usize::from(g.item)].id == id);
        self.ages.empty.retain(|id, _| listed(id));
        for good in &self.list {
            let id = ITEMS[usize::from(good.item)].id;
            let places = || self.places.iter().filter(|p| p.item == good.item);
            let there = play.items.iter().filter(|l| l.item == good.item);
            let there = there.filter(|l| self.ages.of(l) == 0).count();
            if there >= places().count() {
                self.ages.empty.remove(id);
                continue;
            }
            // One after the other comes back.
            let empty = self.ages.empty.entry(id.into()).or_default();
            *empty += 1;
            if (*empty as f32) < good.minutes * 60. {
                continue;
            }
            self.ages.empty.remove(id);
            let taken = |p: &&Loose| play.items.iter().any(|l| key(l) == key(p));
            if let Some(place) = places().find(|p| !taken(p)).cloned() {
                self.ages.put(&place, 0);
                play.items.push(place);
            }
        }
    }
}
