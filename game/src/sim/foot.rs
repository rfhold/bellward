//! Where one gets on foot from the start: dry ground, bridges, docks and the floors of the houses.
//! A grave and a newcomer need such a place on foot level, or nobody could walk away from it. What
//! lies in a house needs one on its own floor.
use super::{
    WORLD,
    land::depth_at,
    solid::{self, GIRTH},
    start::START,
};
use crate::{build::STOREY, terrain::TERRAIN};
use glam::{IVec2, Vec2};
use std::{collections::VecDeque, sync::LazyLock};

/// Metres from one looked at place to the next.
const PACE: f32 = 0.5;
/// Upper storeys are higher, the backs of bridges lower.
const HIGH: f32 = 1.6;
/// Deeper water is swum.
const WADE: f32 = 0.5;
/// Nobody climbs back up a higher step.
const FALL: f32 = 0.7;

/// The floor a height belongs to: 0 for foot level.
pub(crate) fn storey(lift: f32) -> usize {
    if lift < crate::terrain::cave::FLOOR - 1.2 {
        9
    } else if lift < -1.5 {
        8
    } else {
        ((lift - HIGH) / STOREY).ceil().clamp(0., 7.) as usize
    }
}

/// The same where a hill may carry the ground itself higher than a storey.
pub(crate) fn storey_at(p: Vec2, lift: f32) -> usize {
    storey(solid::above(Some(&WORLD), p, lift))
}

struct Foot {
    size: IVec2,
    /// A bit for each storey.
    open: Vec<u16>,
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
        open: vec![0; (size.x * size.y) as usize],
    };
    // Foot level comes first, then what is above.
    let mut next = VecDeque::from([(START, WORLD.stand(START, 0.))]);
    // Nothing leads from there to the island in the sky.
    next.extend(TERRAIN.piece("wake").map(|p| (p, WORLD.stand(p, 0.))));
    let mut above = VecDeque::new();
    while let Some((from, lift)) = next.pop_front().or_else(|| above.pop_front()) {
        for way in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
            let cell = ((from - WORLD.low) / PACE).floor() + way;
            let middle = WORLD.low + (cell + 0.5) * PACE;
            let Some(i) = foot.index(middle) else {
                continue;
            };
            // From here nothing leads to another storey.
            if (-0.8..HIGH - FALL).contains(&solid::above(Some(&WORLD), from, lift))
                && foot.open[i] & 1 != 0
            {
                continue;
            }
            // With the whole body, for low things stand in the way too. Beside a wall or in a narrow
            // door there is room only off the middle.
            let to = WORLD.slide(from, middle, lift).0;
            if foot.index(to) != Some(i) {
                continue;
            }
            let ground = WORLD.stand(to, lift);
            let bit = 1 << storey_at(to, ground);
            if foot.open[i] & bit != 0
                || lift - ground > FALL
                || ground - lift > FALL
                || depth_at(to, ground) > WADE
                || TERRAIN.void(to)
                || !WORLD.room(to, ground)
            {
                continue;
            }
            foot.open[i] |= bit;
            if bit == 1 { &mut next } else { &mut above }.push_back((to, ground));
        }
    }
    foot
});

/// Work this out before anybody plays: it takes longer than a tick.
pub(crate) fn prepare() {
    LazyLock::force(&FOOT);
}
/// Can one walk here from the start, on foot level?
pub fn walkable(p: Vec2) -> bool {
    reached(p, 0)
}
/// The same for any storey of a house.
pub(crate) fn reached(p: Vec2, storey: usize) -> bool {
    FOOT.index(p)
        .is_some_and(|i| FOOT.open[i] & (1 << storey) != 0)
}
/// Places around one, the nearest first, as far as the world is wide.
pub(crate) fn around(at: Vec2) -> impl Iterator<Item = Vec2> {
    (0..400_000).map(move |i| at + Vec2::from_angle(i as f32 * 2.4) * (0.2 * (i as f32).sqrt()))
}
/// Nobody is set down at the very edge of the island in the sky.
fn firm(p: Vec2) -> bool {
    !TERRAIN.sky(p) || TERRAIN.shore(p) < -0.3
}
/// The nearest dry place to stand on foot level that `free` allows, with its height.
pub fn nearest(at: Vec2, free: impl Fn(Vec2) -> bool) -> Option<(Vec2, f32)> {
    dry(at, 0., free)
}

/// The nearest dry place so many metres round one that one can walk to, on this floor or on one below.
pub(crate) fn close(
    at: Vec2,
    lift: f32,
    most: f32,
    free: impl Fn(Vec2, f32) -> bool,
) -> Option<(Vec2, f32)> {
    let open = |p: Vec2| {
        let y = WORLD.stand(p, lift);
        (reached(p, storey_at(p, y))
            && depth_at(p, y) == 0.
            && WORLD.room(p, y)
            && firm(p)
            && free(p, y))
        .then_some((p, y))
    };
    // See `around` for how far so many places go.
    let many = (most / 0.2).powi(2) as usize;
    around(at).take(many).find_map(open)
}
/// The same above ground, or else the nearest dry place of the land, for a floor above the ground
/// farther away is another house. Below only the second.
pub(crate) fn near(at: Vec2, lift: f32, free: impl Fn(Vec2) -> bool) -> Option<(Vec2, f32)> {
    let there = if crate::terrain::cave::below(at, lift) {
        None
    } else {
        close(at, lift, 12., |p, _| free(p))
    };
    there.or_else(|| dry(at, lift, free))
}
pub(crate) fn dry(at: Vec2, lift: f32, free: impl Fn(Vec2) -> bool) -> Option<(Vec2, f32)> {
    let floor = if crate::terrain::cave::below(at, lift) {
        crate::terrain::cave::ground(at, lift + 0.5)
    } else {
        0.
    };
    let at = at.clamp(WORLD.low + GIRTH, WORLD.high - GIRTH);
    around(at)
        .filter(|p| reached(*p, storey(floor)))
        .find_map(|p| {
            let y = WORLD.stand(p, floor);
            (storey_at(p, y) == storey(floor)
                && depth_at(p, y) == 0.
                && WORLD.room(p, y)
                && firm(p)
                && free(p))
            .then_some((p, y))
        })
}

pub(super) fn landing(solid: &super::Solid, at: Vec2, lift: f32) -> (Vec2, f32) {
    let ground = solid.stand(at, lift);
    let good = depth_at(at, ground) == 0. && firm(at);
    if reached(at, storey_at(at, ground)) && good && solid.room(at, ground) {
        (at, ground)
    } else {
        dry(at, lift, |_| true).unwrap_or((at, ground))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::TOWN;

    #[test]
    fn every_house_and_bank_is_reached_and_nothing_else() {
        let began = std::time::Instant::now();
        prepare();
        for n in 0..=8 {
            let all = FOOT.open.iter().filter(|o| **o & (1 << n) != 0).count();
            println!("storey {n}: {all} places");
        }
        println!("{:.0?}", began.elapsed());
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
