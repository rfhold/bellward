//! The island in the sky where new characters wake. It lies in a corner of the map that no land and no sea
//! reaches. `assets/land/isle.txt` has its outlines. Beside them there is nothing to stand on.
use super::{curve, to_rim, to_segment};
use glam::Vec2;

/// Half the width of what joins stepping stones.
pub const ROOT: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Planks,
    Root,
    Chain,
    Stones,
}
/// A way from one piece to the next.
#[derive(Clone, Debug)]
pub struct Bridge {
    pub way: Way,
    pub half: f32,
    pub line: Vec<Vec2>,
}
#[derive(Clone, Debug)]
pub struct Piece {
    pub name: String,
    pub rim: Vec<Vec2>,
    pub middle: Vec2,
}
#[derive(Clone, Debug)]
pub struct Isle {
    /// The part of the map that is sky.
    pub low: Vec2,
    pub high: Vec2,
    pub pieces: Vec<Piece>,
    pub bridges: Vec<Bridge>,
    /// Places that have a name.
    pub spots: Vec<(String, Vec2)>,
    /// A thing to work at, by the slug of `sim::stations`, with its place and turn in degrees.
    pub stations: Vec<(String, Vec2, f32)>,
    /// Half the width of a brook, and its line to the edge.
    pub waters: Vec<(f32, Vec<Vec2>)>,
    /// Loose rocks that nobody can reach: place, height and size.
    pub lumps: Vec<(Vec2, f32, f32)>,
}
/// A brook winds softly.
pub(super) fn flows(points: &[Vec2]) -> Vec<Vec2> {
    let get = |i: i32| points[i.clamp(0, points.len() as i32 - 1) as usize];
    let parts = (0..points.len() as i32 - 1).flat_map(|i| {
        let [a, b, c, d] = [-1, 0, 1, 2].map(|k| get(i + k));
        (0..8).map(move |k| {
            let t = k as f32 / 8.;
            let two = 2. * a - 5. * b + 4. * c - d;
            let three = 3. * b - a - 3. * c + d;
            (2. * b + (c - a) * t + two * t * t + three * t * t * t) / 2.
        })
    });
    parts.chain(points.last().copied()).collect()
}
impl Isle {
    pub(super) fn new(low: Vec2, high: Vec2) -> Self {
        Self {
            low,
            high,
            pieces: vec![],
            bridges: vec![],
            spots: vec![],
            stations: vec![],
            waters: vec![],
            lumps: vec![],
        }
    }
    pub(super) fn piece(&mut self, name: &str, points: &[Vec2]) {
        let middle = points.iter().sum::<Vec2>() / points.len() as f32;
        self.pieces.push(Piece {
            name: name.into(),
            rim: points.to_vec(),
            middle,
        });
    }
    pub(super) fn bridge(&mut self, way: &str, half: f32, points: &[Vec2]) -> Option<()> {
        let way = match way {
            "planks" => Way::Planks,
            "root" => Way::Root,
            "chain" => Way::Chain,
            "stones" => Way::Stones,
            _ => return None,
        };
        let line = if way == Way::Stones {
            points.to_vec()
        } else {
            curve(points, false)
        };
        self.bridges.push(Bridge { way, half, line });
        Some(())
    }
    pub fn holds(&self, p: Vec2) -> bool {
        p.cmpge(self.low).all() && p.cmple(self.high).all()
    }
    /// Metres past the edge, less than zero on firm ground.
    pub fn edge(&self, p: Vec2) -> f32 {
        let pieces = self.pieces.iter().map(|i| -to_rim(&i.rim, p));
        let ways = self.bridges.iter().map(|b| match b.way {
            Way::Stones => {
                // The root between the stones holds as well, but it is narrow.
                let far = b.line.iter().map(|q| q.distance(p) - b.half);
                let root = (b.line.windows(2)).map(|w| to_segment(p, w[0], w[1]).0 - ROOT);
                far.chain(root).fold(f32::MAX, f32::min)
            }
            _ => {
                let far = b.line.windows(2).map(|w| to_segment(p, w[0], w[1]).0);
                far.fold(f32::MAX, f32::min) - b.half
            }
        });
        pieces.chain(ways).fold(f32::MAX, f32::min)
    }
    pub fn middle(&self) -> Vec2 {
        self.at("bell").unwrap_or((self.low + self.high) * 0.5)
    }
    /// A place on the island, or the middle of a piece.
    fn at(&self, name: &str) -> Option<Vec2> {
        let spot = self.spots.iter().find(|s| s.0 == name).map(|s| s.1);
        spot.or_else(|| Some(self.pieces.iter().find(|p| p.name == name)?.middle))
    }
}
impl super::Terrain {
    /// Is this place in the sky, on the island or beside it?
    pub fn sky(&self, p: Vec2) -> bool {
        self.isle.as_ref().is_some_and(|i| i.holds(p))
    }
    /// Nothing is under the feet here.
    pub fn void(&self, p: Vec2) -> bool {
        self.sky(p) && self.shore(p) > 0.
    }
    /// Where a piece or a place of the island is.
    pub fn piece(&self, name: &str) -> Option<Vec2> {
        self.isle.as_ref()?.at(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sim::foot, terrain::TERRAIN};
    use glam::vec2;

    #[test]
    fn one_can_walk_to_every_piece_and_nobody_gets_there_from_the_world() {
        let isle = TERRAIN.isle.as_ref().unwrap();
        for name in ["wake", "garden", "works", "ring", "runes", "tower", "rest"] {
            assert!(foot::walkable(TERRAIN.piece(name).unwrap()), "{name}");
        }
        let rim = isle.pieces.iter().flat_map(|p| &p.rim);
        for p in rim {
            // Further than anybody sees, shoots or hears.
            let coast = -to_rim(&TERRAIN.coast, *p);
            assert!(coast > 64., "{p} lies {coast} m from the coast");
            let wall = (*p - isle.low).min(isle.high - *p).min_element();
            assert!(wall > 15., "{p} is too near the end of the sky");
        }
        for x in 0..80 {
            for z in 0..100 {
                let p = isle.low + vec2(x as f32, z as f32);
                assert!(!TERRAIN.void(p) || TERRAIN.shore(p) < 0.6 || !foot::walkable(p));
            }
        }
    }
}
