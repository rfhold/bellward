//! Pieces of the world that stay on the graphics card: trees, turf with its plants, cliffs, docks and
//! the pond. A renderer that sets `Kept::on` gets each piece once and then only hears which of them
//! are in sight and how they sway. Without it everything goes into `Frame::solid` as ever.
use crate::{
    draw::*,
    sim::{Snapshot, stay},
    world::ground::{Sprig, World},
};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, vec2, vec3};

/// A corner and how it follows the wind. Trees: the way it rises in a gust, and how far it leans with
/// the piece. Plants: the root, `PLANT` in the second place, and their share of the wind.
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
#[repr(C)]
pub struct Rooted {
    pub corner: Vertex,
    pub bend: [f32; 4],
}
const PLANT: f32 = 1e6;

#[derive(Default)]
pub struct Kept {
    pub on: bool,
    /// Pieces that the renderer does not have yet.
    pub fresh: Vec<(u64, Vec<Rooted>)>,
    /// What this picture shows, with the sway of the whole piece: east, gust, south.
    pub shown: Vec<(u64, Vec3)>,
    pub gone: Vec<u64>,
    /// Everything sent before is out of date.
    pub reset: bool,
    /// Where people stand, who push plants aside. The last number is 1 for each of them.
    pub people: [[f32; 4]; 8],
    last: u64,
}
impl Kept {
    pub(crate) fn send(&mut self, corners: Vec<Rooted>) -> u64 {
        self.last += 1;
        self.fresh.push((self.last, corners));
        self.last
    }
    pub(crate) fn drop(&mut self, id: Option<u64>) {
        self.gone.extend(id);
    }
}

/// Ground, stones and plants that are built together.
pub(crate) struct Patch {
    pub still: Vec<Vertex>,
    pub plants: Vec<Sprig>,
    low: Vec2,
    high: Vec2,
    /// The piece on the graphics card, and the plants left out of it.
    pub sent: Option<(u64, Vec<usize>)>,
}
impl Patch {
    pub(crate) fn new(still: Vec<Vertex>, plants: Vec<Sprig>) -> Self {
        let far = |s: &Sprig| Vec2::splat(s.reach + 0.3);
        Self {
            low: plants
                .iter()
                .map(|s| s.at - far(s))
                .fold(Vec2::INFINITY, Vec2::min),
            high: plants
                .iter()
                .map(|s| s.at + far(s))
                .fold(Vec2::NEG_INFINITY, Vec2::max),
            still,
            plants,
            sent: None,
        }
    }
}
/// Eight by eight metres of ground.
pub(crate) struct Tile {
    patch: Patch,
    water: Vec<Vertex>,
}
const TILE: i32 = 8;

impl Frame {
    pub(crate) fn patch(&mut self, state: &Snapshot, p: &mut Patch) {
        let play = state.play.as_ref();
        let calm = state.effects.is_empty() && state.lulls.is_empty();
        if !self.kept.on
            || !calm
                && p.plants
                    .iter()
                    .any(|s| s.wind > 0. && crate::world::ground::wind(state, s).length() > 0.004)
        {
            self.solid.extend_from_slice(&p.still);
            self.grow(state, &p.plants);
            return;
        }
        let near: Vec<Vec2> = play
            .iter()
            .flat_map(|play| &play.items)
            .map(|l| l.at)
            .filter(|at| at.cmpge(p.low).all() && at.cmple(p.high).all())
            .collect();
        let hidden: Vec<usize> = if near.is_empty() {
            vec![]
        } else {
            (0..p.plants.len())
                .filter(|&i| near.iter().any(|at| p.plants[i].under(*at)))
                .collect()
        };
        if p.sent.as_ref().is_none_or(|(_, old)| *old != hidden) {
            self.kept.drop(p.sent.take().map(|s| s.0));
            let still = p.still.iter().map(|v| Rooted {
                corner: *v,
                bend: [0.; 4],
            });
            let plants = p.plants.iter().enumerate();
            let plants = plants
                .filter(|(i, _)| hidden.binary_search(i).is_err())
                .flat_map(|(_, s)| {
                    s.solid.iter().map(|v| Rooted {
                        corner: *v,
                        bend: if v.ink[2] == 146. {
                            [s.at.x, PLANT, s.at.y, s.wind]
                        } else {
                            [0.; 4]
                        },
                    })
                });
            let id = self.kept.send(still.chain(plants).collect());
            p.sent = Some((id, hidden));
        }
        self.kept
            .shown
            .push((p.sent.as_ref().unwrap().0, Vec3::ZERO));
    }
    fn tile(&mut self, id: (i32, i32)) -> Tile {
        let (mut still, mut water, mut plants) = (vec![], vec![], vec![]);
        for z in 0..TILE {
            for x in 0..TILE {
                let plot = self.plot(vec2((id.0 * TILE + x) as f32, (id.1 * TILE + z) as f32));
                still.extend(plot.still);
                water.extend(plot.water);
                plants.extend(plot.plants);
            }
        }
        Tile {
            patch: Patch::new(still, plants),
            water,
        }
    }
    /// The ground of the open world in tiles, for a renderer that keeps them.
    pub(crate) fn tiles(&mut self, state: &Snapshot) {
        let cam = self.cam;
        let (right, forward) = (flat(cam.right), flat(cam.eye).normalize());
        let half = cam.width * 0.5;
        let deep = half / (cam.ratio * cam.eye.y);
        let size = TILE as f32;
        let round = size * 0.71;
        let far = ((half.hypot(deep) + round + size) / size).ceil() as i32;
        let here = (cam.center / size).floor().as_ivec2();
        let mut tiles = std::mem::take(&mut self.world.tiles);
        let mut ahead = None;
        for x in here.x - far..=here.x + far {
            for z in here.y - far..=here.y + far {
                let d = (vec2(x as f32, z as f32) + 0.5) * size - cam.center;
                // The bed of the river lies low, so more of it shows at the top of the screen.
                let out = (d.dot(right).abs() - half - 0.5)
                    .max(d.dot(forward) - deep - 0.5)
                    .max(-d.dot(forward) - deep - 3.2)
                    - round;
                if out > 0. {
                    // One tile a frame is laid before it comes into sight.
                    if out < size * 0.8 && !tiles.contains_key(&(x, z)) {
                        ahead = Some((x, z));
                    }
                    continue;
                }
                let mut tile = tiles.remove(&(x, z)).unwrap_or_else(|| self.tile((x, z)));
                self.fx.extend_from_slice(&tile.water);
                self.patch(state, &mut tile.patch);
                tiles.insert((x, z), tile);
            }
        }
        if let Some(id) = ahead {
            let tile = self.tile(id);
            tiles.insert(id, tile);
        }
        if tiles.len() > 400 {
            let kept = &mut self.kept;
            tiles.retain(|id, tile| {
                let at = (vec2(id.0 as f32, id.1 as f32) + 0.5) * size;
                let stays = at.distance_squared(cam.center) < 4900.;
                if !stays {
                    kept.drop(tile.patch.sent.take().map(|s| s.0));
                }
                stays
            });
        }
        self.world.tiles = tiles;
    }
    /// Forgets the world, here and in the renderer.
    pub(crate) fn renew(&mut self, wide: bool) {
        self.world = World {
            wide,
            ..Default::default()
        };
        self.kept.fresh.clear();
        self.kept.gone.clear();
        self.kept.reset = true;
    }
    pub(crate) fn keep_people(&mut self, state: &Snapshot) {
        self.kept.shown.clear();
        let people = state.play.iter().flat_map(|p| &p.fighters);
        let mut places: Vec<_> = (people.zip(&state.actors))
            .filter(|(f, a)| !stay::empty(a, f))
            .map(|(_, a)| a.at)
            .collect();
        // Plants have room for a few only: those nearest to the middle of the picture.
        let middle = self.cam.center;
        places.sort_by(|a, b| (a.distance_squared(middle)).total_cmp(&b.distance_squared(middle)));
        self.kept.people = std::array::from_fn(|i| {
            (places.get(i)).map_or([0.; 4], |at| vec3(at.x, 0., at.y).extend(1.).to_array())
        });
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Frame, LIVE,
        sim::{Pad, Server},
    };
    use glam::vec2;

    #[test]
    fn a_still_world_is_sent_once() {
        let mut s = Server::world();
        s.stage().0[0].at = vec2(9., -1.);
        let mut f = Frame::default();
        f.kept.on = true;
        f.cam.zoom = 0.79;
        let mut last = 0;
        for k in 0..60 {
            let old = s.snapshot().clone();
            s.play_step([Pad::default()]);
            let new = s.snapshot();
            let shown = new.since(&old, 0.016 * k as f32).unwrap();
            f.cam.update(LIVE, &shown);
            f.paint(&shown);
            last = f.kept.fresh.len();
            f.kept.fresh.clear();
            assert!(!f.kept.shown.is_empty() && f.kept.gone.is_empty());
        }
        assert_eq!(last, 0);
        assert!(f.solid.len() < 40_000, "{}", f.solid.len());
    }

    /// Spells, fire, axes and dropped things: whatever is not kept has to be sent.
    #[test]
    fn nothing_goes_missing_in_a_fight() {
        use crate::sim::{Body, Pad, Spell, play::Action};
        use std::collections::HashMap;
        let mut s = Server::world();
        s.endless(0, true);
        let wood = s
            .snapshot()
            .actors
            .iter()
            .position(|a| a.kind == Body::Post && a.at.distance(vec2(-120., 78.)) < 12.);
        let wood = wood.unwrap();
        let at = s.snapshot().actors[wood].at;
        s.stage().0[0].at = at + vec2(0., 2.2);
        let (mut on, mut off) = (Frame::default(), Frame::default());
        on.kept.on = true;
        let mut card: HashMap<u64, usize> = HashMap::new();
        let mut sent = 0;
        let spells = [
            Spell::Fire,
            Spell::Gust,
            Spell::Nova,
            Spell::Vortex,
            Spell::Burst,
        ];
        for tick in 0..1500u32 {
            let spell = spells[(tick / 90) as usize % spells.len()];
            let pad = Pad {
                aim: at,
                ground: at,
                action: (tick % 90 < 60).then_some(Action::Cast(spell)),
                ..Pad::default()
            };
            s.play_step([pad, Pad::default()]);
            if tick == 700 {
                s.stage().0[wood].hp = 0.;
            }
            if tick % 7 != 0 {
                continue;
            }
            for f in [&mut on, &mut off] {
                f.cam.zoom = 0.79;
                f.cam.update(LIVE, s.snapshot());
                f.paint(s.snapshot());
            }
            assert!(!std::mem::take(&mut on.kept.reset) || tick < 7);
            for (id, corners) in on.kept.fresh.drain(..) {
                sent += u32::from(tick > 100);
                card.insert(id, corners.len());
            }
            for id in on.kept.gone.drain(..) {
                assert!(card.remove(&id).is_some());
            }
            let kept: usize = on.kept.shown.iter().map(|(id, _)| card[id]).sum();
            assert!(kept + on.solid.len() >= off.solid.len(), "tick {tick}");
        }
        println!("sent after the start: {sent}");
        assert!(sent < 400, "{sent}");
    }
}
