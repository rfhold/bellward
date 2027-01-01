//! Everything of the open world that has its place in `terrain.rs`: cliffs, bridges, docks, boats,
//! fences, benches, scarecrows and lamps. Each is built when it is first seen and then kept.
use crate::{
    draw::*,
    sim::Snapshot,
    terrain::TERRAIN,
    world::{ground::PALETTE, kept::Patch},
};
use glam::{Vec2, Vec3, vec2, vec3};
use std::{f32::consts::TAU, sync::LazyLock};

#[derive(Clone, Copy, Debug)]
pub(crate) enum What {
    /// A piece of cliff wall: which cliff, and the first of its columns.
    Wall(usize, usize),
    /// Four by four metres of turf on top of a cliff.
    Top(usize, Vec2),
    Adit(Vec2, Vec2),
    /// The lower or the upper wall of the pit, and the first of its pieces.
    Bowl(usize, usize),
    Claw(usize),
    Cooling(usize),
    Deck(usize),
    /// Which fence, and which of its rails.
    Fence(usize, usize),
    Bench(usize),
    Scarecrow(usize),
    #[cfg(feature = "native")]
    Circle(usize),
    #[cfg(feature = "native")]
    Landmark(usize),
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    pub what: What,
    pub at: Vec2,
    pub reach: f32,
    pub tall: f32,
}
pub(crate) static PLACES: LazyLock<Vec<Place>> = LazyLock::new(|| {
    let mut out = crate::world::cliff::places();
    out.extend(crate::world::pit::places());
    let mut add = |what, at, reach, tall| {
        out.push(Place {
            what,
            at,
            reach,
            tall,
        })
    };
    for (i, d) in TERRAIN.decks.iter().enumerate() {
        add(
            What::Deck(i),
            d.a.lerp(d.b, 0.5),
            d.length() / 2. + 1.5,
            2.6,
        );
    }
    for (i, f) in TERRAIN.fences.iter().enumerate() {
        for (j, w) in f.windows(2).enumerate() {
            add(
                What::Fence(i, j),
                w[0].lerp(w[1], 0.5),
                w[0].distance(w[1]) / 2. + 0.5,
                1.3,
            );
        }
    }
    for (i, (at, _)) in TERRAIN.benches.iter().enumerate() {
        add(What::Bench(i), *at, 1.2, 1.);
    }
    for (i, at) in TERRAIN.scarecrows.iter().enumerate() {
        add(What::Scarecrow(i), *at, 1.2, 2.4);
    }
    #[cfg(feature = "native")]
    for (i, c) in crate::sim::teleport::rings().iter().enumerate() {
        add(What::Circle(i), c.at, 4., 1.3);
    }
    #[cfg(feature = "native")]
    for (i, m) in TERRAIN.landmarks.iter().enumerate() {
        // `isle/land.rs` draws those of the sky, in the light of day.
        if TERRAIN.sky(m.at) {
            continue;
        }
        let tall = match m.site {
            crate::terrain::Site::Local(id, _) => TERRAIN.models[id].height,
            _ => 6.,
        };
        add(What::Landmark(i), m.at, m.radius() + 2., tall * m.size);
    }
    out
});

/// Lamps on posts that give light where the list of a building's lamps does not carry them.
const LIT: usize = 6;

impl Frame {
    /// The fixed parts of the world, and its boats and lamps.
    pub(crate) fn features(&mut self, state: &Snapshot) {
        let focus = self.cam.center;
        let mut built = std::mem::take(&mut self.world.built);
        for (i, p) in PLACES.iter().enumerate() {
            if focus.distance_squared(p.at) > (60. + p.reach).powi(2)
                || !self.shows(p.at, p.reach, p.tall)
            {
                continue;
            }
            let patch = built.entry(i).or_insert_with(|| self.build(*p));
            self.patch(state, patch);
        }
        if built.len() > 400 {
            let near = self.near(80.);
            let kept = &mut self.kept;
            built.retain(|i, patch| {
                let stays = near(PLACES[*i].at);
                if !stays {
                    kept.drop(patch.sent.take().map(|s| s.0));
                }
                stays
            });
        }
        self.world.built = built;
        self.ripples(state);
        self.boats();
        self.lamps();
    }
    pub(crate) fn build(&mut self, p: Place) -> Patch {
        let first = self.solid.len();
        let mut plants = vec![];
        match p.what {
            What::Wall(cliff, from) => self.cliff_wall(cliff, from),
            What::Top(cliff, at) => plants = self.cliff_top(cliff, at),
            What::Adit(at, out) => self.adit(at, out),
            What::Bowl(wall, from) => self.bowl(wall, from),
            What::Claw(i) => self.claw(TERRAIN.claws[i], i),
            What::Cooling(i) => self.cooling(&TERRAIN.cooling[i], i),
            What::Deck(i) => self.deck(&TERRAIN.decks[i], i),
            What::Fence(i, j) => self.fence(i, j),
            What::Bench(i) => self.bench(i),
            What::Scarecrow(i) => self.scarecrow(TERRAIN.scarecrows[i], i),
            #[cfg(feature = "native")]
            What::Circle(i) => self.rune_stones(i),
            #[cfg(feature = "native")]
            What::Landmark(i) => self.landmark(TERRAIN.landmarks[i]),
        }
        let foot = match p.what {
            #[cfg(feature = "native")]
            What::Landmark(i) => TERRAIN.landmarks[i].foot(),
            What::Bench(_) | What::Scarecrow(_) => TERRAIN.rest(p.at, 0.25),
            _ => 0.,
        };
        if foot > 0. {
            self.raise(first, foot);
        } else if matches!(p.what, What::Fence(..)) && TERRAIN.hill(p.at) > 0. {
            for v in &mut self.solid[first..] {
                v.position[1] += TERRAIN.hill(vec2(v.position[0], v.position[2]));
            }
        }
        self.settle(first);
        Patch::new(self.solid.split_off(first), plants)
    }

    #[cfg(feature = "native")]
    fn landmark(&mut self, m: crate::terrain::Landmark) {
        let turn = glam::Quat::from_rotation_y(m.turn);
        for face in Self::model(m) {
            let p = face.corners.map(|v| pos(m.at, 0.) + turn * v * m.size);
            self.face(p, face.color, 1.);
            if self.faces_light(p) {
                self.shadow(p.map(|v| v.with_y(v.y.max(0.))));
            }
        }
    }
    pub(super) fn model(m: crate::terrain::Landmark) -> &'static [crate::models::Facet] {
        use crate::{models::facets, terrain::Site};
        macro_rules! mesh {
            ($file:literal) => {{
                static PARTS: LazyLock<Vec<crate::models::Facet>> = LazyLock::new(|| {
                    facets(include_bytes!(concat!(
                        "../../assets/world/",
                        $file,
                        ".glb"
                    )))
                });
                &*PARTS
            }};
        }
        macro_rules! local {
            ($id:expr; $($key:literal)*) => {
                match TERRAIN.models[$id].name.as_str() {
                    $($key => mesh!($key),)*
                    other => panic!("unknown landscape model {other}"),
                }
            };
        }
        match m.site {
            Site::Caravan => mesh!("caravan"),
            Site::Tomb => mesh!("tomb"),
            Site::SunRock => mesh!("sun-rock"),
            Site::Urn => mesh!("desert-urn"),
            Site::Local(id, _) => local!(id;
                "beach-cave" "beach-wreck" "beach-cask" "beach-rock" "beach-coral" "beach-drift"
                "meadows-hollow" "meadows-ring" "meadows-cart" "meadows-fence" "meadows-rick" "meadows-press"
                "hills-burrow" "hills-den" "den-dugout" "den-bole" "den-root" "den-snag" "den-cleft" "hills-ledge" "hills-talus" "hills-stakes" "hills-awning" "hills-spit"
                "swamp-sinkhole" "swamp-hut" "swamp-snag" "swamp-weir" "swamp-knees"
                "tundra-hut" "tundra-sledge" "tundra-rack" "tundra-crag" "tundra-ice" "tundra-sinter" "tundra-den" "tundra-troll"
                "haunted-crypt" "haunted-chapel" "haunted-monument" "haunted-wall" "haunted-grave" "haunted-coffin" "haunted-hollow"
                "wild-altar" "wild-bones" "wild-cage" "wild-cairn" "wild-clawed" "wild-deadfall" "wild-drift" "wild-eggs" "wild-idol"
                "wild-loot" "wild-nest" "wild-pit" "wild-stumps" "wild-tent" "wild-thorns" "wild-totem" "wild-trough" "wild-web"
                "bell-wall" "bell-gate" "bell-warden" "bell-dummy"
                "road-mile" "road-sign" "road-wreck" "road-shrine" "road-lookout"
                "road-camp" "road-tower" "road-knight" "road-spring" "road-graves" "road-tree" "road-arch" "road-ribs" "waste-hoard" "cave-brood" "cave-larder"
                "ring-seats" "ring-seats-red" "ring-seats-blue" "ring-wall" "ring-gate" "ring-table" "ring-stake" "ring-fire" "ring-floor"
                "sand-wall" "sand-wall-short" "sand-tower" "sand-gate" "sand-house" "sand-house-tall"
                "sand-stall-spice" "sand-stall-rugs" "sand-stall-jars" "sand-well"
                "fort-wall" "fort-wall-broken" "fort-tower" "fort-gate" "fort-hall" "fort-toll"
                "ember-wall" "ember-gate" "ember-forge" "ember-casting" "ember-anvil" "ember-rack"
                "ember-hut" "ember-tower"
                "sunk-wall" "sunk-low" "sunk-breach" "sunk-gate" "sunk-tower" "sunk-mouth" "sunk-head" "sunk-shade"
                "keep-wall" "keep-stone" "keep-breach" "keep-tower" "keep-gate" "keep-hall" "keep-fire"
                "still-bell" "still-ferry" "still-winch"
                "trap-wall" "trap-gate" "trap-furs" "trap-stall" "trap-store"
                "watch-wall" "watch-gate" "watch-tower" "watch-shrine" "watch-lamp"
                "north-gate" "north-tower" "north-wall" "north-shelter"
                "cove-counter" "cove-stall" "cove-cache" "cove-cutter" "cove-stack" "cove-lamp"
                "deep-bridge" "deep-king" "deep-seal" "deep-column" "deep-lamp" "deep-spring"
                "cave-husk" "cave-legs" "cave-funnel" "cave-wrapped" "cave-cocoon" "cave-giant" "cave-blocks" "cave-cap" "cave-fallen"
                "cave-frozen" "deep-wardens" "cave-crane" "cave-root"
                "cave-work" "mine-chute" "ember-crown" "ice-web" "frost-beacon" "pool-organ" "kings-hand"
                "goblin-totem" "goblin-toll" "goblin-pot" "sink-tree" "tomb-beetle" "tomb-king" "tomb-loot"
                "cove-hull" "bear-log"
                "isle-bell" "isle-cradle" "isle-tree" "isle-crag" "isle-lamp" "isle-oven" "isle-brazier" "workbench"
                "cave-hoist" "cave-boat" "cave-fall" "cave-sand" "cave-well"
                "cave-shroom" "cave-crystal" "cave-ice" "mine-rails" "mine-frame" "tomb-pillar"
                "town-bell" "town-chest" "town-stall-arms" "town-stall-cloth" "town-stall-food" "town-post" "town-board"
                "waste-smelter" "waste-winch" "waste-cart" "waste-cave" "waste-crag" "waste-clinker" "waste-vent"
                "waste-rib" "waste-rib-low" "waste-rib-tip" "waste-tusk" "waste-skull" "waste-melt" "waste-fallen"
            ),
        }
    }

    /// A box round the line from `a` to `b`: `wide` across it, `high` along `up`.
    pub(crate) fn beam_of(&mut self, a: Vec3, b: Vec3, up: Vec3, wide: f32, high: f32, c: Vec3) {
        let way = (b - a).normalize_or(Vec3::X);
        let side = way.cross(up).normalize_or(Vec3::Z);
        let up = side.cross(way);
        let (s, u) = (side * wide / 2., up * high / 2.);
        let ring = [-s - u, s - u, s + u, -s + u];
        for k in 0..4 {
            let (m, n) = (ring[k], ring[(k + 1) % 4]);
            // Every side of a beam has its own tone, as sawn wood has.
            let c = c * [0.80, 0.94, 1.06, 0.90][k];
            self.face([a + m, b + m, b + n], c, 1.);
            self.face([a + m, b + n, a + n], c, 1.);
        }
        for end in [a, b] {
            self.face([end + ring[0], end + ring[1], end + ring[2]], c * 1.12, 1.);
            self.face([end + ring[0], end + ring[2], end + ring[3]], c * 1.12, 1.);
        }
        for (m, n) in [(ring[0], ring[2]), (ring[1], ring[3])] {
            self.shadow([a + m, b + m, b + n]);
            self.shadow([a + m, b + n, a + n]);
        }
    }
    /// A post with a slightly narrower, uneven head.
    pub(crate) fn post(&mut self, foot: Vec3, tall: f32, wide: f32, key: usize, c: Vec3) {
        let turn = circle(rand(key) * 0.5 - 0.25 + rand(key + 1) * TAU);
        let lean = pos(circle(rand(key + 2) * TAU), 0.) * tall * 0.030 * rand(key + 3);
        let ring = |k: usize, t: f32| {
            let d = turn.rotate(circle((k % 4) as f32 * TAU / 4. + TAU / 8.));
            let y = tall * t
                + if t > 0.5 {
                    0.04 * rand(key + k % 4 + 5)
                } else {
                    0.
                };
            foot + pos(d * wide * (0.74 - 0.08 * t), y) + lean * t
        };
        let c = c * (0.86 + 0.28 * rand(key + 4));
        for k in 0..4 {
            let [a, b, d, e] = [ring(k, 0.), ring(k + 1, 0.), ring(k, 1.), ring(k + 1, 1.)];
            for f in [[a, d, b], [b, d, e]] {
                self.face(f, c * (0.86 + 0.24 * rand(key + k + 11)), 1.);
                if k % 2 == 0 {
                    self.shadow(f);
                }
            }
        }
        for f in [
            [ring(0, 1.), ring(1, 1.), ring(2, 1.)],
            [ring(0, 1.), ring(2, 1.), ring(3, 1.)],
        ] {
            self.face(f, c * 1.25, 1.);
        }
    }

    /// One length of fence: split rails on posts, or a low hedge.
    fn fence(&mut self, i: usize, j: usize) {
        let line = &TERRAIN.fences[i];
        let (a, b) = (line[j], line[j + 1]);
        let key = i * 811 + j * 97 + 5;
        let long = a.distance(b);
        let n = (long / 1.9).round().max(1.) as usize;
        let at = |k: usize| {
            let t = k as f32 / n as f32;
            let off = if k == 0 || k == n {
                0.
            } else {
                0.10 * (rand(key + k * 5) - 0.5)
            };
            a.lerp(b, t) + (b - a).normalize_or_zero().perp() * off
        };
        let wood = |k: usize| rgb(0x6f5a47).lerp(rgb(0x7d746a), rand(key + k));
        for k in 0..=n {
            if k < n || j + 2 == line.len() {
                self.post(
                    pos(at(k), -0.05),
                    0.86 + 0.10 * rand(key + k),
                    0.10,
                    key + k * 3,
                    wood(k),
                );
            }
            // A rail is missing here and there.
            if k == n {
                continue;
            }
            for (row, y) in [0.36, 0.70].into_iter().enumerate() {
                let k2 = key + k * 13 + row * 7;
                if rand(k2) < 0.07 {
                    continue;
                }
                let sag = |s: usize| y + 0.07 * (rand(k2 + s) - 0.5);
                let way = (at(k + 1) - at(k)).normalize_or_zero();
                let side = way.perp() * 0.06 * if k % 2 == 0 { 1. } else { -1. };
                let p = pos(at(k) - way * 0.10 + side, sag(1));
                let q = pos(at(k + 1) + way * 0.10 + side, sag(2));
                if rand(k2 + 3) < 0.05 {
                    // One end has slipped to the ground.
                    let q = pos(flat(q), 0.05);
                    self.beam_of(p, q, UP, 0.045, 0.085, wood(k2 + 4));
                } else {
                    self.beam_of(p, q, UP, 0.045, 0.085, wood(k2 + 4));
                }
            }
        }
    }
    /// Two split logs and a plank: a seat by the way.
    fn bench(&mut self, i: usize) {
        let (at, turn) = TERRAIN.benches[i];
        let side = Vec2::from_angle(-turn.to_radians());
        let key = i * 61 + 900;
        let wood = rgb(0x76604c).lerp(rgb(0x7b7268), 0.5 * rand(key));
        for s in [-0.55, 0.55] {
            let p = at + side * s;
            let d = side.perp() * 0.17;
            self.log(pos(p - d, 0.17), pos(p + d, 0.17), 0.17, 0.16, wood * 0.78);
        }
        for (n, d) in [-0.13f32, 0.10].into_iter().enumerate() {
            let shift = side.perp() * d;
            let a = pos(at - side * (0.88 + 0.05 * n as f32) + shift, 0.375);
            let b = pos(at + side * (0.92 - 0.06 * n as f32) + shift, 0.375);
            self.beam_of(a, b, UP, 0.205, 0.07, wood * (1. + 0.08 * n as f32));
        }
    }
    /// Old clothes stuffed with straw on a cross of poles.
    fn scarecrow(&mut self, at: Vec2, i: usize) {
        let key = i * 47 + 700;
        let look = circle(rand(key) * 1.2 + 0.9);
        let side = pos(look.perp(), 0.);
        let front = pos(look, 0.);
        let base = pos(at, 0.) + UP * -0.05;
        let wood = rgb(0x6b5644);
        let cloth = rgb(0x8c7c66);
        let straw = rgb(0xa58f56);
        self.stick(base, base + UP * 1.92, 0.05, 0.04, wood);
        let arm = base + UP * 1.42;
        let drop = UP * -0.05;
        self.stick(
            arm - side * 0.74 + drop,
            arm + side * 0.78 - drop,
            0.035,
            0.03,
            wood,
        );
        // A coat hangs from the arms: two sleeves and a body of ragged panels.
        let ring = |k: usize, y: f32, w: f32| {
            let t = circle(k as f32 * TAU / 6.);
            let some = 0.88 + 0.24 * rand(key + k % 6 * 3 + (y * 20.) as usize);
            base + UP * y + (side * t.x * w + front * t.y * w * 0.62) * some
        };
        for (n, (low, high, w, v)) in [(1.04, 1.50, 0.20, 0.23), (0.66, 1.04, 0.29, 0.20)]
            .into_iter()
            .enumerate()
        {
            for k in 0..6 {
                let torn = if n == 1 {
                    0.16 * rand(key + k + 40)
                } else {
                    0.
                };
                let [a, b] = [ring(k, low + torn, w), ring(k + 1, low, w)];
                let [d, e] = [ring(k, high, v), ring(k + 1, high, v)];
                let c = cloth * (0.75 + 0.4 * rand(key + k + n * 9));
                for f in [[a, d, b], [b, d, e]] {
                    self.face(f, c, 1.);
                    self.shadow(f);
                }
            }
        }
        for s in [-1., 1.] {
            let from = arm + side * s * 0.14;
            let to = arm + side * s * 0.60 - UP * 0.04;
            for (d, tone) in [(front, 1.), (-front, 0.72)] {
                let hang = UP * -0.17;
                let low = to + hang * 1.35;
                let c = cloth * tone * 0.95;
                self.face(
                    [from + UP * 0.07, to + UP * 0.06, from + hang + d * 0.09],
                    c,
                    1.,
                );
                self.face(
                    [to + UP * 0.06, low + d * 0.05, from + hang + d * 0.09],
                    c * 0.85,
                    1.,
                );
                self.shadow([from + UP * 0.07, to + UP * 0.06, low]);
            }
            for n in 0..4 {
                let d = side * s * 0.16
                    + UP * (0.05 - 0.05 * n as f32)
                    + front * 0.04 * (n as f32 - 1.5);
                self.stick(to, to + d, 0.012, 0.004, straw);
            }
        }
        let head = base + UP * 1.70;
        self.rough_ball(head, 0.135, key, rgb(0x9b8a68));
        let hat = rgb(0x6d5a3a);
        for k in 0..7 {
            let rim = |k: usize| {
                let d = pos(circle(k as f32 * TAU / 7.), 0.);
                head + UP * (0.075 + 0.03 * rand(key + k % 7)) + d * 0.27
            };
            let top = |k: usize| head + UP * 0.10 + pos(circle(k as f32 * TAU / 7.), 0.) * 0.13;
            let peak = head + UP * 0.31 + side * 0.05;
            let c = hat * (0.8 + 0.4 * rand(key + k + 60));
            self.face([rim(k), top(k), rim(k + 1)], c, 1.);
            self.face([rim(k + 1), top(k), top(k + 1)], c, 1.);
            self.face([top(k), peak, top(k + 1)], c * 0.9, 1.);
            self.shadow([head, rim(k), rim(k + 1)]);
        }
        for n in 0..7 {
            let d = pos(circle(n as f32 * 0.9), 0.);
            let foot = base + UP * 0.72 + d * 0.10;
            self.stick(foot, foot + d * 0.12 - UP * 0.22, 0.014, 0.004, straw);
        }
    }
    /// A ball of broad uneven facets.
    pub(crate) fn rough_ball(&mut self, at: Vec3, r: f32, key: usize, c: Vec3) {
        let ring = |k: usize, row: usize| {
            let d = circle((k % 6) as f32 * TAU / 6. + row as f32 * 0.5 + key as f32);
            let s = 0.86 + 0.26 * rand(key + k % 6 * 5 + row);
            at + pos(d * [0.72, 0.98, 0.62][row], [-0.62, 0.05, 0.70][row]) * r * s
        };
        for k in 0..6 {
            for row in 0..2 {
                let [a, b] = [ring(k, row), ring(k + 1, row)];
                let [d, e] = [ring(k, row + 1), ring(k + 1, row + 1)];
                for (n, f) in [[a, d, b], [b, d, e]].into_iter().enumerate() {
                    self.face(f, c * (0.84 + 0.3 * rand(key + k * 7 + row + n)), 1.);
                    self.shadow(f);
                }
            }
            self.face(
                [ring(k, 2), at + UP * r * 0.95, ring(k + 1, 2)],
                c * 1.05,
                1.,
            );
        }
    }

    /// Lamps on tall posts along the roads, at bridges and in the yards.
    fn lamps(&mut self) {
        let [power, reach] = PALETTE.lantern;
        let focus = self.cam.center;
        let mut near: Vec<(usize, Vec2)> = TERRAIN
            .lanterns
            .iter()
            .chain(&TERRAIN.fires)
            .copied()
            .enumerate()
            .filter(|(_, p)| self.shows(*p, 5., 2.4))
            .collect();
        near.sort_by(|a, b| a.1.distance(focus).total_cmp(&b.1.distance(focus)));
        // Those next to go are dim already, so that no light jumps on or off.
        let rim = near.get(LIT).map(|l| l.1.distance(focus));
        for (n, (i, at)) in near.into_iter().enumerate() {
            let deck = TERRAIN.deck(at).map_or(0., |d| d.1);
            let rest = TERRAIN.rest(at, 0.14);
            let t = self.time + i as f32 * 1.7;
            let flicker = 1. + 0.031 * (t * 6.).sin() + 0.02 * (t * 13.1).sin();
            let flame = vec3(1.48, 0.56, 0.133) * flicker;
            let shed = vec3(1.16, 0.62, 0.27) * flicker;
            // The rules for light allow only so many at once, and spells need some.
            if !self.lamplit && n < LIT {
                let left = rim.map_or(1., |rim| ((rim - at.distance(focus)) / 4.).clamp(0., 1.));
                self.glow(at, at, shed * 0.92 * power * left, 2.9 * reach);
            }
            // A bowl of fire has its own model.
            if i >= TERRAIN.lanterns.len() || !self.shows(at, 1.2, 2.4) {
                continue;
            }
            let first = self.solid.len();
            let foot = pos(at, deck - 0.04);
            let key = i * 53 + 11;
            let arm = pos(circle(rand(key + 40) * TAU), 0.);
            let wood = rgb(0x5d4a3a).lerp(rgb(0x6d5645), rand(key));
            let iron = rgb(0x3a3c42);
            self.post(foot, 1.86, 0.115, key, wood);
            let high = foot + UP * 1.70;
            let hook = high + arm * 0.40;
            self.beam_of(
                high - arm * 0.10,
                hook + arm * 0.05,
                UP,
                0.06,
                0.07,
                wood * 0.95,
            );
            self.stick(
                foot + UP * 1.36,
                high + arm * 0.28,
                0.026,
                0.022,
                wood * 0.8,
            );
            if deck <= 0. {
                for k in 0..3 {
                    let p = at + circle(k as f32 * 2.1 + key as f32) * 0.15;
                    let c = rgb(PALETTE.stone) * (0.7 + 0.2 * rand(key + k));
                    self.cobble(pos(p, 0.), 0.10, 0.08, key + k, c);
                }
            }
            // The lamp hangs and swings a little.
            let swing = pos(vec2((t * 1.3).sin(), (t * 0.9).cos()) * 0.012, 0.);
            let lamp = hook - UP * 0.27 + swing;
            self.stick(hook, lamp + UP * 0.17, 0.010, 0.010, iron);
            let ring = |k: usize, r: f32, y: f32| {
                lamp + pos(circle((k % 4) as f32 * TAU / 4. + 0.6), 0.) * r + UP * y
            };
            for k in 0..4 {
                let side = |r: f32, y: f32, s: f32, z: f32| {
                    [
                        ring(k, r, y),
                        ring(k + 1, r, y),
                        ring(k, s, z),
                        ring(k + 1, s, z),
                    ]
                };
                for ([a, b, d, e], c, kind) in [
                    (side(0.105, -0.155, 0.095, -0.115), iron, 1.),
                    (side(0.080, -0.115, 0.088, 0.075), flame * 1.4, 42.),
                    (side(0.128, 0.075, 0.035, 0.165), iron * 1.15, 1.),
                ] {
                    self.face([a, d, b], c, kind);
                    self.face([b, d, e], c, kind);
                }
                let a = ring(k, 0.090, -0.115);
                self.stick(a, ring(k, 0.098, 0.075), 0.010, 0.010, iron);
                self.face(
                    [
                        ring(k, 0.105, -0.155),
                        lamp - UP * 0.155,
                        ring(k + 1, 0.105, -0.155),
                    ],
                    iron,
                    1.,
                );
            }
            self.halo(
                lamp + UP * rest + self.cam.eye * 0.16,
                0.95,
                flame.extend(0.36),
            );
            if rest > 0. {
                self.raise(first, rest);
            }
            self.settle(first);
        }
    }
}
