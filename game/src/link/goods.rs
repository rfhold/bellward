//! What lies on the ground of a saved world. The goods of the balance come back to their places,
//! and what somebody dropped goes after a while, so that the ground never fills up.
use crate::sim::items::ItemIndex;
use crate::sim::{
    Server,
    balance::Good,
    items::{ITEMS, Loose},
    start,
};
use std::collections::{BTreeMap, HashMap};

/// Seconds until something that was dropped is gone, and until a log or a stone is.
pub(super) const VANISH: u32 = 300;
pub(super) const DECAY: u32 = 120;
/// So many dropped things lie in the whole world, and so many logs and stones. The oldest go first.
const THINGS: usize = 4000;
const CHUNKS: usize = 4000;

/// How long things have been as they are, in seconds.
#[derive(Clone, Debug, Default)]
pub struct Ages {
    /// Since one of the goods was last missing or came back, by item.
    pub empty: BTreeMap<String, u32>,
    /// Of what lies there. Things on the ground never move, so a place names one. 0 belongs to
    /// the world and stays until somebody takes it.
    pub(super) lying: HashMap<Key, u32>,
}
type Key = (ItemIndex, [u32; 3]);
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
        let mut ages: Vec<_> = (play.items.iter().map(|l| self.ages.of(l)))
            .filter(|a| *a > 0)
            .collect();
        if ages.len() > THINGS {
            ages.sort_unstable();
            let mut more = ages.len() - THINGS;
            let oldest = ages[THINGS];
            play.items.retain(|l| {
                let goes = more > 0 && self.ages.of(l) >= oldest;
                more -= usize::from(goes);
                !goes
            });
        }
        let drops = &mut play.land.drops;
        drops.retain_mut(|d| {
            d.age = d.age.saturating_add(1);
            d.age < DECAY
        });
        // They lie in the order in which they fell.
        let excess = drops.len().saturating_sub(CHUNKS);
        drops.drain(..excess);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Part, WORLD, foot, items};
    use glam::{Vec2, vec2};
    use std::time::Instant;

    fn crowd() -> Vec<Part> {
        let places = [vec2(-120., -2.), vec2(37.4, -5.6), vec2(-88., 46.)];
        (0..12)
            .map(|i| Part {
                name: format!("P{i}"),
                at: places[i % 3] + Vec2::from_angle(i as f32) * 3.,
                dir: Vec2::X,
                human: i % 6,
                kit: vec!["I01"],
                runes: 100,
                skills: Default::default(),
            })
            .collect()
    }
    /// So many logs and stones, and so many leaves, in heaps all over the world.
    fn litter(s: &mut Server, chunks: usize, things: usize) {
        let (actors, play) = s.field();
        let actors = actors.to_vec();
        let leaf = items::index("Z04").unwrap();
        for i in 0..chunks + things {
            let heap = Vec2::from_angle((i % 60) as f32 * 2.4) * (9. * ((i % 60) as f32).sqrt());
            let at = heap + Vec2::from_angle(i as f32) * (0.05 * i as f32 % 5.);
            let at = foot::nearest(at.clamp(WORLD.low, WORLD.high), |_| true).unwrap();
            if i < chunks {
                play.land.lay(i % 3 > 0, at.0, at.1);
            } else {
                play.lay(items::Thing::new(leaf), at.0, at.1, &actors);
            }
        }
    }

    /// So many seconds of the ground, without anybody playing.
    fn wait(s: &mut Server, goods: &mut Goods, seconds: u32) {
        assert!(s.snapshot().tick.is_multiple_of(60));
        for _ in 0..seconds {
            goods.tick(s);
        }
    }
    /// Things of the world, dropped things, logs and stones.
    fn lies(s: &Server, goods: &Goods) -> [usize; 3] {
        let play = s.snapshot().play.as_ref().unwrap();
        let own = play.items.iter().filter(|l| goods.ages.of(l) == 0).count();
        [own, play.items.len() - own, play.land.drops.len()]
    }
    fn settled() -> (Server, Goods, usize) {
        let s = Server::river(&crowd());
        let mut goods = Goods::default();
        let play = s.snapshot().play.as_ref().unwrap();
        for l in &play.items {
            goods.ages.put(l, 0);
        }
        let own = play.items.len();
        assert!(own > 0);
        (s, goods, own)
    }

    #[test]
    fn what_was_dropped_vanishes_and_the_goods_of_the_world_stay() {
        let (mut s, mut goods, own) = settled();
        litter(&mut s, 30, 20);
        wait(&mut s, &mut goods, DECAY - 1);
        assert_eq!(lies(&s, &goods), [own, 20, 30]);
        wait(&mut s, &mut goods, 1);
        assert_eq!(lies(&s, &goods), [own, 20, 0]);
        wait(&mut s, &mut goods, VANISH - DECAY - 1);
        assert_eq!(lies(&s, &goods), [own, 20, 0]);
        wait(&mut s, &mut goods, 1);
        assert_eq!(lies(&s, &goods), [own, 0, 0]);
    }

    #[test]
    fn of_too_much_on_the_ground_the_oldest_goes_first() {
        let (mut s, mut goods, own) = settled();
        litter(&mut s, 10, 10);
        wait(&mut s, &mut goods, 5);
        let old: Vec<_> = (s.snapshot().play.as_ref().unwrap().items.iter())
            .filter(|l| goods.ages.of(l) > 0)
            .map(key)
            .collect();
        assert_eq!(old.len(), 10);
        let (_, play) = s.field();
        for i in 0..THINGS {
            let mut l = play.items[0].clone();
            l.at += Vec2::splat(1. + i as f32 * 0.01);
            play.items.push(l);
        }
        for _ in 0..CHUNKS {
            play.land.lay(true, vec2(30., -5.), 0.);
        }
        wait(&mut s, &mut goods, 1);
        assert_eq!(lies(&s, &goods), [own, THINGS, CHUNKS]);
        let play = s.snapshot().play.as_ref().unwrap();
        assert!(!play.items.iter().any(|l| old.contains(&key(l))));
        assert!(play.land.drops.iter().all(|d| d.age == 1));
    }

    #[test]
    fn loaded_goods_can_be_found_removed_and_replaced() {
        use crate::{link::moment::Moment, sim::play::Find};
        let (s, goods, _) = settled();
        let saved = Moment::of(s.snapshot(), &goods.ages, &Default::default());
        let (mut s, ages, _, _) = saved.wake(crowd(), 12);
        let (_, play) = s.field();
        let l = play.items[0].clone();
        assert_eq!(ages.of(&l), 0);
        assert_eq!(play.reachable(l.at, l.lift), Some(Find::Item(0)));
        play.items.clear();
        assert_eq!(play.reachable(l.at, l.lift), None);
        play.items.push(l.clone());
        assert_eq!(play.reachable(l.at, l.lift), Some(Find::Item(0)));
    }

    #[test]
    #[ignore = "a measurement"]
    fn a_thousand_searches_on_full_ground() {
        use std::hint::black_box;
        let (mut s, _, _) = settled();
        litter(&mut s, CHUNKS, THINGS);
        let (_, play) = s.field();
        let points: Vec<_> = play
            .items
            .iter()
            .rev()
            .step_by(4)
            .take(1000)
            .map(|l| (l.at, l.lift))
            .collect();
        assert_eq!(points.len(), 1000);
        play.items.shrink_to_fit();
        let start = Instant::now();
        let picture = play.items.picture();
        let _ = play.reachable(points[0].0, points[0].1);
        println!("Build both indexes and picture: {:?}", start.elapsed());
        let visible = |at| {
            picture
                .nearby(at, crate::bots::PICTURE.max_element())
                .filter(|&(_, p, _)| crate::bots::shown(at, p))
                .count()
        };
        let spread = (0..1000)
            .map(|i| {
                let unit = vec2((i % 40) as f32 / 40., (i / 40) as f32 / 25.);
                (WORLD.low + unit * (WORLD.high - WORLD.low), 0.)
            })
            .collect();
        for (name, points) in [("at heaps", points), ("across the map", spread)] {
            let start = Instant::now();
            for &(at, lift) in &points {
                black_box(play.reachable(at, lift));
            }
            println!("{name}, 1000 pickup searches: {:?}", start.elapsed());
            let start = Instant::now();
            let counts: Vec<_> = points.iter().map(|&(at, _)| visible(at)).collect();
            println!("{name}, 1000 picture searches: {:?}", start.elapsed());
            let start = Instant::now();
            let scan: Vec<_> = points
                .iter()
                .map(|&(at, _)| {
                    play.items
                        .iter()
                        .filter(|l| crate::bots::shown(at, l.at))
                        .count()
                })
                .collect();
            println!("{name}, 1000 picture scans: {:?}", start.elapsed());
            assert_eq!(counts, scan);
        }
    }

    #[test]
    #[ignore = "a measurement"]
    fn what_a_littered_world_costs() {
        for (chunks, things) in [(0, 0), (500, 150), (3150, 840)] {
            let mut s = Server::river(&crowd());
            litter(&mut s, chunks, things);
            for _ in 0..600 {
                s.play_step([]);
            }
            let (mut tick, mut between) = (vec![], vec![]);
            for _ in 0..300 {
                let old = s.snapshot().clone();
                let start = Instant::now();
                s.play_step([]);
                tick.push(start.elapsed().as_secs_f64() * 1000.);
                let start = Instant::now();
                std::hint::black_box(s.snapshot().since(&old, 0.5));
                between.push(start.elapsed().as_secs_f64() * 1000.);
            }
            for (name, v) in [("tick", &mut tick), ("between", &mut between)] {
                v.sort_by(f64::total_cmp);
                let (half, most) = (v[v.len() / 2], v[v.len() - 1]);
                println!(
                    "{chunks} and {things}, {name}: median {half:.3} ms, longest {most:.3} ms"
                );
            }
        }
    }
}
