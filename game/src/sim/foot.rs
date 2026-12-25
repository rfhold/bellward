//! Where one gets on foot from the start: dry ground, bridges, docks and the ground floors. A grave
//! and a newcomer need such a place, or nobody could walk away from it.
use super::{WORLD, land::depth_at, solid::GIRTH, start::START};
use glam::{IVec2, Vec2};
use std::{collections::VecDeque, sync::LazyLock};

/// Metres from one looked at place to the next.
const PACE: f32 = 0.5;
/// Upper storeys are higher, the backs of bridges lower.
const HIGH: f32 = 1.6;
/// Deeper water is swum.
const WADE: f32 = 0.5;

struct Foot {
    size: IVec2,
    open: Vec<bool>,
}
impl Foot {
    fn index(&self, p: Vec2) -> Option<usize> {
        let at = ((p - WORLD.low) / PACE).floor().as_ivec2();
        let inside = at.cmpge(IVec2::ZERO).all() && at.cmplt(self.size).all();
        inside.then(|| (at.y * self.size.x + at.x) as usize)
    }
}
static FOOT: LazyLock<Foot> = LazyLock::new(|| {
    let size = ((WORLD.high - WORLD.low) / PACE).ceil().as_ivec2();
    let mut foot = Foot {
        size,
        open: vec![false; (size.x * size.y) as usize],
    };
    let mut next = VecDeque::from([(START, WORLD.stand(START, 0.))]);
    while let Some((from, lift)) = next.pop_front() {
        for way in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
            let cell = ((from - WORLD.low) / PACE).floor() + way;
            let middle = WORLD.low + (cell + 0.5) * PACE;
            let Some(i) = foot.index(middle).filter(|i| !foot.open[*i]) else {
                continue;
            };
            let mut to = middle;
            if !WORLD.room(to, WORLD.stand(to, lift)) || !WORLD.clear(from, to, lift) {
                // Beside a wall or in a narrow door there is room only off the middle.
                to = WORLD.slide(from, middle, lift).0;
                if foot.index(to) != Some(i) {
                    continue;
                }
            }
            let ground = WORLD.stand(to, lift);
            let falls = lift - ground > 0.7;
            if falls || ground > HIGH || depth_at(to, ground) > WADE || !WORLD.room(to, ground) {
                continue;
            }
            foot.open[i] = true;
            next.push_back((to, ground));
        }
    }
    foot
});

/// Work this out before anybody plays: it takes longer than a tick.
pub(super) fn prepare() {
    LazyLock::force(&FOOT);
}
/// Can one walk here from the start?
pub fn walkable(p: Vec2) -> bool {
    FOOT.index(p).is_some_and(|i| FOOT.open[i])
}
/// Places around one, the nearest first, as far as the world is wide.
pub(crate) fn around(at: Vec2) -> impl Iterator<Item = Vec2> {
    (0..400_000).map(move |i| at + Vec2::from_angle(i as f32 * 2.4) * (0.2 * (i as f32).sqrt()))
}
/// The nearest dry place to stand on foot level that `free` allows, with its height.
pub fn nearest(at: Vec2, free: impl Fn(Vec2) -> bool) -> Option<(Vec2, f32)> {
    let at = at.clamp(WORLD.low + GIRTH, WORLD.high - GIRTH);
    around(at).filter(|p| walkable(*p)).find_map(|p| {
        let lift = WORLD.stand(p, 0.);
        (depth_at(p, lift) == 0. && WORLD.room(p, lift) && free(p)).then_some((p, lift))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{build::TOWN, terrain::TERRAIN};

    #[test]
    fn every_house_and_bank_is_reached_and_nothing_else() {
        let began = std::time::Instant::now();
        prepare();
        let all = FOOT.open.iter().filter(|o| **o).count();
        println!("{all} places in {:.0?}", began.elapsed());
        for d in &TERRAIN.decks {
            assert!(walkable(d.a.lerp(d.b, 0.5)), "{d:?}");
        }
        for t in TOWN.iter().filter(|t| t.is_building()) {
            let (at, _) = nearest(t.middle(), |_| true).unwrap();
            assert!(at.distance(t.middle()) < 12., "{}", t.label);
            if t.site.plan.storeys[0].rooms.len() > 3 {
                let (at, _) = nearest(t.middle(), |p| t.inside(p, 0)).unwrap();
                println!("{} {:.1}", t.label, at.distance(t.middle()));
            }
        }
        // Nor on a cliff and in deep water.
        for c in &TERRAIN.cliffs {
            let middle = c.rim.iter().sum::<Vec2>() / c.rim.len() as f32;
            assert!(!walkable(middle.max(WORLD.low + 1.)));
        }
        assert!(TERRAIN.boats.iter().all(|b| !walkable(b.at)));
    }
}
