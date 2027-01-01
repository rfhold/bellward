//! The painted ground: turf, planting, haze and shadows, on the training field and in the world.
//! `pond.rs` holds the pond, `water.rs` the river, the sea and the lie of the open land, and
//! `wild.rs` the trees and boulders. Shading lives in the "Lantern dusk" block of src/range/ink.wgsl
//! (kinds 140-152). Only the grounds use any of it.
use crate::{
    build::land::LAND,
    draw::*,
    sim::{Body, Snapshot, items, land::depth, stay},
    spells::{
        beam::smooth,
        gale::{Settling, settling},
    },
    terrain::{Area, Haunt, TERRAIN, Within},
    world::water::{Lot, Plot},
};
use glam::{Vec2, Vec3, vec2, vec3};
use std::{collections::HashMap, sync::OnceLock};

/// Everything that is built once and redrawn until its source changes.
#[derive(Default)]
pub(crate) struct World {
    /// The open world. The training field has no river, and its items lie in rows.
    pub(crate) wide: bool,
    /// Where a teleport takes whoever the picture follows, while it is cast.
    pub(crate) bound: Option<Vec2>,
    pub(crate) plots: HashMap<(i32, i32), Plot>,
    /// What the land is at whole metres. See `Frame::lay`.
    pub(crate) lay: HashMap<(i32, i32), [f32; 5]>,
    /// How areas meet at whole metres. See `Frame::blend`.
    pub(crate) blend: HashMap<(i32, i32), Option<f32>>,
    pub(crate) tiles: HashMap<(i32, i32), crate::world::kept::Tile>,
    pub(crate) heights: crate::world::kept::Heights,
    /// Floor and rock of the caves by tile: the floor under -1, rock by the direction of the eye.
    pub(crate) cave: HashMap<(i32, i32, i32), crate::world::kept::Patch>,
    /// Cliffs, bridges, fences and the like, by their place in `features::PLACES`.
    pub(crate) built: HashMap<usize, crate::world::kept::Patch>,
    /// The island in the sky and its loose rocks.
    pub(crate) isle: Vec<crate::world::kept::Patch>,
    /// The clouds round it that are on the graphics card, and how far past the picture a bank is built.
    pub(crate) banks: crate::world::isle::Banks,
    pub(crate) slack: f32,
    pub(crate) boats: Vec<Vec<Vertex>>,
    pub(crate) pond: Option<crate::world::kept::Patch>,
    pub(crate) stands: HashMap<usize, crate::world::wild::Stand>,
    pub(crate) shapes: crate::world::wild::Shapes,
    pub(crate) snow: crate::world::weather::Snow,
    /// Webs that lie still, as they were last built.
    pub(crate) sheets: Vec<crate::world::silk::Sheet>,
    /// What camels spat, and where it ended.
    pub(crate) spat: Vec<crate::world::spit::Spat>,
    /// Shadows of loose items by catalog index and place.
    #[cfg(feature = "native")]
    pub(crate) items: HashMap<(crate::sim::items::ItemIndex, [u32; 3]), Vec<Vertex>>,
}

/// One plant, stone family or fallen leaf. Leaves (kind 146) carry how far they lean in ink.x.
pub(crate) struct Sprig {
    pub at: Vec2,
    /// How far it can cover a loose item.
    pub reach: f32,
    /// Share of the wind it feels. Weed under water feels none.
    pub wind: f32,
    /// Height of the hill it stands on.
    pub rise: f32,
    pub solid: Vec<Vertex>,
}
impl Sprig {
    /// Would it cover an item that lies here?
    pub(crate) fn under(&self, item: Vec2) -> bool {
        item.distance_squared(self.at) < (self.reach + 0.3).powi(2)
    }
}
/// The wind that spells make at a place.
pub(crate) fn wind(state: &Snapshot, at: Vec2) -> Vec2 {
    state.airflow(at)
        + crate::spells::healing::breeze(state, at)
        + crate::spells::air::draft(state, at)
        + crate::spells::gale::pressed(state, at)
        + crate::spells::gale::own_draft(state, at)
}
/// A piece of a plant, seen from its root, bent by a wind. It turns round the root and keeps its length.
/// `lean` is how far its corner moves in a full wind. Repeated in kept.wgsl.
fn bowed(p: Vec3, wind: Vec2, lean: f32) -> Vec3 {
    let force = wind.length();
    // A wind can be so weak that its length is zero though it is not.
    if force < 1e-5 {
        return p;
    }
    let way = wind / force;
    let (along, long) = (flat(p).dot(way), flat(p).dot(way).hypot(p.y));
    if long < 1e-4 {
        return p;
    }
    let share = (0.55 + 0.45 * lean / long).min(1.);
    let bent = share * (1. - (-1.7 * force).exp());
    let old = along.atan2(p.y);
    // Most of it turns as a whole, or broad leaves grow thin.
    let new = (old + (1.35 - 0.45 * old) * bent).min(1.48f32.max(old));
    p + pos(way * (long * new.sin() - along), long * new.cos() - p.y)
}
/// Circles round all places where `wind` is more than a breath.
pub(crate) fn windy(state: &Snapshot, past: &Settling) -> Vec<(Vec2, f32)> {
    use crate::sim::{Kind::*, Spell::*};
    let past = past.iter().filter(|p| p.0 < state.tick).map(|p| &p.1);
    let effects = (state.effects.iter().chain(past)).filter_map(|e| match e.kind {
        Wave(Vortex) => Some((e.a, e.radius() + 0.5)),
        Wave(Gust) => Some((e.a, e.radius() + 1.7)),
        Wave(Mend | Revive) => Some((e.a, e.radius() + 1.3)),
        Ray(Link) => Some((e.b, 2.2 * e.size().max(1.))),
        Ray(Push) => {
            let long = e.a.distance(e.b) + 0.4;
            let wide = (0.46 + 0.17 * long) * e.size() * crate::spells::gale::ASIDE;
            Some(((e.a + e.b) / 2., long / 2. + 0.2 + wide))
        }
        _ => None,
    });
    let lulls = state.lulls.iter();
    effects
        .chain(lulls.map(|l| (l.at, crate::spells::air::reach(l))))
        .chain(
            (state.play.iter().flat_map(|p| &p.cues)).filter_map(|c| match c.kind {
                crate::sim::CueKind::Own(5, level) => {
                    Some((c.at, crate::spells::gale::own_far(level) + 0.5))
                }
                _ => None,
            }),
        )
        .collect()
}

pub(crate) struct Palette {
    /// Toward the moon. Repeated as SUN in ink.wgsl and in figure.wesl.
    pub sun: Vec3,
    /// Lantern strength and reach.
    pub lantern: [f32; 2],
    pub grass: [u32; 3],
    pub reed: [u32; 2],
    pub weed: [u32; 2],
    pub leaf: [u32; 4],
    pub petal: u32,
    pub stone: u32,
    /// Height and density of the haze sheet.
    pub haze: (f32, f32),
}
pub(crate) static PALETTE: Palette = Palette {
    sun: vec3(0.420, 0.840, 0.344),
    lantern: [2.1, 1.22],
    grass: [0x37505a, 0x4f6a5c, 0x8b8f72],
    reed: [0x4b5a5c, 0x9a8f66],
    weed: [0x2c4a58, 0x567a66],
    leaf: [0xa86a3c, 0x8a4c35, 0x7a6650, 0x5c3b34],
    petal: 0xf0d3c0,
    stone: 0x857f8c,
    haze: (0.45, 0.17),
};

// Ports of grain(), brush() and trodden() in ink.wgsl, so planting follows the painted ground.
fn grain(p: Vec2) -> f32 {
    let q = (vec3(p.x, p.y, p.x) * vec3(0.1031, 0.103, 0.0973)).map(|v| v - v.floor());
    let q = q + q.dot(vec3(q.y, q.z, q.x) + 33.33);
    let v = (q.x + q.y) * q.z;
    v - v.floor()
}
pub(crate) fn noise(p: Vec2) -> f32 {
    let cell = p.floor();
    let f = p - cell;
    let f = f * f * (3. - 2. * f);
    let row = |y: f32| {
        let a = grain(cell + vec2(0., y));
        a + (grain(cell + vec2(1., y)) - a) * f.x
    };
    let (a, b) = (row(0.), row(1.));
    a + (b - a) * f.y
}
/// Distance from the pond centre over the shoreline distance.
pub(crate) fn outside_tarn(p: Vec2) -> f32 {
    use crate::sim::land::{POND, contour};
    // contour() stretches angles by its radii, so undo that first.
    let q = (p - POND) / vec2(4.65, 3.55);
    p.distance(POND) / contour(q.to_angle(), 1.).distance(POND)
}
/// Below 0.7 is trodden dirt, above 1 is turf.
pub fn wear(p: Vec2) -> f32 {
    LAND.at(p)[0]
}

/// Ground shift of a shadow per unit of height.
pub(crate) fn shadow_slope() -> Vec2 {
    -flat(PALETTE.sun) / PALETTE.sun.y
}

/// Where the item rows lie, with room to walk round them.
fn rows() -> (Vec2, Vec2) {
    static ROWS: OnceLock<(Vec2, Vec2)> = OnceLock::new();
    *ROWS.get_or_init(|| {
        let mut all = items::layout();
        // The blink ring and the first book have their own clearings.
        all.retain(|l| ![items::BLINK_RING_AT, items::FIRST_BOOK_AT].contains(&l.at));
        let low = all.iter().map(|l| l.at).reduce(Vec2::min).unwrap();
        let high = all.iter().map(|l| l.at).reduce(Vec2::max).unwrap();
        (low - 0.55, high + 0.55)
    })
}
/// Open ground: the start, the spot where the blink ring lies, and the way to the rows.
const CLEARINGS: [(Vec2, f32); 4] = [
    (Vec2::ZERO, 1.9),
    (items::BLINK_RING_AT, 1.1),
    (items::FIRST_BOOK_AT, 1.1),
    (vec2(-0.4, 2.4), 1.1),
];
/// Zero or less where nothing may grow, then the distance to that open ground.
fn wild(p: Vec2) -> f32 {
    let (low, high) = rows();
    let out = (low - p).max(p - high);
    let rows = out.max(Vec2::ZERO).length() + out.max_element().min(0.);
    CLEARINGS
        .into_iter()
        .fold(rows, |d, (at, r)| d.min(p.distance(at) - r))
        .min({
            let [_, gravel, mulch, building] = LAND.at(p);
            (gravel + 0.1).min(mulch + 0.1).min(building - 0.3)
        })
}

const BED_LIFT: f32 = 0.03;
impl Frame {
    pub(crate) fn faces_light(&self, [a, b, c]: [Vec3; 3]) -> bool {
        (b - a).cross(c - a).dot(UP - pos(shadow_slope(), 0.)) > 0.
    }
    /// Shadows land on the grass or carry on down to the pond bed.
    pub(crate) fn cast(v: Vec3) -> Vec3 {
        let dir = shadow_slope();
        let mut at = flat(v) + dir * v.y.max(0.);
        let mut water = depth(at);
        if water <= 0. {
            return pos(at, 0.007 + crate::world::water::lip(at));
        }
        for _ in 0..3 {
            at = flat(v) + dir * (v.y + water).max(0.);
            water = depth(at);
        }
        if water <= 0. {
            return pos(at, 0.007);
        }
        pos(at, BED_LIFT - water)
    }

    /// Sets what was drawn since `first` on a hill. Shadows and turf follow the slope.
    pub(crate) fn raise(&mut self, first: usize, foot: f32) {
        for v in &mut self.solid[first..] {
            let [x, y, z] = &mut v.position;
            *y += match v.ink[2] {
                14. => TERRAIN.hill(vec2(*x, *z)) + 0.02,
                145. => TERRAIN.hill(vec2(*x, *z)),
                _ => foot,
            };
        }
    }

    /// A leaf triangle. `lean` is how far each corner moves in a full wind.
    pub(crate) fn sheet(&mut self, p: [Vec3; 3], c: [Vec3; 3], lean: [f32; 3]) {
        for i in 0..3 {
            self.solid
                .push(Vertex::new(p[i], c[i].extend(1.), 146., lean[i], 0., 0.));
        }
    }
    /// Leaves since `first` grow this far from the middle of their plant. They bend round that place.
    fn rooted(&mut self, first: usize, off: Vec2) {
        for v in &mut self.solid[first..] {
            (v.ink[1], v.ink[3]) = (off.x, off.y);
        }
    }
    /// A leaf folded along its spine: one lit side, one shaded side.
    pub(crate) fn frond(&mut self, [root, mid, tip]: [Vec3; 3], width: f32, c: Vec3, lean: f32) {
        let w = (tip - root).cross(UP).normalize_or(Vec3::X) * width;
        let low = c * 0.34;
        let half = lean * 0.4;
        let spine = mid + w * 0.12;
        let base = [0., half, half];
        self.sheet([root, mid - w, spine], [low, c * 0.66, c * 0.66], base);
        self.sheet([root, mid + w, spine], [low, c, c], base);
        let top = [half, lean, half];
        self.sheet([mid - w, tip, spine], [c * 0.66, c * 0.8, c * 0.66], top);
        self.sheet([mid + w, tip, spine], [c, c * 1.25, c], top);
    }
    /// A low stone with a flat cap. `base.y` may lie under water.
    pub(crate) fn cobble(&mut self, base: Vec3, size: f32, height: f32, key: usize, tint: Vec3) {
        let n = 5 + key % 3;
        let turn = circle(rand(key) * 6.28);
        let ring = |k: usize| {
            let k = k % n;
            let d = circle(k as f32 * std::f32::consts::TAU / n as f32) * vec2(1., 0.72);
            let d = turn.rotate(d) * size * (0.80 + 0.36 * rand(key + k * 7));
            (
                base + pos(d, -0.03),
                base + pos(
                    d * (0.58 + 0.2 * rand(key + k * 5)),
                    height * (0.82 + 0.3 * rand(key + k)),
                ),
            )
        };
        let cap = base + UP * height * 1.04;
        for k in 0..n {
            let ((a, b), (c, d)) = (ring(k), ring(k + 1));
            for face in [[a, b, c], [c, b, d], [b, cap, d]] {
                let tone = tint * (0.86 + 0.22 * rand(key + k * 11));
                self.solid
                    .extend(face.map(|v| Vertex::new(v, tone.extend(1.), 1., 0.5, 0., 0.)));
            }
            if height > 0.08 {
                self.shadow([a, b, d]);
                if size > 0.12 {
                    self.shadow([a, d, c]);
                }
            }
        }
    }
    /// Turf that swells round roots and boulders, inside their own footprint.
    pub(crate) fn skirt(&mut self, at: Vec2, reach: f32, height: f32, key: usize) {
        let ring = |k: usize, t: f32, y: f32| {
            let k = k % 9;
            let r = reach * t * (0.80 + 0.36 * rand(key + k * 13));
            pos(
                at + circle(k as f32 * std::f32::consts::TAU / 9. + key as f32) * r,
                y,
            )
        };
        for k in 0..9 {
            let [a, b] = [k, k + 1].map(|k| ring(k, 1., -0.008));
            let [c, d] = [k, k + 1].map(|k| ring(k, 0.5, height * (0.7 + 0.5 * rand(key + k % 9))));
            let e = pos(at, height);
            for face in [[a, c, b], [b, c, d], [c, e, d]] {
                self.solid.extend(face.map(|v| {
                    let dirt = 0.55 * (v.y / height).clamp(0., 1.);
                    Vertex::new(v, Vec3::ONE.extend(1.), 145., dirt, 0., 0.)
                }));
            }
        }
    }
    pub(crate) fn tuft(&mut self, at: Vec2, size: f32, count: usize, key: usize) {
        let look = &PALETTE;
        let shade = rgb(look.grass[0]).lerp(rgb(look.grass[1]), rand(key + 3));
        // Out in the world grass has more green and straw in it.
        let shade = if self.world.wide {
            shade.lerp(rgb(0x66754a), 0.30 + 0.35 * rand(key + 4))
        } else {
            shade
        };
        self.blades(at, size, count, key, shade);
    }
    pub(crate) fn blades(&mut self, at: Vec2, size: f32, count: usize, key: usize, shade: Vec3) {
        let look = &PALETTE;
        for j in 0..count {
            let first = self.solid.len();
            let k = key + j * 19;
            let d = pos(circle(j as f32 * 2.4 + rand(k)), 0.);
            let root = pos(at, -0.005) + d * size * 0.34 * rand(k + 5);
            let length = size * (0.62 + 0.6 * rand(k + 7));
            let lean = d * (0.26 + 0.26 * rand(k + 2));
            let mid = root + (UP * 0.62 + lean * 0.36) * length;
            let tip = root + (UP * 0.86 + lean * 1.12) * length;
            let c = shade.lerp(rgb(look.grass[2]), 0.55 * rand(k + 9).powi(2));
            let w = d.cross(UP) * (length * 0.095);
            let bend = [0., 0.36 * length, 1.12 * length];
            self.sheet([root, mid - w, tip], [c * 0.30, c * 0.64, c * 0.82], bend);
            self.sheet([root, mid + w, tip], [c * 0.34, c, c * 1.22], bend);
            self.rooted(first, flat(root) - at);
        }
    }
    pub(crate) fn fern(&mut self, at: Vec2, size: f32, key: usize) {
        let look = &PALETTE;
        for j in 0..7 {
            let k = key + j * 31;
            let d = pos(circle(j as f32 * 0.9 + rand(k) * 0.5 + key as f32), 0.);
            let side = d.cross(UP);
            let long = size * (0.75 + 0.45 * rand(k + 1));
            let c = rgb(look.grass[1]).lerp(rgb(look.grass[2]), 0.45 * rand(k + 2));
            let spine =
                |t: f32| pos(at, 0.) + d * long * t + UP * long * (0.62 * t - 0.60 * t * t) * 1.5;
            for s in 0..4 {
                let t = 0.22 + s as f32 * 0.2;
                let w = long * 0.20 * (1.12 - t);
                let (a, b) = (spine(t - 0.1), spine(t + 0.1));
                for sign in [-1., 1.] {
                    let tip = spine(t + 0.16) + side * w * sign - UP * w * 0.3;
                    let c = c * if sign > 0. { 1. } else { 0.62 } * (0.55 + 0.6 * t);
                    let bend = [t - 0.1, t + 0.1, t + 0.16].map(|t| t * long * 0.6);
                    self.sheet([a, b, tip], [c * 0.8, c, c * 1.15], bend);
                }
            }
        }
    }
    /// A loose group of pale flowers on thin stems.
    pub(crate) fn flowers(&mut self, at: Vec2, key: usize) {
        let meadow = self.world.wide && TERRAIN.area(at) == Area::Meadows;
        let c = if meadow {
            let hue = noise(at * 0.13 + 4.) * 0.79 + 0.21 * rand(key + 15);
            rgb([0xffbd46, 0xe4923d, 0xfff1be, 0xdd628b, 0x9a80ff][(hue * 5.) as usize % 5]) * 1.55
        } else {
            rgb(PALETTE.petal)
        };
        for n in 0..6 {
            let first = self.solid.len();
            let k = key + n * 9;
            let root = at + circle(n as f32 * 2.4) * 0.30 * rand(k).sqrt();
            let tall = (0.14 + 0.14 * rand(k + 1)) * if meadow { 1.85 } else { 1. };
            let head = pos(root, tall);
            let w = Vec3::X * 0.011;
            let bend = tall * 0.7;
            self.sheet(
                [pos(root, 0.) - w, pos(root, 0.) + w, head],
                [rgb(PALETTE.grass[1]) * 0.7; 3],
                [0., 0., bend],
            );
            for h in 0..5 {
                let d = pos(circle(h as f32 * 1.256 + n as f32), 0.) * 0.05;
                let side = head + d.cross(UP) * 0.6 + d * 0.4;
                self.sheet(
                    [head, head + d + UP * 0.02, side],
                    [c * 0.8, c, c],
                    [bend; 3],
                );
            }
            self.rooted(first, root - at);
        }
    }
    /// Keep what `paint` draws as one plant.
    pub(crate) fn sprig(
        &mut self,
        at: Vec2,
        reach: f32,
        wind: f32,
        paint: impl FnOnce(&mut Self),
    ) -> Sprig {
        let first = self.solid.len();
        paint(self);
        let mut solid = self.solid.split_off(first);
        let rise = if self.world.wide {
            TERRAIN.hill(at)
        } else {
            0.
        };
        if rise > 0. {
            for v in &mut solid {
                v.position[1] += rise;
            }
        }
        Sprig {
            at,
            reach,
            wind,
            rise,
            solid,
        }
    }
    /// Small plants at the foot of a tree or boulder.
    pub(crate) fn footing(&mut self, at: Vec2, kind: Body, i: usize) -> Vec<Sprig> {
        let reach = if kind == Body::Post { 0.86 } else { 1.3 };
        let mut out = vec![];
        for j in 0..2 {
            let k = i * 97 + j;
            let p = at + circle(rand(k) * 6.28) * (reach * 0.66 + 0.1);
            let open = if self.world.wide {
                Lot::new(p).open(p)
            } else {
                wild(p)
            };
            if open <= 0. {
                continue;
            }
            if rand(k + 4) < 0.5 {
                out.push(self.sprig(p, 0.2, 1., |f| f.tuft(p, 0.22, 6, k)));
            } else if kind == Body::Post {
                out.push(self.sprig(p, 0.25, 1., |f| f.fern(p, 0.26, k)));
            }
        }
        out
    }

    /// Bend plants in the wind and leave out any that would cover an item.
    pub(crate) fn grow(&mut self, state: &Snapshot, sprigs: &[Sprig]) {
        let Some(play) = &state.play else { return };
        let wails = crate::world::breath::wails(state);
        let still = state.effects.is_empty()
            && state.lulls.is_empty()
            && wails.is_empty()
            && self.settling.is_empty();
        let wide = self.world.wide;
        for s in sprigs {
            if play.items.iter().any(|l| s.under(l.at)) {
                continue;
            }
            let wind = if still || s.wind == 0. {
                Vec2::ZERO
            } else {
                let past = settling(&self.settling, state.tick, state.lag, s.at);
                let chill = crate::world::breath::chill(&wails, s.at);
                (wind(state, s.at) + past + chill) * s.wind
            };
            let sway = (self.time * 1.7 + s.at.x + s.at.y * 1.7).sin() * 0.10;
            let mut shift = Vec2::X * sway;
            let mut low = 1.;
            // Plants of the open world give way to whoever walks through them.
            if wide && s.wind > 0. {
                let people = play.fighters.iter().zip(&state.actors);
                for p in people
                    .filter(|(f, a)| !stay::empty(a, f))
                    .map(|(_, a)| a.at)
                {
                    let off = s.at - p;
                    let push = 1. - off.length() / 0.62;
                    if push > 0. {
                        shift += off.normalize_or(Vec2::X) * push * 0.95;
                        low *= 1. - 0.45 * push;
                    }
                }
            }
            let ice = crate::spells::frost::iced(&self.kept.frost, s.at);
            let ice = ice * (0.35 + 0.65 * s.wind);
            self.solid.extend(s.solid.iter().map(|v| {
                let mut v = *v;
                if v.ink[2] == 146. {
                    if ice > 0. {
                        let up = ((v.position[1] - s.rise) * 2.6).clamp(0., 1.);
                        let c = glam::Vec4::from(v.color);
                        let pale = vec3(0.56, 0.62, 0.50).extend(c.w);
                        v.color = c.lerp(pale, ice * (0.10 + 0.72 * up)).to_array();
                    }
                    v.position[0] += shift.x * v.ink[0];
                    v.position[2] += shift.y * v.ink[0];
                    let high = v.position[1] - s.rise;
                    if high > 0. {
                        v.position[1] = s.rise + high * low * (1. - 0.13 * ice);
                    }
                    if wind != Vec2::ZERO {
                        let root = pos(s.at + vec2(v.ink[1], v.ink[3]), s.rise);
                        let p = root + bowed(Vec3::from(v.position) - root, wind, v.ink[0]);
                        v.position = p.to_array();
                    }
                }
                v
            }));
        }
    }

    pub(crate) fn ground(&mut self, state: &Snapshot, extent: i32) {
        let focus = self.cam.center;
        let far = extent as f32 + 1.;
        let far = far + if self.world.wide { 3. } else { 0. };
        let quad = [(-far, -far), (far, -far), (far, far), (-far, far)]
            .map(|(x, z)| pos(focus + vec2(x, z), 0.));
        // The open world brings its own ground, one square metre at a time.
        if !self.world.wide {
            self.face([quad[0], quad[1], quad[2]], Vec3::ONE, 0.);
            self.face([quad[0], quad[2], quad[3]], Vec3::ONE, 0.);
        } else if self.kept.on {
            self.tiles(state);
            return;
        }
        let (right, forward) = (flat(self.cam.right), flat(self.cam.eye).normalize());
        let half = self.cam.width * 0.5;
        let deep = half / (self.cam.ratio * self.cam.eye.y);
        let mut plots = std::mem::take(&mut self.world.plots);
        for i in -extent..=extent {
            for j in -extent..=extent {
                let id = (i + focus.x.floor() as i32, j + focus.y.floor() as i32);
                let cell = vec2(id.0 as f32, id.1 as f32);
                let d = cell + 0.5 - focus;
                // The bed of the river lies low, so more of it shows at the top of the screen.
                let low = if self.world.wide { 3.2 } else { 1. };
                let v = d.dot(forward);
                if d.dot(right).abs() > half + 1. || v > deep + 1. || -v > deep + low {
                    continue;
                }
                let plot = plots.entry(id).or_insert_with(|| self.plot(cell));
                self.solid.extend_from_slice(&plot.still);
                self.fx.extend_from_slice(&plot.water);
                self.grow(state, &plot.plants);
            }
        }
        // Forget what lies far behind.
        if plots.len() > 6000 {
            plots.retain(|id, _| vec2(id.0 as f32, id.1 as f32).distance_squared(focus) < 1600.);
        }
        self.world.plots = plots;
    }

    /// The planting of one square metre.
    pub(crate) fn plant(&mut self, cell: Vec2) -> Vec<Sprig> {
        if crate::terrain::cave::ramp(cell + 0.5).is_some() {
            return vec![];
        }
        let look = &PALETTE;
        let mut out = vec![];
        let lot = self.world.wide.then(|| Lot::new(cell + 0.5));
        let wild = |p: Vec2| lot.as_ref().map_or_else(|| wild(p), |lot| lot.open(p));
        let [_, salt, wood, _, grit, moss] = if lot.is_some() {
            self.lay(cell + 0.5)
        } else {
            [0.; 6]
        };
        let district = if self.world.wide {
            TERRAIN.area(cell + 0.5)
        } else {
            Area::Road
        };
        if let Some(lot) = &lot {
            out = self.verge(cell, lot);
        }
        if lot.is_some()
            && let Some(home) = TERRAIN.habitat(cell + 0.5)
            && home.deep > 0.1
        {
            return self.at_home(cell, home, moss);
        }
        if wood < -0.1
            || moss < -0.25
            || matches!(district, Area::Beach | Area::Tundra | Area::Waste)
        {
            return out;
        }
        // Less turf under trees, on stones and by the sea.
        let turf = (1. - 0.75 * wood) * (1. - grit.max(0.)) * (1. - 0.8 * salt);
        let key = ((cell.x as i32 + 100) * 237 + cell.y as i32 + 100).unsigned_abs() as usize * 7;
        let at = |k: usize| cell + vec2(rand(key + k), rand(key + k + 900));
        let dry = |p: Vec2| outside_tarn(p) > 1.11;
        // Deliberate clumps, tall in the middle and low at the rim, with bare turf between.
        let heart = cell + 0.25 + 0.5 * vec2(rand(key), rand(key + 1));
        let lush = noise(cell * 0.31 + 11.);
        let edge = smooth(wild(heart) / 1.4);
        if district == Area::Meadows && edge > 0. {
            let blooms = noise(cell * 0.19 + 25.);
            for n in 0..6 {
                let k = key + 51 * n;
                let p = at(130 + n * 2);
                if wild(p) < 0.27 || TERRAIN.trail(p) < 0.18 || wear(p) < 1.02 {
                    continue;
                }
                if rand(k + 610) < (blooms - 0.29) * 0.75 {
                    out.push(self.sprig(p, 0.34, 1., |f| f.flowers(p, k + 810)));
                } else if rand(k + 611) < 0.20 + 0.52 * lush {
                    let size = (0.37 + 0.47 * lush) * (0.7 + 0.46 * rand(k + 620));
                    let c = rgb(0x8da440).lerp(rgb(0xddbd69), rand(k + 622) * 0.68);
                    out.push(self.sprig(p, size * 0.65, 1., |f| f.blades(p, size, 6, k + 700, c)));
                }
            }
        }
        if rand(key + 2) < (lush - 0.42) * 1.3 * edge * turf {
            let radius = 0.26 + 0.42 * lush;
            let count = 5 + (lush * 7.) as usize;
            for n in 0..count {
                let k = key + n * 3 + 10;
                let u = (n as f32 / count as f32).sqrt();
                let p = heart + circle(n as f32 * 2.4 + rand(k)) * u * radius;
                if dry(p) && wear(p) > 1.02 && wild(p) > 0.2 {
                    let size = (0.46 - 0.23 * u) * (0.8 + 0.4 * rand(k + 1));
                    let blades = 8 - (u * 3.) as usize;
                    out.push(self.sprig(p, size * 0.6, 1., |f| f.tuft(p, size, blades, k)));
                }
            }
            let p = heart + circle(rand(key + 411) * 6.28) * (radius + 0.25);
            if rand(key + 410) < 0.3 && dry(p) && wear(p) > 1.2 && wild(p) > 0.4 {
                out.push(self.sprig(p, 0.35, 1., |f| f.fern(p, 0.34, key)));
            }
        }
        // Turf overhangs the cut edge of the path here and there.
        for n in 0..2 {
            let p = at(n * 11);
            if (1.0..1.2).contains(&wear(p)) && dry(p) && wild(p) > 0.2 && rand(key + n + 40) < 0.6
            {
                let size = 0.14 + 0.05 * rand(key + n + 50);
                out.push(self.sprig(p, size * 0.6, 1., |f| f.tuft(p, size, 6, key + n * 3)));
            }
        }
        // In the village it leans over every rim, in groups, and dry stalks stand between.
        for n in 0..6 {
            let k = key + n * 17 + 3000;
            let p = cell + vec2(rand(k), rand(k + 1));
            let near = LAND.at(p)[0];
            let some = noise(p * 0.9 + 31.);
            if !(0.80..1.5).contains(&near) || wear(p) < near || wild(p) < 0.12 {
                continue;
            }
            if rand(k + 2) < (some - 0.30) * 2.2 {
                let size = 0.15 + 0.27 * some * rand(k + 3);
                out.push(self.sprig(p, size * 0.6, 1., |f| f.tuft(p, size, 7, k)));
            } else if near > 1.05 && rand(k + 4) < 0.05 * turf {
                out.push(self.sprig(p, 0.3, 1., |f| f.flowers(p, k)));
            }
        }
        // Stones lie in small families: one large, two at its foot.
        let p = at(200);
        let stone = rgb(look.stone);
        if rand(key + 70) < 0.02 + 0.08 * edge
            && dry(p)
            && wild(p) > 0.45
            && (0.74..1.5).contains(&wear(p))
        {
            out.push(self.sprig(p, 0.42, 0., |f| {
                for n in 0..3 {
                    let size = [0.17, 0.09, 0.06][n] * (0.8 + 0.5 * rand(key + n + 71));
                    let q = p + circle(rand(key + 74) * 6.28 + n as f32) * [0., 0.21, 0.25][n];
                    f.cobble(pos(q, 0.), size, size * 0.6, key + n, stone);
                }
            }));
        }
        // Flush flagstones: tone and edge only, nothing to trip on.
        let p = at(217);
        if wear(p) < 0.46 && wild(p) > 0.4 && rand(key + 72) < 0.10 {
            let size = 0.18 + 0.15 * rand(key + 73);
            out.push(self.sprig(p, size, 0., |f| {
                f.cobble(pos(p, 0.), size, 0.004, key, stone * 0.72)
            }));
        }
        let p = at(430);
        if dry(p) && wild(p) > 0.1 && rand(key + 420) < 0.12 + 0.24 * edge {
            out.push(self.sprig(p, 0.08, 0., |f| {
                let d = pos(circle(rand(key) * 6.28), 0.) * (0.045 + 0.035 * rand(key + 440));
                let w = d.cross(UP) * 0.5;
                let p = pos(p, 0.012);
                let c = rgb(look.leaf[key % 4]);
                f.sheet([p - d, p + w, p + d], [c; 3], [0.; 3]);
                f.sheet([p - d, p - w + UP * 0.015, p + d], [c * 0.55; 3], [0.; 3]);
            }));
        }
        let p = at(501);
        if rand(key + 500) < 0.065 * edge * turf && dry(p) && wear(p) > 1.1 && wild(p) > 0.4 {
            out.push(self.sprig(p, 0.35, 1., |f| f.flowers(p, key + 510)));
        }
        out
    }

    /// What comes up where a herd lives.
    fn at_home(&mut self, cell: Vec2, home: Within, moss: f32) -> Vec<Sprig> {
        use Haunt::*;
        let mut out = vec![];
        let lot = Lot::new(cell + 0.5);
        let key = ((cell.x as i32 + 900) * 331 + cell.y as i32 + 900).unsigned_abs() as usize * 11;
        // Blades of each clump: how many clumps, how tall, and their two colors.
        let (many, tall, colors) = match home.habitat.haunt {
            Camp => (0.25, 0.3, [0x5f6a38, 0x8d7b45]),
            Den => (0.9, 0.42, [0x55713c, 0x7c8a4a]),
            Range => (0.42, 0.42, [0xa98a5e, 0xc9b184]),
            Nest => (0.8, 0.4, [0x4a5a3c, 0x93a08c]),
            Glade => (2.6, 0.62, [0x7f9c42, 0xc9b45a]),
            Crag => (0.5, 0.26, [0x7b8450, 0xa39a68]),
            Graze => (1.7, 0.17, [0x8a9a48, 0xb3a45c]),
            Graves => (0.8, 0.44, [0x6d6a50, 0x9a8d68]),
            Court => (1.1, 0.4, [0x5a1f2c, 0x8c2f38]),
            Howl => (1.8, 0.52, [0x7d93a0, 0xb9c4c0]),
            Wallow => (1.9, 0.78, [0x65703a, 0x98914e]),
            Scrape => (0., 0., [0; 2]),
        };
        let bare = moss < -0.3;
        for n in 0..3 {
            let k = key + n * 23;
            let p = cell + vec2(rand(k), rand(k + 1));
            let thick = noise(p * 0.42 + 17.);
            let share = (many - n as f32) * (0.35 + 1.3 * thick) * if bare { 0.12 } else { 1. };
            if rand(k + 2) > share || lot.open(p) < 0.25 || TERRAIN.trail(p) < 0.2 {
                continue;
            }
            if TERRAIN.shore(p) > -0.3 || TERRAIN.soil(p).height > 0.001 {
                continue;
            }
            let size = tall * (0.62 + 0.6 * rand(k + 3)) * (0.7 + 0.6 * thick);
            let c = rgb(colors[0]).lerp(rgb(colors[1]), rand(k + 4));
            out.push(self.sprig(p, size * 0.6, 1., |f| f.blades(p, size, 6, k, c)));
        }
        let p = cell + vec2(rand(key + 80), rand(key + 81));
        let free = lot.open(p) > 0.4 && TERRAIN.trail(p) > 0.3 && TERRAIN.shore(p) < -0.6;
        let (ferns, flowers, stones) = match home.habitat.haunt {
            Den => (0.34, 0., 0.10),
            Nest => (0.22, 0., 0.02),
            Glade => (0.04, 0.45, 0.),
            Howl => (0.1, 0.12, 0.02),
            Crag => (0., 0.04, 0.30),
            Range => (0., 0., 0.12),
            Camp | Graves | Court => (0., 0., 0.07),
            Scrape => (0., 0., 0.22),
            Graze | Wallow => (0., 0.02, 0.01),
        };
        let luck = rand(key + 82);
        if !free || TERRAIN.soil(p).height > 0.001 {
        } else if luck < stones {
            let stone = rgb(match TERRAIN.area(p) {
                Area::Waste => 0x4a3d42,
                Area::Desert | Area::Beach => 0xb98a5c,
                Area::Tundra => 0x768494,
                _ => PALETTE.stone,
            });
            out.push(self.sprig(p, 0.42, 0., |f| {
                for n in 0..3 {
                    let size = [0.2, 0.11, 0.07][n] * (0.7 + 0.7 * rand(key + n + 90));
                    let q = p + circle(rand(key + 94) * 6.28 + n as f32) * [0., 0.24, 0.29][n];
                    f.cobble(pos(q, 0.), size, size * 0.62, key + n, stone);
                }
            }));
        } else if !bare && luck < stones + flowers {
            out.push(self.sprig(p, 0.35, 1., |f| f.flowers(p, key + 95)));
        } else if !bare && luck < stones + flowers + ferns {
            let size = 0.3 + 0.2 * rand(key + 96);
            out.push(self.sprig(p, size, 1., |f| f.fern(p, size, key)));
        }
        out
    }

    /// A thin sheet of haze, and moths round the lanterns.
    pub(crate) fn air(&mut self) {
        let time = self.time;
        let focus = self.cam.center;
        let far = self.cam.width * 1.1;
        let (height, density) = PALETTE.haze;
        let field = !self.world.wide;
        let at = |x: f32, z: f32| {
            let p = pos(focus + vec2(x, z) * far, height);
            Vertex::new(p, Vec3::ONE.extend(density), 142., 0., 0., 0.)
        };
        let [a, b, c, d] = [at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.)];
        self.fx.extend([a, b, c, a, c, d]);
        let mut lamps: Vec<Vec2> = if field {
            crate::world::field::LANTERNS.to_vec()
        } else {
            crate::terrain::TERRAIN.lanterns.clone()
        };
        lamps.retain(|p| field || p.distance(focus) < far);
        for (i, at) in lamps.into_iter().enumerate() {
            let tall = if field { 0. } else { 0.62 };
            for j in 0..3 {
                let k = i * 7 + j;
                let s = time * (1.5 + 0.7 * rand(k)) + j as f32 * 2.1;
                let r = 0.30 + 0.12 * (s * 1.7).sin();
                let p = pos(
                    at + circle(s) * r,
                    0.78 + tall + 0.16 * (s * 2.3).sin() + 0.1 * j as f32,
                );
                let wing = (time * 14. + k as f32).sin() * 0.030;
                let d = pos(circle(s + 1.5), 0.) * 0.028;
                let w = d.cross(UP) * 1.4;
                let c = color(0xffd9a0, 0.9);
                self.tri([p - d, p + d, p + w + UP * wing], c);
                self.tri(
                    [p - d, p + d, p - w + UP * wing],
                    c * glam::vec4(0.6, 0.6, 0.6, 1.),
                );
            }
        }
    }
}

#[test]
fn nothing_grows_on_the_item_rows_the_start_or_an_item() {
    let mut f = Frame::default();
    f.grounds = true;
    let items = items::layout();
    let mut count = [0; 2];
    for x in -20..20 {
        for z in -20..20 {
            for s in f.plant(vec2(x as f32, z as f32)) {
                let rows = s.at.x > -6.3 && s.at.x < 6.75 && s.at.y > 2.85 && s.at.y < 9.4;
                assert!(!rows, "{}", s.at);
                assert!(s.at.length() > 1.5 && s.at.distance(vec2(0.9, 1.7)) > 1.);
                for v in &s.solid {
                    let p = vec2(v.position[0], v.position[2]);
                    assert!(items.iter().all(|l| l.at.distance(p) > 0.25), "{p}");
                }
                count[usize::from(s.wind > 0.)] += 1;
            }
        }
    }
    assert!(count[0] > 50 && count[1] > 300, "{count:?}");
}

/// The wind of a heal fades out so far that its length is zero though it is not. Grass stays where it is.
#[test]
fn a_wind_too_weak_to_measure_leaves_plants_alone() {
    let p = vec3(0.1, 0.4, 0.05);
    for force in [1e-45, 1e-30, 1e-20, 1e-6, 1e-3, 1.] {
        let bent = bowed(p, vec2(force, -force), 0.3);
        assert!(bent.is_finite(), "{force}: {bent}");
        assert!(force > 1e-3 || bent.distance(p) < 3e-3, "{force}: {bent}");
    }
}
