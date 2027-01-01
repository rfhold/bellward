//! Pieces of the world that stay on the graphics card: trees, turf with its plants, cliffs, docks and
//! the pond. A renderer that sets `Kept::on` gets each piece once and then only hears which of them
//! are in sight and how they sway. Without it everything goes into `Frame::solid` as ever.
use crate::{
    draw::*,
    sim::{Snapshot, stay},
    spells::gale::{Settling, remember_winds, settling},
    world::breath,
    world::ground::{Sprig, World},
};
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, vec2, vec3};
use std::collections::HashMap;

/// A corner and how it follows the wind. Trees: the way it rises in a gust, and how far it leans with
/// the piece. Plants: the root, with `PLANT` on its height, and their share of the wind.
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
#[repr(C)]
pub struct Rooted {
    pub corner: Vertex,
    pub bend: [f32; 4],
}
/// Added to the height of the ground under the plant.
const PLANT: f32 = 131072.;
/// The order of a soft piece stands above this bit of its number.
const SOFT: u32 = 56;
/// So many orders there are.
pub const SOFTS: usize = 4;

/// The wind of spells over the whole picture, on a square grid. Plants read it on the graphics card.
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub struct Air {
    /// The first node: east and south.
    from: [f32; 2],
    /// Metres between two nodes.
    step: f32,
    /// 0: no wind anywhere.
    blows: f32,
    nodes: [[f32; 2]; Air::SIDE * Air::SIDE],
}
impl Default for Air {
    fn default() -> Self {
        Self::zeroed()
    }
}
impl Air {
    /// Repeated in `shader` and kept.wgsl of the renderer.
    pub const SIDE: usize = 128;
    fn measure(&mut self, state: &Snapshot, cam: Camera, past: &Settling) {
        let (half, deep) = (cam.width * 0.5, cam.width * 0.5 / (cam.ratio * cam.eye.y));
        // Room for the river bed and the hills, as in `round`.
        let far = half.hypot(deep) + 4.;
        let step = 2. * far / (Self::SIDE - 2) as f32;
        // Nodes stay in their places while the picture moves, or the grass would tremble.
        let from = ((cam.center - far) / step).floor();
        let was = std::mem::take(&mut self.blows) > 0.;
        if was {
            self.nodes.fill([0.; 2]);
        }
        (self.from, self.step) = ((from * step).to_array(), step);
        let last = Self::SIDE as f32 - 1.;
        let mut done = vec![];
        let wails = breath::wails(state);
        let circles = crate::world::ground::windy(state, past).into_iter();
        for (at, reach) in circles.chain(breath::chilled(&wails)) {
            let low = ((at - reach) / step - from).floor().max(Vec2::ZERO);
            let high = ((at + reach) / step - from).ceil().min(Vec2::splat(last));
            if low.cmpgt(high).any() {
                continue;
            }
            done.resize(self.nodes.len(), false);
            self.blows = 1.;
            for z in low.y as usize..=high.y as usize {
                for x in low.x as usize..=high.x as usize {
                    let i = z * Self::SIDE + x;
                    if !std::mem::replace(&mut done[i], true) {
                        let at = (from + vec2(x as f32, z as f32)) * step;
                        let wind = crate::world::ground::wind(state, at)
                            + settling(past, state.tick, state.lag, at)
                            + breath::chill(&wails, at);
                        self.nodes[i] = wind.to_array();
                    }
                }
            }
        }
    }
}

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
    /// Places with frost on the plants: middle, how far it reaches, and how much of it is left.
    pub frost: [[f32; 4]; 16],
    pub air: Air,
    last: u64,
}
impl Kept {
    /// A piece with soft edges, drawn before all effects of the frame and in this order, 0 first.
    pub(crate) fn send_soft(&mut self, corners: Vec<Rooted>, order: u64) -> u64 {
        self.last += 1;
        let id = self.last | (order + 1) << SOFT;
        self.fresh.push((id, corners));
        id
    }
    /// The order of a soft piece, or nothing for a solid one.
    pub fn soft(id: u64) -> Option<usize> {
        ((id >> SOFT) as usize).checked_sub(1)
    }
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

/// The lowest and the highest ground of tiles on raised land. It never changes.
pub(crate) type Heights = HashMap<(i32, i32), (f32, f32)>;

/// The tiles round the middle of a picture, and how far each lies out of it.
fn round(cam: Camera, heights: &mut Heights) -> impl Iterator<Item = ((i32, i32), f32)> {
    let (right, forward) = (flat(cam.right), flat(cam.eye).normalize());
    let half = cam.width * 0.5;
    let deep = half / (cam.ratio * cam.eye.y);
    let size = TILE as f32;
    let round = size * 0.71;
    let lean = flat(cam.eye).length() / cam.eye.y;
    let high = crate::terrain::TERRAIN.summit(cam.center, half.hypot(deep) + 2. * size) * lean;
    let far = ((half.hypot(deep) + high + round + size) / size).ceil() as i32;
    let here = (cam.center / size).floor().as_ivec2();
    let side = -far..=far;
    let ids = (side.clone()).flat_map(move |x| side.clone().map(move |z| (here.x + x, here.y + z)));
    ids.map(move |id| {
        let middle = (vec2(id.0 as f32, id.1 as f32) + 0.5) * size;
        let d = middle - cam.center;
        // High land stands further up the screen.
        let (low, top) = if high > 0. {
            let (low, top) = *heights.entry(id).or_insert_with(|| {
                let at = [(0., 0.), (-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
                let all = at.map(|(x, z)| {
                    let p = middle + vec2(x, z) * size;
                    crate::terrain::TERRAIN.soil(p).height
                });
                let most = all.into_iter().fold(0f32, f32::max);
                (all.into_iter().fold(most, f32::min), most)
            });
            (low * lean, top * lean)
        } else {
            (0., 0.)
        };
        // The bed of the river lies low, so more of it shows at the top of the screen.
        let out = (d.dot(right).abs() - half - 0.5)
            .max(d.dot(forward) - top - deep - 0.5)
            .max(low - d.dot(forward) - deep - 3.2)
            - round;
        (id, out)
    })
}
/// Where a teleport that is cast now takes whoever the picture follows.
#[cfg(feature = "native")]
fn bound(state: &Snapshot) -> Option<Vec2> {
    let play = state.play.as_ref()?;
    let me = state.you();
    if crate::terrain::TERRAIN.sky(state.actors.get(me)?.at) {
        return Some(crate::sim::isle::LANDING);
    }
    let mut casts = (play.fighters.iter().enumerate()).filter_map(|(i, f)| Some((i, f.travel?)));
    let (_, t) = casts.find(|&(i, t)| {
        i == state.you() || t.party && play.company(i, &state.actors).contains(&state.you())
    })?;
    Some(crate::sim::teleport::CIRCLES[t.to].at)
}

impl Frame {
    pub(crate) fn patch(&mut self, state: &Snapshot, p: &mut Patch) {
        let play = state.play.as_ref();
        if !self.kept.on {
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
                            [s.at.x, PLANT + s.rise, s.at.y, s.wind]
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
        let size = TILE as f32;
        let mut tiles = std::mem::take(&mut self.world.tiles);
        let mut ahead = None;
        let mut heights = std::mem::take(&mut self.world.heights);
        for (id, out) in round(self.cam, &mut heights) {
            if out > 0. {
                // One tile a frame is laid before it comes into sight.
                if out < size * 0.8 && !tiles.contains_key(&id) {
                    ahead = Some(id);
                }
                continue;
            }
            let mut tile = tiles.remove(&id).unwrap_or_else(|| self.tile(id));
            self.fx.extend_from_slice(&tile.water);
            self.patch(state, &mut tile.patch);
            tiles.insert(id, tile);
        }
        self.world.heights = heights;
        if let Some(id) = ahead {
            let tile = self.tile(id);
            tiles.insert(id, tile);
        }
        if tiles.len() > 400 {
            let near = self.near(70.);
            let kept = &mut self.kept;
            tiles.retain(|id, tile| {
                let stays = near((vec2(id.0 as f32, id.1 as f32) + 0.5) * size);
                if !stays {
                    kept.drop(tile.patch.sent.take().map(|s| s.0));
                }
                stays
            });
        }
        self.world.tiles = tiles;
    }
    /// Whether a place is so near to this picture, or to the one that a teleport leads to.
    pub(crate) fn near(&self, reach: f32) -> impl Fn(Vec2) -> bool + use<> {
        let middles = [Some(self.cam.center), self.world.bound];
        move |at| (middles.iter().flatten()).any(|m| m.distance_squared(at) < reach * reach)
    }
    /// While a teleport is cast, every frame prepares one thing of each sort for the picture that it
    /// leads to. All of them at once would hold up the frame of the arrival.
    #[cfg(feature = "native")]
    pub(crate) fn foresee(&mut self, state: &Snapshot) {
        use crate::{
            sim::teleport::INSIDE,
            world::{features::PLACES, wild::PLANTS},
        };
        self.world.bound = bound(state);
        let (Some(at), Some(play), true) = (self.world.bound, &state.play, self.kept.on) else {
            return;
        };
        let here = std::mem::replace(&mut self.cam.center, at);
        let width = self.cam.width;
        if at == crate::sim::isle::LANDING {
            // It is seen from high above first.
            self.cam.width = crate::world::isle::AFAR * 1.15;
            self.cam.center -= flat(self.cam.eye) * 6.;
        }
        let underground = std::mem::take(&mut self.underground);
        let shown = self.kept.shown.len();
        let solid = self.solid.len();
        let (fx, lights) = self.mark();
        // Not everybody arrives in the middle.
        let mut heights = std::mem::take(&mut self.world.heights);
        let tiles = round(self.cam, &mut heights).filter(|(_, out)| *out < INSIDE);
        let tiles = tiles.filter_map(|(id, out)| match self.world.tiles.get(&id) {
            None => Some((false, out, id)),
            // Laid ahead of this picture, but not sent yet.
            Some(tile) => tile.patch.sent.is_none().then_some((true, out, id)),
        });
        let next = tiles.min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        self.world.heights = heights;
        if let Some((_, _, id)) = next {
            let laid = self.world.tiles.remove(&id);
            let mut tile = laid.unwrap_or_else(|| self.tile(id));
            self.patch(state, &mut tile.patch);
            self.world.tiles.insert(id, tile);
        }
        let place = (PLACES.iter().enumerate()).find(|(i, p)| {
            !self.world.built.contains_key(i) && self.shows(p.at, p.reach + INSIDE, p.tall)
        });
        if let Some((i, p)) = place {
            let mut patch = self.build(*p);
            self.patch(state, &mut patch);
            self.world.built.insert(i, patch);
        }
        let damage = |i: usize| play.land.damage.get(i).copied().unwrap_or_default();
        let tree = (state.actors.iter().enumerate()).find(|(i, a)| {
            // What burns is drawn anew in every frame, with a light of its own.
            let rests = a.kind.rooted() && a.heat.max(damage(*i).heat) <= 0.;
            rests
                && a.lift >= 0.
                && !self.world.stands.contains_key(i)
                && self.tree_shows(play, *i, a, INSIDE)
        });
        if let Some((i, a)) = tree {
            self.stand(i, *a, damage(i), state);
        }
        let plant = (play.plants.iter().enumerate()).position(|(i, p)| {
            p.lift >= 0.
                && !self.world.stands.contains_key(&(PLANTS + i))
                && self.plant_shows(p.sort, p.at, INSIDE)
        });
        if let Some(i) = plant {
            self.crop(state, play, i);
        }
        (self.cam.center, self.cam.width) = (here, width);
        self.underground = underground;
        self.kept.shown.truncate(shown);
        self.solid.truncate(solid);
        self.fx.truncate(fx);
        self.rewind(lights);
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
        remember_winds(&mut self.settling, state);
        if self.kept.on {
            self.kept.air.measure(state, self.cam, &self.settling);
        }
        self.kept.frost = crate::spells::frost::cold_places(state, self.cam.center);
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
    use glam::{Vec2, vec2};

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

    /// To build a place at first sight takes as long as many frames. A teleport shows one from one
    /// frame to the next, so all of it has to be there by then.
    #[cfg(feature = "native")]
    #[test]
    fn a_teleport_leads_to_what_is_already_built() {
        use super::{Patch, Tile};
        use crate::sim::{
            Part,
            items::{Pick, Thing},
            teleport::{self, CIRCLES, INSIDE},
        };
        // The first of them is the player, who casts or is taken along.
        for (to, caster) in (1..teleport::rings().len()).flat_map(|to| [(to, 0), (to, 1)]) {
            let part = |x: f32| Part {
                name: String::new(),
                at: CIRCLES[0].at + vec2(x, 0.),
                dir: glam::Vec2::X,
                human: 0,
                kit: vec![],
                runes: 0,
                skills: Default::default(),
            };
            let mut s = Server::river(&[part(0.), part(1.4)]);
            for f in &mut s.stage().1.fighters[..2] {
                (f.circles, f.party, f.endless) = (u32::MAX, 1, true);
                f.gear.pack = vec![Thing::new(CIRCLES[to].tablet)];
            }
            let mut f = Frame::default();
            f.kept.on = true;
            f.cam.zoom = 0.395;
            let mut tick = 0;
            loop {
                let mut pads = [Pad::default(), Pad::default()];
                if tick == 5 {
                    pads[caster].pick = Some(Pick::Travel {
                        tablet: CIRCLES[to].tablet,
                        party: true,
                    });
                }
                s.play_step(pads);
                f.cam.update(LIVE, s.snapshot());
                if caster == 1 {
                    // Whoever has seen much of the world: there is more than is kept.
                    let far = |i| {
                        let patch = Patch::new(vec![], vec![]);
                        (
                            (9999 + i, 0),
                            Tile {
                                patch,
                                water: vec![],
                            },
                        )
                    };
                    f.world.tiles.extend((0..400).map(far));
                    let far = |i| (usize::MAX - i, Default::default());
                    f.world.stands.extend((0..900).map(far));
                }
                f.paint(s.snapshot());
                let new = std::mem::take(&mut f.kept.fresh).len();
                tick += 1;
                let name = CIRCLES[to].name;
                if s.snapshot().actors[0].at.distance(CIRCLES[to].at) < INSIDE {
                    assert!(tick > 60 && f.kept.shown.len() > 40, "{name}");
                    assert_eq!(new, 0, "{name}, cast by {caster}");
                    break;
                }
                // One of each sort.
                assert!(tick < 7 || new <= 4, "{name}: {new} at once");
                assert!(tick < 999, "{name}");
            }
        }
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

    /// The grid holds the same wind that every plant used to ask for, and no spell sends the ground
    /// again.
    #[test]
    fn grass_in_the_wind_of_spells_stays_on_the_card() {
        use crate::sim::{Spell, play::Action};
        let at = vec2(110., -172.);
        for spell in [
            Spell::Link,
            Spell::Mend,
            Spell::Gust,
            Spell::Vortex,
            Spell::Push,
        ] {
            let mut s = Server::world();
            s.endless(0, true);
            s.stage().0[0].at = at;
            s.stage().0[1].at = at + vec2(2., 0.);
            s.stage().0[1].hp = 50.;
            let mut f = Frame::default();
            f.kept.on = true;
            f.cam.zoom = 0.6;
            let (mut windy, mut calm) = (0, 0);
            for tick in 0..240u32 {
                let pad = Pad {
                    aim: at + vec2(2., 0.),
                    ground: at + vec2(2., 0.),
                    action: (tick % 90 < 60).then_some(Action::Cast(spell)),
                    ..Pad::default()
                };
                s.play_step([pad, Pad::default()]);
                f.cam.update(LIVE, s.snapshot());
                f.paint(s.snapshot());
                assert!(f.solid.len() < 9000, "{spell:?} {tick}: {}", f.solid.len());
                let air = &f.kept.air;
                for k in 0..400 {
                    let p = at + vec2((k % 20) as f32 - 9.7, (k / 20) as f32 - 9.7) * 0.93;
                    let q = (p - Vec2::from(air.from)) / air.step;
                    let (cell, m) = (q.floor(), q - q.floor());
                    let node = |x: usize, z: usize| {
                        let i = (cell.y as usize + z) * super::Air::SIDE + cell.x as usize + x;
                        Vec2::from(air.nodes[i])
                    };
                    let low = node(0, 0).lerp(node(1, 0), m.x);
                    let got = low.lerp(node(0, 1).lerp(node(1, 1), m.x), m.y);
                    let v = s.snapshot();
                    let want = crate::world::ground::wind(v, p)
                        + super::settling(&f.settling, v.tick, v.lag, p);
                    // Whirls and the middle of a ring turn faster than the grid can tell.
                    let near =
                        (node(0, 0) - node(1, 1)).length() + (node(1, 0) - node(0, 1)).length();
                    let off = got.distance(want);
                    assert!(off < 0.06 + near, "{spell:?} {tick} {p}: {got} for {want}");
                    windy += u32::from(want.length() > 0.1);
                    calm += u32::from(want.length() < 0.01);
                }
            }
            println!("{spell:?}: {windy} in the wind, {calm} calm");
            assert!(windy > 20 && calm > 9600, "{spell:?}: {windy} {calm}");
        }
    }

    /// What it costs to choose the tiles of a picture at the pit, with heights asked anew and kept.
    #[test]
    #[ignore = "a measurement"]
    fn what_the_choice_of_tiles_costs() {
        let mut world = Server::world();
        world.stage().0[0].at = vec2(-225., -138.);
        let mut f = Frame::default();
        f.cam.zoom = 0.395;
        f.cam.update(LIVE, world.snapshot());
        let mut cam = f.cam;
        let mut kept = super::Heights::new();
        let (mut anew, mut again) = (vec![], vec![]);
        for turn in 0..2000 {
            cam.center.x = -225. + (turn % 50) as f32 * 0.07;
            let one = |h: &mut super::Heights| {
                let t = std::time::Instant::now();
                let sum: f32 = super::round(cam, h).map(|(_, out)| out).sum();
                (t.elapsed().as_secs_f64() * 1e6, sum)
            };
            let (a, b) = (one(&mut super::Heights::new()), one(&mut kept));
            assert_eq!(a.1, b.1);
            anew.push(a.0);
            again.push(b.0);
        }
        for (name, mut t) in [("anew", anew), ("kept", again)] {
            t.sort_by(f64::total_cmp);
            println!(
                "TILES {name}: median {:.1} us, 99% {:.1} us",
                t[1000], t[1980]
            );
        }
    }

    /// What spells that move the air cost a picture.
    #[test]
    #[ignore = "a measurement"]
    fn what_wind_costs() {
        use crate::sim::{Spell, play::Action};
        for spell in [
            None,
            Some(Spell::Link),
            Some(Spell::Mend),
            Some(Spell::Gust),
            Some(Spell::Vortex),
            Some(Spell::Push),
            Some(Spell::Fire),
        ] {
            let mut s = Server::world();
            s.endless(0, true);
            let at = vec2(110., -172.);
            s.stage().0[0].at = at;
            s.stage().0[1].at = at + vec2(2., 0.);
            s.stage().0[1].hp = 50.;
            let mut f = Frame::default();
            f.kept.on = true;
            f.cam.zoom = 0.6;
            let (mut took, mut most, mut sum) = (vec![], 0, 0);
            for tick in 0..480u32 {
                let pad = Pad {
                    aim: at + vec2(2., 0.),
                    ground: at + vec2(2., 0.),
                    action: spell.filter(|_| tick % 90 < 60).map(Action::Cast),
                    ..Pad::default()
                };
                s.play_step([pad, Pad::default()]);
                f.cam.update(LIVE, s.snapshot());
                let t = std::time::Instant::now();
                f.paint(s.snapshot());
                if tick > 60 {
                    took.push(t.elapsed().as_secs_f64() * 1e3);
                    most = most.max(f.solid.len());
                    sum += f.solid.len();
                }
                f.kept.fresh.clear();
            }
            took.sort_by(f64::total_cmp);
            println!(
                "COST {spell:?}: median {:.2} ms, 99% {:.2} ms, corners sent each picture: mean {}, most {most}",
                took[took.len() / 2],
                took[took.len() * 99 / 100],
                sum / took.len()
            );
        }
    }
}
