//! The window and the fatal tick use the same selection, down to the order of ties.
use super::{
    Actor, Balance, Body, Deed, Gear, Play, Sort,
    balance::Yield,
    items::{self, BELT, ITEMS, ItemIndex, Kind, MAIN, OFF, PACK_SLOTS, Pick, Thing},
};
use crate::terrain::{Area, CRATER, TERRAIN, cave};
use glam::Vec2;
use std::cmp::Reverse;

pub const RINGS: [f32; 4] = [100., 78., 56., 30.];
pub(crate) const PACK_COUNTS: [usize; RINGS.len() + 1] = [3, 6, 10, 15, PACK_SLOTS];

pub fn ring(at: Vec2, lift: f32) -> Option<usize> {
    if cave::below(at, lift) || TERRAIN.area(at) != Area::Waste {
        return None;
    }
    let distance = at.distance(CRATER);
    Some(RINGS.partition_point(|&r| distance < r))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stakes {
    pub pack: [bool; PACK_SLOTS],
    pub worn: [bool; 12],
    pub belt: [bool; BELT.len()],
}

fn rank(n: &Balance, item: ItemIndex) -> Option<u8> {
    let info = ITEMS[usize::from(item)];
    if info.kind == Kind::Relic || info.id == items::THREEFOLD {
        return None;
    }
    if matches!(info.id, "U06" | "Y16" | "Y17" | "Y18" | "Z37") {
        return Some(0);
    }
    if let Some(r) = n.recipe(item) {
        return Some(r.level);
    }
    let gather = Sort::ALL.into_iter().filter_map(|s| {
        let w = n.work(s);
        match &w.yields {
            Yield::Sure(i) if *i == item => Some(w.level),
            Yield::Luck { finds, .. } => finds.iter().find(|f| f.item == item).map(|f| f.level),
            _ => None,
        }
    });
    let tier = if info.rare() {
        5
    } else {
        info.tier.clamp(1, 5)
    };
    Some(
        gather
            .min()
            .unwrap_or(n.metals[usize::from(tier - 1)].level),
    )
}

impl Stakes {
    fn select(gear: &Gear, n: &Balance, ring: usize) -> Self {
        let mut out = Self::default();
        fn best(
            n: &Balance,
            slot: &mut [bool],
            entries: impl Iterator<Item = (usize, ItemIndex)>,
            count: usize,
        ) {
            let mut order: Vec<_> = entries
                .filter_map(|(i, item)| Some((Reverse(rank(n, item)?), i)))
                .collect();
            order.sort_unstable();
            for (_, i) in order.into_iter().take(count) {
                slot[i] = true;
            }
        }
        let pack = gear.pack.iter().enumerate().map(|(i, t)| (i, t.item));
        best(n, &mut out.pack, pack, PACK_COUNTS[ring]);
        if ring >= 3 {
            let worn = gear
                .worn
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != OFF || !gear.two_handed())
                .filter_map(|(i, item)| Some((i, (*item)?)));
            best(
                n,
                &mut out.worn,
                worn,
                if ring == 3 { 1 } else { gear.worn.len() },
            );
            if gear.two_handed() {
                out.worn[OFF] = out.worn[MAIN];
            }
        }
        if ring == 4 {
            out.belt = gear.belt.map(|i| i.is_some_and(|i| rank(n, i).is_some()));
        }
        out
    }

    fn take(self, gear: &mut Gear) -> Vec<Thing> {
        let marked = |(i, yes): (usize, bool)| yes.then_some(i);
        let pack = self
            .pack
            .into_iter()
            .enumerate()
            .rev()
            .filter_map(marked)
            .map(Pick::DropStack);
        let worn = self
            .worn
            .into_iter()
            .enumerate()
            .filter_map(marked)
            .map(Pick::DropWorn);
        let belt = self
            .belt
            .into_iter()
            .enumerate()
            .filter_map(marked)
            .map(Pick::DropBelt);
        pack.chain(worn)
            .chain(belt)
            .filter_map(|pick| gear.drop_pick(pick))
            .collect()
    }

    /// One id per marked stack or piece, in pack, worn and belt order.
    pub(crate) fn marked(&self, gear: &Gear) -> Vec<ItemIndex> {
        let pack = gear
            .pack
            .iter()
            .enumerate()
            .filter_map(|(i, t)| self.pack[i].then_some(t.item));
        let worn =
            gear.worn.iter().enumerate().filter_map(|(i, t)| {
                t.filter(|_| self.worn[i] && (i != OFF || !gear.two_handed()))
            });
        let belt = gear
            .belt
            .iter()
            .enumerate()
            .filter_map(|(i, t)| t.filter(|_| self.belt[i]));
        pack.chain(worn).chain(belt).collect()
    }
}

impl Play {
    pub fn wasteland(&self, p: &Actor) -> bool {
        self.land.solid.is_some() && ring(p.at, p.lift).is_some()
    }

    pub fn stakes(&self, id: usize, p: &Actor) -> Stakes {
        self.risk(id, p)
            .map(|(_, stakes)| stakes)
            .unwrap_or_default()
    }

    pub(crate) fn risk(&self, id: usize, p: &Actor) -> Option<(u8, Stakes)> {
        if self.land.solid.is_some()
            && p.kind == Body::Person
            && let Some(r) = ring(p.at, p.lift)
        {
            return Some((
                r as u8 + 1,
                Stakes::select(&self.fighters[id].gear, &self.balance, r),
            ));
        }
        None
    }

    pub(super) fn forfeit(&mut self, id: usize, actors: &[Actor]) {
        let p = &actors[id];
        let marked = self.stakes(id, p);
        for t in marked.take(&mut self.fighters[id].gear) {
            self.trace.item(id, Deed::Dropped, t.item, t.count);
            self.shed(t, p.at, p.lift, actors);
        }
        if self.fighters[id].outlaw {
            let pack = &mut self.fighters[id].gear.pack;
            let (bound, loose) = std::mem::take(pack)
                .into_iter()
                .partition(|t| t.info().kind == Kind::Relic);
            *pack = bound;
            for t in Vec::<Thing>::from(loose) {
                self.trace.item(id, Deed::Dropped, t.item, t.count);
                self.shed(t, p.at, p.lift, actors);
            }
        }
    }
}

#[cfg(test)]
mod tests;
