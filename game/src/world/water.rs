//! The open land one square metre at a time: turf, banks and beaches down to the bed of the river
//! and the sea, the water on top, and what grows there. `terrain.rs` says where everything lies.
use crate::{
    build::land::LAND,
    draw::*,
    sim::{
        land::depth,
        teleport::{FLOOR, rings},
    },
    terrain::{Area, Cliff, Deck, FALLS, Field, Skin, TERRAIN, Tree, to_rim},
    world::ground::{PALETTE, Sprig, noise, outside_tarn, wear},
};
use glam::{Vec2, Vec3, vec2};
use std::{f32::consts::TAU, sync::LazyLock};

/// One square metre of the world as it stays: its plants, its ground and its water.
#[derive(Default)]
pub(crate) struct Plot {
    pub plants: Vec<Sprig>,
    pub still: Vec<Vertex>,
    pub water: Vec<Vertex>,
}

/// What keeps plants away round one square metre.
pub(crate) struct Lot {
    fields: Vec<Field>,
    decks: Vec<Deck>,
    posts: Vec<(Vec2, f32)>,
    cliff: Option<&'static Cliff>,
}
static POSTS: LazyLock<Vec<(Vec2, f32)>> = LazyLock::new(|| {
    let mut all = TERRAIN.posts();
    all.extend(TERRAIN.landmarks.iter().map(|m| (m.at, m.radius() * 0.83)));
    // The horns reach far past the skull.
    let skulls = TERRAIN.landmarks.iter().filter(|m| {
        matches!(m.site, crate::terrain::Site::Local(id, _) if TERRAIN.models[id].name == "waste-skull")
    });
    all.extend(skulls.map(|m| (m.at, 6.6)));
    for c in rings().iter() {
        all.push((c.at, FLOOR));
        let middle = |foot: [Vec2; 8]| foot.iter().sum::<Vec2>() / 8.;
        all.extend(c.stones().map(|foot| (middle(foot), 0.42)));
    }
    all
});
impl Lot {
    pub(crate) fn new(at: Vec2) -> Self {
        let near = |f: &&Field| f.inside(at) > -3.;
        let by = |d: &&Deck| d.a.lerp(d.b, 0.5).distance(at) < d.length() * 0.5 + 3.;
        Self {
            fields: TERRAIN.fields.iter().filter(near).copied().collect(),
            decks: TERRAIN.decks.iter().filter(by).copied().collect(),
            posts: POSTS
                .iter()
                .filter(|(p, r)| p.distance(at) < 3. + r)
                .copied()
                .collect(),
            cliff: TERRAIN.cliffs.iter().find(|c| c.near(at, 3.)),
        }
    }
    /// Zero or less where nothing may grow, then the distance to that open ground.
    pub(crate) fn open(&self, p: Vec2) -> f32 {
        let [_, gravel, mulch, building] = LAND.at(p);
        let mut d = (gravel + 0.1).min(mulch + 0.1).min(building - 0.3);
        d = d.min(-TERRAIN.shore(p) - 0.12);
        for f in &self.fields {
            d = d.min(-f.inside(p) - 0.05);
        }
        for k in &self.decks {
            let at = k.along(p);
            let side = at.y.abs() - k.width / 2.;
            d = d.min(side.max(-at.x).max(at.x - k.length()) - 0.2);
        }
        for (at, r) in &self.posts {
            d = d.min(p.distance(*at) - r);
        }
        self.cliff.map_or(d, |c| d.min(-to_rim(&c.rim, p) - 0.1))
    }
}

/// The bed under the floor of a teleport circle. Deeper the shader would take it for a river.
const BED: f32 = -0.028;
/// Metres from the shore where the bank changes its slope.
const STEPS: [f32; 4] = [-0.40, -0.10, 0.02, 0.20];
fn between(v: f32, at: [f32; 4]) -> f32 {
    if v <= STEPS[0] {
        return at[0];
    }
    for i in 1..4 {
        if v <= STEPS[i] {
            let t = (v - STEPS[i - 1]) / (STEPS[i] - STEPS[i - 1]);
            return at[i - 1] + (at[i] - at[i - 1]) * t;
        }
    }
    at[3]
}
/// Height of the ground: a cut turf edge at the river, a flat beach at the sea.
fn slope(v: f32, salt: f32, rough: f32) -> f32 {
    let deep = -(v * 0.8).clamp(0., 2.);
    let bank = if v > STEPS[3] {
        deep
    } else {
        between(v, [0., 0.012 + 0.034 * rough, -0.026 - 0.02 * rough, -0.16])
    };
    bank + (deep - bank) * salt
}
/// How high the edge of the bank stands, for shadows that fall on it.
pub(crate) fn lip(p: Vec2) -> f32 {
    let v = TERRAIN.shore(p);
    if v <= STEPS[0] {
        return 0.;
    }
    between(v, [0., 0.03, 0.01, 0.])
}
/// What the land is at a whole metre: wood, metres to a field or another bed of earth, stones or
/// dry earth, moss, salt.
fn survey(p: Vec2) -> [f32; 5] {
    let mut wood = 0.;
    for i in 0..9 {
        let d = vec2((i % 3) as f32 - 1., (i / 3) as f32 - 1.) * 2.6;
        let share = TERRAIN.stand(p + d).map_or(0., |w| w.0);
        wood += ((share - 0.10) / 0.5).clamp(0., 1.) / 9.;
    }
    let fields = TERRAIN.fields.iter().map(|f| -f.inside(p));
    let beds = rings().iter().map(|c| p.distance(c.at) - FLOOR);
    let till = fields.chain(beds).fold(4., f32::min).max(-4.);
    let (mut grit, mut moss) = (0f32, 0f32);
    for (skin, at, r) in &TERRAIN.skins {
        let far = p.distance(*at) / r + 0.5 * (noise(p * 0.21 + 3.) - 0.5);
        let some = ((1.12 - far) / 0.5).clamp(0., 1.);
        match skin {
            Skin::Stony => grit = grit.max(some),
            Skin::Dry if grit <= 0. => grit = grit.min(-some),
            Skin::Dry => {}
            Skin::Mossy => moss = moss.max(some),
        }
    }
    let mut worn = 0.;
    if let Some(home) = TERRAIN.habitat(p) {
        let [bare, stones, green] = home.ground(p);
        // On sand the paint of trodden earth looks like soot.
        worn = bare * (1. - 0.85 * TERRAIN.soil(p).drift);
        if stones.abs() > grit.abs() {
            grit = stones;
        }
        moss = moss.max(green);
    }
    let salt = if TERRAIN.shore(p) > -9. {
        TERRAIN.salt(p)
    } else {
        0.
    };
    // Sand and forest, like trails and moss, share a channel on the ground mesh.
    let soil = TERRAIN.soil(p);
    [
        wood * (1. - soil.drift) - soil.drift,
        till,
        grit,
        if soil.trail.max(worn) > 0.05 {
            -soil.trail.max(worn)
        } else {
            moss
        },
        salt,
    ]
}
/// The part of a triangle with its value between `low` and `high`.
fn band(shape: &[(Vec2, f32)], low: f32, high: f32) -> Vec<(Vec2, f32)> {
    let cut = |shape: &[(Vec2, f32)], at: f32, sign: f32| {
        let mut out = Vec::with_capacity(shape.len() + 1);
        for (i, &(p, v)) in shape.iter().enumerate() {
            let (q, w) = shape[(i + 1) % shape.len()];
            let (a, b) = ((v - at) * sign, (w - at) * sign);
            if a >= 0. {
                out.push((p, v));
            }
            if (a > 0. && b < 0.) || (a < 0. && b > 0.) {
                out.push((p.lerp(q, a / (a - b)), at));
            }
        }
        out
    };
    cut(&cut(shape, low, 1.), high, -1.)
}

fn between_corners(corners: &[[f32; 5]; 4], p: Vec2) -> [f32; 6] {
    let f = p - p.floor();
    let mut out = [0.; 5];
    for (i, some) in corners.iter().enumerate() {
        let d = vec2((i % 2) as f32, (i / 2) as f32);
        let share = (1. - d + (2. * d - 1.) * f).element_product();
        for k in 0..5 {
            out[k] += some[k] * share;
        }
    }
    [TERRAIN.shore(p), out[4], out[0], out[1], out[2], out[3]]
}
/// Two areas and the share of the second as one number, which `landscape_vertex` in ink.wgsl takes
/// apart again.
fn blend_of(first: Area, second: Area, share: u8) -> f32 {
    f32::from(first as u8) + 9. * f32::from(second as u8) + 81. * f32::from(share)
}
fn soil_of(p: Vec3, lay: [f32; 6], blend: Option<f32>, kind: f32, dirt: f32) -> Vertex {
    let [shore, salt, wood, till, grit, moss] = lay;
    let color = glam::vec4(shore.clamp(-12., 12.), salt, wood, till);
    let own = TERRAIN.area(flat(p));
    let burnt = blend.is_some_and(|b| (b as i32 / 9) % 9 == Area::Waste as i32 && b >= 81.);
    let grit = if own == Area::Waste || burnt {
        crate::terrain::lava(flat(p)).clamp(-6., 3.)
    } else {
        grit
    };
    Vertex::new(
        p,
        color,
        kind,
        2. * blend.unwrap_or(blend_of(own, own, 0)) + dirt,
        grit,
        moss,
    )
}

impl Frame {
    /// The land at a place as the shader reads it: metres from the shore, salt, wood, metres to
    /// a field, stones or dry earth, and moss.
    pub(crate) fn lay(&mut self, p: Vec2) -> [f32; 6] {
        let corners = self.corners(p.floor());
        between_corners(&corners, p)
    }
    /// What the land is at the four corners of a square metre.
    fn corners(&mut self, cell: Vec2) -> [[f32; 5]; 4] {
        std::array::from_fn(|i| {
            let at = cell + vec2((i % 2) as f32, (i / 2) as f32);
            let id = (at.x as i32, at.y as i32);
            *self.world.lay.entry(id).or_insert_with(|| survey(at))
        })
    }
    /// How the areas meet here, to the nearest metre. None where they do not blend.
    fn blend(&mut self, p: Vec2) -> Option<f32> {
        if TERRAIN.area(p) == Area::Desert {
            return None;
        }
        let at = p.round();
        let id = (at.x as i32, at.y as i32);
        *(self.world.blend.entry(id))
            .or_insert_with(|| TERRAIN.paint(at).map(|(a, b, share)| blend_of(a, b, share)))
    }
    /// A corner of the ground: `dirt` bares the earth under the turf.
    pub(crate) fn soil(&mut self, p: Vec3, kind: f32, dirt: f32) -> Vertex {
        let (lay, blend) = (self.lay(flat(p)), self.blend(flat(p)));
        soil_of(p, lay, blend, kind, dirt)
    }
    /// Shadows on open land take on the ground they lie on.
    pub(crate) fn settle(&mut self, first: usize) {
        if !self.world.wide || self.underground {
            return;
        }
        // A shadow has many corners on the same square metre, so each square is looked up once.
        let mut known = (Vec2::INFINITY, [[0.; 5]; 4]);
        for i in first..self.solid.len() {
            let ink = self.solid[i].ink;
            let (kind, dirt) = match ink[2] {
                14. => (150., 0.),
                145. => (151., ink[0]),
                _ => continue,
            };
            // In a fan of triangles two corners of three have just been there.
            let twin = [2, 3].into_iter().find_map(|back| {
                let v = self.solid[first..i].iter().rev().nth(back - 1)?;
                (kind == 150. && v.ink[2] == 150. && v.position == self.solid[i].position)
                    .then_some(*v)
            });
            if let Some(v) = twin {
                self.solid[i] = v;
                continue;
            }
            let p = Vec3::from_array(self.solid[i].position);
            let cell = flat(p).floor();
            if cell != known.0 {
                known = (cell, self.corners(cell));
            }
            let blend = self.blend(flat(p));
            self.solid[i] = soil_of(p, between_corners(&known.1, flat(p)), blend, kind, dirt);
        }
    }

    /// One square metre of the training field or the world.
    pub(crate) fn plot(&mut self, cell: Vec2) -> Plot {
        if self.world.wide && (TERRAIN.sky(cell) || TERRAIN.ocean(cell + 0.5) > FALLS + 4.) {
            return Plot::default();
        }
        let mut plants = self.plant(cell);
        if !self.world.wide {
            return Plot {
                plants,
                ..Plot::default()
            };
        }
        self.wildlife(cell, &mut plants);
        self.crops(cell, &mut plants);
        let first = self.solid.len();
        for s in &mut plants {
            self.solid.append(&mut s.solid);
            self.settle(first);
            s.solid = self.solid.split_off(first);
        }
        self.floor(cell);
        let still = self.solid.split_off(first);
        let from = self.fx.len();
        self.surface(cell);
        Plot {
            plants,
            still,
            water: self.fx.split_off(from),
        }
    }
    /// The flags of a teleport circle lie in a bed of earth, level with the turf. `survey` bares it.
    fn paved(&mut self, cell: Vec2, middle: Vec2) {
        for n in 0..16 {
            let from = cell + 0.25 * vec2((n % 4) as f32, (n / 4) as f32);
            let quad = [
                vec2(0., 0.),
                vec2(0.25, 0.),
                vec2(0.25, 0.25),
                vec2(0., 0.25),
            ]
            .map(|d| {
                let deep = (FLOOR - middle.distance(from + d)) / 0.25;
                self.soil(pos(from + d, BED * deep.clamp(0., 1.)), 149., 0.)
            });
            self.solid.extend([0, 1, 2, 0, 2, 3].map(|i| quad[i]));
        }
    }
    /// Ground and bed.
    fn floor(&mut self, cell: Vec2) {
        use crate::terrain::cave;
        if TERRAIN.pit.as_ref().is_some_and(|b| b.hides(cell)) {
            return;
        }
        if cave::mouths().any(|m| (cave::top(m) - cell).abs().max_element() < 5.) {
            for i in 0..16 {
                let low = cell + vec2((i % 4) as f32, (i / 4) as f32) * 0.25;
                if cave::ramp(low + 0.125).is_some() {
                    continue;
                }
                let quad = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|d| {
                    let p = low + d * 0.25;
                    self.soil(pos(p, TERRAIN.soil(p).height - TERRAIN.depth(p)), 149., 0.)
                });
                self.solid.extend([0, 1, 2, 0, 2, 3].map(|i| quad[i]));
            }
            return;
        }
        let near = |c: &&crate::sim::teleport::Circle| c.at.distance(cell + 0.5) < FLOOR + 1.;
        if let Some(c) = rings().iter().find(near) {
            return self.paved(cell, c.at);
        }
        let corners = [vec2(0., 0.), vec2(1., 0.), vec2(1., 1.), vec2(0., 1.)];
        let far = corners.map(|d| TERRAIN.shore(cell + d));
        let (low, high) = far
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        if high < -0.95 || low > 1.2 {
            let kind = if low > 0. { 148. } else { 149. };
            let quad = corners.map(|d| {
                let drop = (TERRAIN.ocean(cell + d) - FALLS + 0.25).max(0.);
                let y = TERRAIN.soil(cell + d).height - TERRAIN.depth(cell + d) - 5. * drop * drop;
                self.soil(pos(cell + d, y), kind, 0.)
            });
            for i in [0, 1, 2, 0, 2, 3] {
                self.solid.push(quad[i]);
            }
            return;
        }
        for n in 0..4 {
            let from = cell + 0.5 * vec2((n % 2) as f32, (n / 2) as f32);
            let quad = corners.map(|d| {
                let p = from + d * 0.5;
                (p, TERRAIN.shore(p))
            });
            for [a, b, c] in [[0, 1, 2], [0, 2, 3]] {
                let face = [quad[a], quad[b], quad[c]];
                let edges = [f32::MIN, STEPS[0], STEPS[1], STEPS[2], STEPS[3], f32::MAX];
                for (i, w) in edges.windows(2).enumerate() {
                    let part = band(&face, w[0], w[1]);
                    if part.len() < 3 {
                        continue;
                    }
                    let ring: Vec<Vertex> = part
                        .into_iter()
                        .map(|(p, v)| {
                            let salt = self.lay(p)[1];
                            let rough = noise(p * 2.3 + 40.);
                            let dirt = between(v, [0., 0.12, 0.9, 1.]) * (1. - salt);
                            let kind = [149., 151., 151., 151., 148.][i];
                            let v = if v > 0.4 { TERRAIN.sounding(p) } else { v };
                            self.soil(pos(p, slope(v, salt, rough)), kind, dirt)
                        })
                        .collect();
                    for k in 2..ring.len() {
                        self.solid.extend([ring[0], ring[k - 1], ring[k]]);
                    }
                }
            }
        }
    }
    /// The water over it. The shader cuts it along the shoreline.
    fn surface(&mut self, cell: Vec2) {
        let corners = [vec2(0., 0.), vec2(1., 0.), vec2(1., 1.), vec2(0., 1.)];
        let far = corners.map(|d| TERRAIN.shore(cell + d));
        if far.iter().all(|v| *v < -0.9) {
            return;
        }
        let parts = if far.iter().all(|v| *v > 1.2) { 1 } else { 2 };
        let size = 1. / parts as f32;
        for n in 0..parts * parts {
            let from = cell + size * vec2((n % parts) as f32, (n / parts) as f32);
            if parts == 2
                && corners
                    .iter()
                    .all(|d| TERRAIN.shore(from + *d * size) < -0.7)
            {
                continue;
            }
            let quad = corners.map(|d| {
                let p = from + d * size;
                let salt = self.lay(p)[1];
                let still = salt == 0. && TERRAIN.by_pool(p);
                let flow = if still || salt == 1. {
                    p
                } else {
                    TERRAIN.stream(p)
                };
                let color = glam::vec4(
                    TERRAIN.shore(p),
                    if still { -1. } else { salt },
                    flow.x,
                    flow.y,
                );
                let own = TERRAIN.area(p);
                let sea = TERRAIN.ocean(p);
                let drop = (sea - FALLS).max(0.);
                let top = 0.012 * salt - 4.5 * drop * drop;
                Vertex::new(
                    pos(p, top),
                    color,
                    147.,
                    2. * self.blend(p).unwrap_or(blend_of(own, own, 0)),
                    sea,
                    if still { 0. } else { TERRAIN.shoal(p) },
                )
            });
            for i in [0, 1, 2, 0, 2, 3] {
                self.fx.push(quad[i]);
            }
        }
    }

    /// What grows and lies on this square metre besides turf: at the water, under trees and in
    /// the yards.
    fn wildlife(&mut self, cell: Vec2, out: &mut Vec<Sprig>) {
        if crate::terrain::cave::ramp(cell + 0.5).is_some() {
            return;
        }
        let look = &PALETTE;
        let key = ((cell.x as i32 + 200) * 311 + cell.y as i32 + 200).unsigned_abs() as usize * 13;
        let at = |k: usize| cell + vec2(rand(key + k), rand(key + k + 700));
        let lot = Lot::new(cell + 0.5);
        let [_, salt, wood, till, grit, moss] = self.lay(cell + 0.5);
        let shore = TERRAIN.shore(cell + 0.5);
        let district = TERRAIN.area(cell + 0.5);
        if TERRAIN.ocean(cell + 0.5) > 10. {
            return;
        }
        if matches!(district, Area::Tundra | Area::Waste) {
            let p = at(125);
            // The dragon keeps its floor clear.
            if (TERRAIN.pit.as_ref()).is_some_and(|b| b.inside(p)) {
                return;
            }
            if rand(key) < 0.13 && moss > -0.33 && lot.open(p) > 0.34 {
                let ash = district == Area::Waste;
                let c = if ash { rgb(0x504043) } else { rgb(0x768494) };
                let size = 0.05 + 0.28 * rand(key + 86).powi(3);
                out.push(self.sprig(p, size, 0., |f| {
                    for (i, scale) in [1., 0.48, 0.31].into_iter().enumerate() {
                        let q = p + circle(rand(key + i + 30) * TAU) * (i as f32 * size);
                        let s = size * scale;
                        f.cobble(
                            // `sprig` lifts it by the hill.
                            pos(q, TERRAIN.soil(q).height - TERRAIN.hill(p)),
                            s,
                            s * 0.66,
                            key + i,
                            c * (0.55 + 0.52 * rand(key + i + 94)),
                        );
                    }
                }));
            }
            return;
        }
        if wood < -0.1 && shore < -2.2 {
            let p = at(111);
            if rand(key) < 0.06 && moss > -0.25 && lot.open(p) > 0.5 {
                let size = 0.036 + 0.15 * rand(key + 41).powi(3);
                let foot = pos(p, TERRAIN.soil(p).height);
                let c = rgb(0x9a643f).lerp(rgb(0xe8ba81), rand(key + 43));
                out.push(self.sprig(p, size, 0., |f| {
                    f.cobble(foot, size, size * 0.76, key, c);
                    let q = p + circle(rand(key + 56) * TAU) * (size + 0.16);
                    f.cobble(
                        pos(q, TERRAIN.soil(q).height),
                        size * 0.6,
                        size * 0.35,
                        key + 7,
                        c * 0.72,
                    );
                }));
            }
            return;
        }
        let grey = |k: usize| rgb(look.stone).lerp(rgb(0x5d6672), 0.8 * rand(k));
        let bridge = |p: Vec2, room: f32| {
            TERRAIN.decks.iter().any(|d| {
                let at = d.along(p);
                at.y.abs() < d.width / 2. + room && at.x > -room && at.x < d.length() + room
            })
        };
        let river = salt < 0.35;
        // Reeds stand in groups along the river, thick in some bends and gone in others.
        let group = noise(cell * 0.17 + 61.);
        if river && (-1.2..1.6).contains(&shore) && group > 0.50 && TERRAIN.shoal(cell + 0.5) < 0.4
        {
            for n in 0..3 {
                let p = at(n * 5 + 20);
                let v = TERRAIN.shore(p);
                if (-0.12..0.75).contains(&v)
                    && rand(key + n + 30) < (group - 0.46) * 5.
                    && !bridge(p, 0.5)
                {
                    out.push(self.sprig(p, 0.3, 1., |f| f.reeds(p, key % 97 + n)));
                }
            }
        }
        // Sedge leans over the bank.
        if river && (-2.2..0.6).contains(&shore) {
            for n in 0..5 {
                let p = at(n * 5 + 50);
                let v = TERRAIN.shore(p);
                if (-1.1..-0.12).contains(&v)
                    && rand(key + n + 60) < 0.16 + 0.75 * (noise(p * 0.5 + 9.) - 0.35)
                    && !bridge(p, 0.35)
                    && wear(p) > 0.9
                {
                    let size = 0.20 + 0.26 * rand(key + n + 70);
                    let c = rgb(look.grass[0]).lerp(rgb(0x6d7a4c), rand(key + n + 71));
                    out.push(self.sprig(p, size * 0.6, 1., |f| f.blades(p, size, 7, key + n, c)));
                }
            }
        }
        // Stones settle where the bank meets the water, a few large ones among many small.
        if (-0.9..0.9).contains(&shore) {
            let many = noise(cell * 0.29 + 17.);
            for n in 0..4 {
                let p = at(n * 7 + 90);
                let v = TERRAIN.shore(p);
                let range = if river { -0.32..0.5 } else { -0.9..0.7 };
                if range.contains(&v) && rand(key + n + 95) < (many - 0.32) * 1.7 {
                    let size = 0.07 + 0.30 * rand(key + n + 96).powi(3) + 0.05 * many;
                    let root = pos(p, slope(v, salt, 0.5));
                    let tint = grey(key + n) * if v > -0.1 { 0.72 } else { 0.95 };
                    let height = size * (0.45 + 0.35 * rand(key + n + 97)) + v.clamp(0., 0.3) * 0.5;
                    out.push(
                        self.sprig(p, size, 0., |f| f.cobble(root, size, height, key + n, tint)),
                    );
                }
            }
        }
        // The stones of a ford look out of the rapids.
        if river && shore > 0.2 && TERRAIN.shoal(cell + 0.5) > 0.3 {
            for n in 0..2 {
                let p = at(n * 7 + 300);
                if rand(key + n + 305) < 0.13 && TERRAIN.shoal(p) > 0.9 {
                    let size = 0.13 + 0.32 * rand(key + n + 306).powi(2);
                    let height = depth(p) + 0.03 + 0.12 * rand(key + n + 307);
                    let tint = grey(key + n + 308) * 0.86;
                    out.push(self.sprig(p, size, 0., |f| {
                        f.cobble(pos(p, -depth(p)), size, height, key + n, tint)
                    }));
                }
            }
        }
        // Families of stones, weed and lilies in the slow water near the banks.
        if shore > 0.5 && TERRAIN.shoal(cell + 0.5) < 0.2 {
            let p = at(130);
            if rand(key + 131) < if river { 0.10 } else { 0.05 } && !bridge(p, 0.6) {
                let tint = grey(key) * 1.1;
                let size = 0.12 + 0.26 * rand(key + 132);
                out.push(self.sprig(p, size, 0., |f| {
                    for n in 0..3 {
                        let q = p + circle(n as f32 * 2.1 + key as f32) * [0., 0.36, 0.44][n];
                        let size = size * [1., 0.6, 0.4][n];
                        f.cobble(pos(q, -depth(q)), size, size * 0.6, key + n * 9, tint);
                    }
                }));
            }
            if river && noise(cell * 0.21 + 83.) > 0.60 && shore < 3. {
                for n in 0..2 {
                    let p = at(n * 3 + 140);
                    out.push(self.sprig(p, 0., 0., |f| f.pond_weed(p, key + n * 29)));
                }
            }
            if river
                && (0.7..2.3).contains(&shore)
                && noise(cell * 0.19 + 131.) > 0.66
                && !bridge(cell + 0.5, 1.)
            {
                let p = cell + 0.3 + 0.4 * vec2(rand(key + 150), rand(key + 151));
                out.push(self.sprig(p, 0., 0., |f| f.pads(p, key)));
            }
        }
        // The beach: driftwood, shells and hard grass at the back of it.
        if !river && (-6.5..-0.3).contains(&shore) {
            let p = at(160);
            let v = TERRAIN.shore(p);
            if lot.open(p) > 0.25 && wear(p) > 1. {
                if (-3.0..-0.9).contains(&v) && rand(key + 161) < 0.022 {
                    out.push(self.sprig(p, 0.6, 0., |f| f.driftwood(p, key)));
                } else if (-6.5..-2.6).contains(&v) && noise(p * 0.45 + 71.) > 0.52 {
                    let size = 0.26 + 0.28 * rand(key + 162);
                    let c = rgb(0x5f6a52).lerp(rgb(0x9a8f66), rand(key + 163));
                    out.push(self.sprig(p, size * 0.6, 1., |f| f.blades(p, size, 9, key, c)));
                } else if rand(key + 164) < 0.16 {
                    let size = 0.03 + 0.07 * rand(key + 165);
                    let tint = grey(key + 1).lerp(rgb(0xb8a892), 0.5 * rand(key + 166));
                    out.push(self.sprig(p, size, 0., |f| {
                        f.cobble(pos(p, 0.), size, size * 0.5, key, tint)
                    }));
                }
            }
        }
        // Deep wood: ferns in companies, mossy stones, dead twigs, cones and old leaves.
        if wood > 0.05 && shore < -0.5 {
            let damp = noise(cell * 0.23 + 47.);
            for n in 0..3 {
                let p = at(n * 5 + 200);
                if lot.open(p) < 0.15 || wear(p) < 1.05 || outside_tarn(p) < 1.1 {
                    continue;
                }
                let k = key + n * 37 + 210;
                let chance = rand(k);
                if chance < wood * (damp - 0.40) * 1.5 {
                    let size = 0.26 + 0.22 * rand(k + 1);
                    out.push(self.sprig(p, size, 1., |f| f.fern(p, size, k)));
                } else if chance > 1. - 0.10 * wood {
                    let size = 0.10 + 0.24 * rand(k + 2).powi(2);
                    let tint = grey(k).lerp(rgb(0x4d6544), 0.65);
                    out.push(self.sprig(p, size, 0., |f| {
                        f.cobble(pos(p, 0.), size, size * 0.62, k, tint)
                    }));
                } else if chance > 1. - 0.24 * wood {
                    out.push(self.sprig(p, 0.2, 0., |f| f.twig(p, k)));
                }
            }
        }
        // Birches drop gold round their feet.
        if TERRAIN
            .stand(cell + 0.5)
            .is_some_and(|(share, trees)| share > 0.3 && trees.contains(&Tree::Gold))
        {
            for n in 0..5 {
                let p = at(n * 3 + 260);
                if lot.open(p) > 0.1 && noise(p * 0.4 + 23.) > 0.46 && rand(key + n + 270) < 0.6 {
                    let c = rgb([0xb8863c, 0xa86a3c, 0x8f6a35][(key + n) % 3]);
                    out.push(self.sprig(p, 0.08, 0., |f| f.old_leaf(p, key + n, c)));
                }
            }
        }
        let p = at(300);
        if lot.open(p) < 0.2 || wear(p) < 0.95 || shore > -0.6 {
            return;
        }
        // Stones and chippings in the mine yard, straw on the farms, moss and flowers at the abbey.
        if grit > 0.2 && rand(key + 301) < 0.55 * grit {
            let size = 0.05 + 0.20 * rand(key + 302).powi(3);
            let tint = grey(key + 3) * 0.9;
            out.push(self.sprig(p, size, 0., |f| {
                f.cobble(pos(p, 0.), size, size * 0.6, key, tint);
                let q = p + circle(key as f32) * (size + 0.09);
                f.cobble(pos(q, 0.), size * 0.5, size * 0.3, key + 3, tint * 1.1);
            }));
        }
        if grit < -0.2 && rand(key + 303) < -0.75 * grit {
            let size = 0.16 + 0.20 * rand(key + 304);
            let c = rgb(0x7d7650).lerp(rgb(0xa39464), rand(key + 305));
            out.push(self.sprig(p, size * 0.6, 1., |f| f.blades(p, size, 8, key, c)));
        }
        if moss > 0.2 {
            if rand(key + 306) < 0.13 * moss {
                let size = 0.10 + 0.22 * rand(key + 307);
                let tint = rgb(0x5d6b4c).lerp(grey(key), 0.4);
                out.push(self.sprig(p, size, 0., |f| {
                    f.cobble(pos(p, 0.), size, size * 0.55, key, tint)
                }));
            } else if rand(key + 308) < 0.16 * moss {
                out.push(self.sprig(p, 0.35, 1., |f| f.flowers(p, key)));
            } else if rand(key + 309) < 0.30 * moss {
                out.push(self.sprig(p, 0.3, 1., |f| f.fern(p, 0.27, key)));
            }
        }
        // Long grass and weeds are left standing along the fields.
        if (0.05..0.9).contains(&till) && rand(key + 310) < 0.75 {
            let size = 0.28 + 0.24 * rand(key + 311);
            let c = rgb(look.grass[1]).lerp(rgb(0x8f8656), 0.7 * rand(key + 312));
            out.push(self.sprig(p, size * 0.6, 1., |f| f.blades(p, size, 9, key, c)));
        }
        // Fallen apples lie under the fruit trees.
        if TERRAIN.orchard.iter().any(|t| t.distance(p) < 1.7) {
            for n in 0..2 {
                let q = at(320 + n);
                if rand(key + 322 + n) < 0.45 && lot.open(q) > 0. {
                    let c = rgb([0x9c2f24, 0x8a4a26][n]);
                    out.push(
                        self.sprig(q, 0.06, 0., |f| f.apple(pos(q, 0.045), 0.055, key + n, c)),
                    );
                }
            }
        }
    }
    /// A small round fruit of eight faces.
    pub(crate) fn apple(&mut self, at: Vec3, r: f32, key: usize, c: Vec3) {
        let rim = |k: usize| at + pos(circle(k as f32 * TAU / 4. + key as f32), 0.) * r;
        for k in 0..4 {
            self.face(
                [rim(k), at + UP * r, rim(k + 1)],
                c * (0.9 + 0.2 * rand(key + k)),
                1.,
            );
            self.face([rim(k), rim(k + 1), at - UP * r], c * 0.6, 1.);
        }
        if at.y < 0.3 {
            self.shadow([rim(0), rim(1), rim(2)]);
            self.shadow([rim(0), rim(2), rim(3)]);
        }
    }
    fn old_leaf(&mut self, p: Vec2, key: usize, c: Vec3) {
        let d = pos(circle(rand(key) * TAU), 0.) * (0.045 + 0.035 * rand(key + 3));
        let w = d.cross(UP) * 0.5;
        let p = pos(p, 0.012);
        self.sheet([p - d, p + w, p + d], [c; 3], [0.; 3]);
        self.sheet([p - d, p - w + UP * 0.015, p + d], [c * 0.55; 3], [0.; 3]);
    }
    fn twig(&mut self, p: Vec2, key: usize) {
        let d = pos(circle(rand(key + 1) * TAU), 0.);
        let long = 0.22 + 0.5 * rand(key + 2);
        let c = rgb(0x5b483a).lerp(rgb(0x6f6256), rand(key + 3));
        let (a, b) = (
            pos(p, 0.02) - d * long * 0.5,
            pos(p, 0.045) + d * long * 0.5,
        );
        self.stick(a, b, 0.022, 0.010, c);
        let fork = a.lerp(b, 0.55);
        let side = d.cross(UP) * if key % 2 == 0 { 1. } else { -1. };
        self.stick(
            fork,
            fork + (d + side) * long * 0.22 + UP * 0.03,
            0.013,
            0.006,
            c,
        );
    }
    fn driftwood(&mut self, p: Vec2, key: usize) {
        let d = pos(circle(rand(key + 1) * TAU), 0.);
        let long = 0.7 + 0.9 * rand(key + 2);
        let c = rgb(0x8d8174).lerp(rgb(0x6d6259), rand(key + 3));
        let a = pos(p, 0.05) - d * long * 0.5;
        let b = pos(p, 0.09) + d * long * 0.5;
        self.log(a, b, 0.085, 0.045, c);
        let fork = a.lerp(b, 0.6);
        let side = d.cross(UP);
        self.stick(
            fork,
            fork + (d * 0.6 + side) * long * 0.3 + UP * 0.12,
            0.035,
            0.012,
            c,
        );
    }
    /// A three-sided stick, for twigs and thin rails.
    pub(crate) fn stick(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, c: Vec3) {
        let dir = (b - a).normalize_or(UP);
        let right = dir.any_orthonormal_vector();
        let other = dir.cross(right);
        let rim = |k: usize| {
            let t = circle(k as f32 * TAU / 3. + 0.5);
            right * t.x + other * t.y
        };
        for k in 0..3 {
            let (m, n) = (rim(k), rim(k + 1));
            self.face([a + m * r, b + m * s, b + n * s], c, 1.);
            self.face([a + m * r, b + n * s, a + n * r], c, 1.);
        }
        let w = flat(b - a).perp().normalize_or_zero();
        let (m, n) = (pos(w * r, 0.), pos(w * s, 0.));
        self.shadow([a - m, a + m, b + n]);
        self.shadow([a - m, b + n, b - n]);
    }
    /// A company of floating leaves, sometimes with a bud.
    fn pads(&mut self, at: Vec2, key: usize) {
        let look = &PALETTE;
        for i in 0..3 + key % 3 {
            let k = key + i * 17;
            let p = at + circle(i as f32 * 2.4 + rand(k)) * 0.30 * (i as f32).sqrt();
            let center = pos(p, 0.018 + 0.004 * i as f32);
            let shade = rgb(look.weed[1]).lerp(rgb(look.grass[2]), 0.5 * rand(k + 7));
            let r = 0.13 + 0.14 * rand(k + 1);
            let rim = |j: usize| {
                center
                    + pos(circle(k as f32 + j as f32 * TAU / 9.), 0.) * r
                    + UP * 0.010 * (j % 2) as f32
            };
            for j in 0..8 {
                let c = shade * (0.74 + rand(k + j) * 0.36);
                self.sheet([center, rim(j), rim(j + 1)], [c * 0.8, c, c], [0.; 3]);
            }
            for j in [0, 3, 6] {
                self.shadow([center, rim(j), rim(j + 2)]);
            }
            if i == 0 && key % 5 < 2 {
                let petal = rgb(look.petal).lerp(rgb(0xf09aa8), 0.4);
                for j in 0..6 {
                    let d = pos(circle(j as f32 * TAU / 6.), 0.);
                    let side = d.cross(UP) * 0.034;
                    let tip = center + d * 0.10 + UP * 0.07;
                    let mid = center + d * 0.06 + UP * 0.02;
                    self.sheet(
                        [center, mid - side, tip],
                        [petal * 0.7, petal * 0.8, petal],
                        [0.; 3],
                    );
                    self.sheet(
                        [center, mid + side, tip],
                        [petal * 0.8, petal, petal],
                        [0.; 3],
                    );
                }
            }
        }
    }
}
