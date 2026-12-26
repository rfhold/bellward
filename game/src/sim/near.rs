//! What is close, by place, so that nobody has to look at everything in the world.
use super::{Effect, Kind::Ward};
use glam::{IVec2, Vec2};
use std::collections::{BTreeMap, BTreeSet};

/// Width of a cell in metres.
const CELL: f32 = 4.;
/// What covers more cells than this comes along with every answer.
const MOST: f32 = 36.;

/// Numbers by the boxes round their things.
#[derive(Clone, Debug, Default)]
pub(crate) struct Near {
    /// Where each bucket of cells begins in `ids`, and where the last one ends.
    begins: Vec<u32>,
    ids: Vec<u32>,
    /// Too large for cells, or put somewhere else since `fill`.
    anywhere: Vec<u32>,
}
impl Near {
    /// Start anew from numbers with the low and the high corner of their things.
    pub fn fill(&mut self, things: impl Iterator<Item = (usize, Vec2, Vec2)> + Clone) {
        let buckets = (things.clone().count() * 2).next_power_of_two().max(16);
        self.anywhere.clear();
        self.begins.clear();
        self.begins.resize(buckets + 1, 0);
        for (id, low, high) in things.clone() {
            match cells(low, high, MOST) {
                Some(all) => all.for_each(|c| self.begins[bucket(c, buckets)] += 1),
                None => self.anywhere.push(id as u32),
            }
        }
        let mut end = 0;
        for b in &mut self.begins {
            end += *b;
            *b = end;
        }
        self.ids.clear();
        self.ids.resize(end as usize, 0);
        for (id, low, high) in things {
            for c in cells(low, high, MOST).into_iter().flatten() {
                let b = &mut self.begins[bucket(c, buckets)];
                *b -= 1;
                self.ids[*b as usize] = id as u32;
            }
        }
    }
    /// This one jumped away from where it was at the last `fill`.
    pub fn stray(&mut self, id: usize) {
        self.anywhere.push(id as u32);
    }
    /// Add all whose boxes can touch the line from `a` to `b`, or something `by` wide round it, in
    /// the order of their numbers. Some that are further away come along.
    pub fn find(&self, a: Vec2, b: Vec2, by: f32, out: &mut Vec<usize>) {
        let first = out.len();
        out.extend(self.anywhere.iter().map(|i| *i as usize));
        if !self.ids.is_empty() {
            let buckets = self.begins.len() - 1;
            match cells(a.min(b) - by, a.max(b) + by, buckets as f32) {
                Some(all) => all.for_each(|c| {
                    let k = bucket(c, buckets);
                    let some = self.begins[k] as usize..self.begins[k + 1] as usize;
                    out.extend(self.ids[some].iter().map(|i| *i as usize));
                }),
                None => out.extend(self.ids.iter().map(|i| *i as usize)),
            }
        }
        out[first..].sort_unstable();
        out.dedup();
    }
}
/// The cells of a box. None if they are more than `most`.
fn cells(low: Vec2, high: Vec2, most: f32) -> Option<impl Iterator<Item = IVec2>> {
    let (from, to) = ((low / CELL).floor(), (high / CELL).floor());
    let size = to - from + 1.;
    (size.x * size.y <= most).then(|| {
        let (from, to) = (from.as_ivec2(), to.as_ivec2());
        (from.y..=to.y).flat_map(move |y| (from.x..=to.x).map(move |x| IVec2::new(x, y)))
    })
}
fn bucket(cell: IVec2, buckets: usize) -> usize {
    let h = (cell.x as u32).wrapping_mul(0x9e37_79b1) ^ (cell.y as u32).wrapping_mul(0x85eb_ca77);
    (h ^ h >> 15) as usize & (buckets - 1)
}

/// The wards of one moment, in the order of the effects.
pub(super) struct Wards {
    all: Vec<Effect>,
    near: Near,
}
impl Wards {
    pub fn of(effects: &[Effect]) -> Self {
        let wards = effects.iter().filter(|w| matches!(w.kind, Ward(_)));
        let all: Vec<_> = wards.copied().collect();
        let mut near = Near::default();
        if !all.is_empty() {
            let wide = |(i, w): (usize, &Effect)| (i, w.a - w.radius(), w.a + w.radius());
            near.fill(all.iter().enumerate().map(wide));
        }
        Self { all, near }
    }
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
    /// Those that can touch a line or something `by` wide round it, and maybe more.
    pub fn along(&self, a: Vec2, b: Vec2, by: f32) -> impl Iterator<Item = &Effect> {
        let mut ids = vec![];
        if !self.is_empty() {
            self.near.find(a, b, by + 0.1, &mut ids);
        }
        ids.into_iter().map(|i| &self.all[i])
    }
}

/// Whom each lasting effect already met, by its mark.
#[derive(Default)]
pub(super) struct Met {
    last: u32,
    by: BTreeMap<u32, Vec<u32>>,
}
impl Met {
    /// Whether this effect meets this body for the first time. It gets its mark at the first one.
    pub fn first(&mut self, mark: &mut u32, id: usize) -> bool {
        if *mark == 0 {
            self.last += 1;
            *mark = self.last;
        }
        let all = self.by.entry(*mark).or_default();
        match all.binary_search(&(id as u32)) {
            Ok(_) => false,
            Err(at) => {
                all.insert(at, id as u32);
                true
            }
        }
    }
    /// Somebody else gets this number.
    pub fn forget(&mut self, id: usize) {
        for all in self.by.values_mut() {
            all.retain(|i| *i != id as u32);
        }
    }
    /// Forget the effects that are over.
    pub fn tidy(&mut self, effects: &[Effect]) {
        if !self.by.is_empty() {
            let last: BTreeSet<_> = effects.iter().map(|v| v.mark).collect();
            self.by.retain(|mark, _| last.contains(mark));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;

    /// Compared with a look at everything, in a small and in a wide land.
    #[test]
    fn nothing_near_is_forgotten() {
        let dice = |k: u32| crate::draw::rand(k as usize);
        for (count, wide) in [(1, 5.), (40, 9.), (900, 60.), (900, 700.)] {
            let things: Vec<_> = (0..count)
                .map(|i| {
                    let at = vec2(dice(i * 5) - 0.5, dice(i * 5 + 1) - 0.5) * wide;
                    // One in fifty is as large as a house.
                    let half = dice(i * 5 + 2) * if i % 50 == 7 { 40. } else { 1.2 };
                    (i as usize, at - half, at + half)
                })
                .collect();
            let mut near = Near::default();
            // A second time over the first.
            near.fill(things.iter().take(3).copied());
            near.fill(things.iter().copied());
            let mut most = 0;
            for k in 0..300 {
                let from = vec2(dice(k * 7 + 1) - 0.5, dice(k * 7 + 2) - 0.5) * wide * 1.2;
                let to = from + (vec2(dice(k * 7 + 3), dice(k * 7 + 4)) - 0.5) * 20.;
                let by = dice(k * 7 + 5) * 3.;
                let mut found = vec![];
                near.find(from, to, by, &mut found);
                assert!(found.is_sorted_by(|a, b| a < b));
                let (low, high) = (from.min(to) - by, from.max(to) + by);
                for &(id, l, h) in &things {
                    let touches = l.cmple(high).all() && h.cmpge(low).all();
                    assert!(!touches || found.contains(&id), "{count} {wide} {k} {id}");
                }
                most = most.max(found.len());
            }
            assert!(wide < 700. || most < 60, "{most}");
            near.stray(0);
            let mut found = vec![];
            near.find(Vec2::splat(9e3), Vec2::splat(9e3), 1., &mut found);
            assert!(found.contains(&0));
        }
    }
}
