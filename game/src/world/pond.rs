//! The see-through pond of the training grounds: bed, banks, plants, then the surface.
use crate::world::kept::Patch;
use crate::{
    draw::*,
    sim::{
        Snapshot,
        land::{contour, depth},
        play::{Cue, CueKind},
    },
    terrain::lava,
    world::ground::{PALETTE, Sprig},
};
use glam::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

const SIDES: usize = 56;
// Everything round the pond stands in a few named groups: angle, then size or count.
const OUTCROPS: [(f32, f32); 6] = [
    (0.30, 1.05),
    (1.22, 0.72),
    (2.42, 1.0),
    (3.42, 0.85),
    (4.45, 1.1),
    (5.62, 0.9),
];
const STANDS: [(f32, usize); 4] = [(0.62, 4), (2.08, 2), (3.80, 4), (5.20, 3)];
const WEEDS: [(f32, f32); 5] = [(0.9, 0.62), (2.6, 0.6), (3.6, 0.7), (4.7, 0.5), (5.9, 0.66)];
fn bed(at: Vec2) -> Vec3 {
    pos(at, -depth(at))
}

impl Frame {
    pub(crate) fn pond(&mut self, state: &Snapshot) {
        let pond = self.world.pond.take();
        let mut pond = pond.unwrap_or_else(|| {
            let (still, plants) = self.dig();
            Patch::new(still, plants)
        });
        self.patch(state, &mut pond);
        self.world.pond = Some(pond);
        self.water_surface();
        // In the world everyone in any water makes rings. See `features`.
        if !self.world.wide {
            self.ripples(state);
        }
    }
    /// The parts that never change, and the plants that bend.
    fn dig(&mut self) -> (Vec<Vertex>, Vec<Sprig>) {
        let first = self.solid.len();
        self.pond_bed();
        self.pond_bank();
        self.pond_stones();
        self.lilies();
        self.settle(first);
        let still = self.solid.split_off(first);
        let mut plants = vec![];
        for (n, (t, count)) in STANDS.into_iter().enumerate() {
            for j in 0..count {
                let key = n * 11 + j;
                let t = t + 0.085 * (j as f32 - 0.5 * count as f32);
                let at = contour(t, 0.90 + 0.07 * rand(key));
                plants.push(self.sprig(at, 0.3, 1., |f| f.reeds(at, key)));
            }
        }
        for (n, (t, r)) in WEEDS.into_iter().enumerate() {
            for j in 0..2 {
                let at = contour(t + 0.10 * j as f32, r + 0.06 * j as f32);
                plants.push(self.sprig(at, 0., 0., |f| f.pond_weed(at, (n * 2 + j) * 29)));
            }
        }
        (still, plants)
    }

    fn pond_bed(&mut self) {
        let rows = [0., 0.22, 0.412, 0.56, 0.7, 0.82, 0.91, 1.03];
        for j in 0..SIDES {
            let at = |k: usize, r: usize| {
                let v = contour((k % SIDES) as f32 * TAU / SIDES as f32, rows[r]);
                Vertex::new(bed(v) - UP * 0.004, Vec3::ONE.extend(1.), 140., 0., 0., 0.)
            };
            for r in 1..rows.len() {
                let [a, b, c, d] = [at(j, r - 1), at(j, r), at(j + 1, r), at(j + 1, r - 1)];
                self.solid.extend([a, b, c]);
                if r > 1 {
                    self.solid.extend([a, c, d]);
                }
            }
        }
    }

    /// A cut turf edge: a low lip on the grass and a short earth face down to the bed.
    fn pond_bank(&mut self) {
        let sides = SIDES * 2;
        let ring = |k: usize| {
            let k = k % sides;
            let t = k as f32 * TAU / sides as f32;
            let r = |n: usize| rand(k * 31 + n);
            let toe = contour(t, 0.945 + 0.02 * r(1));
            [
                (contour(t, 1.035 + 0.035 * r(2)), -0.006, 0.),
                (contour(t, 1.006 + 0.014 * r(3)), 0.010 + 0.024 * r(4), 0.12),
                (contour(t, 0.984 + 0.010 * r(5)), -0.022 - 0.02 * r(6), 0.9),
                (toe, -depth(toe) - 0.03, 1.),
            ]
        };
        for k in 0..sides {
            let (a, b) = (ring(k), ring(k + 1));
            for r in 0..3 {
                for face in [[a[r], a[r + 1], b[r]], [b[r], a[r + 1], b[r + 1]]] {
                    self.solid.extend(face.map(|(at, y, dirt)| {
                        Vertex::new(pos(at, y), Vec3::ONE.extend(1.), 145., dirt, 0., 0.)
                    }));
                }
            }
        }
    }

    fn pond_stones(&mut self) {
        let look = &PALETTE;
        let tint = |k: usize| rgb(look.stone).lerp(rgb(0x5d6672), 0.8 * rand(k));
        // One anchor stone per outcrop, half in the water, with a few smaller ones settled round it.
        for (n, (t, scale)) in OUTCROPS.into_iter().enumerate() {
            let key = n * 131 + 60;
            for (k, (along, out, size, rise)) in [
                (0., 0.955, 0.50, 0.46),
                (0.135, 0.975, 0.30, 0.52),
                (-0.120, 0.930, 0.25, 0.42),
                (0.055, 0.865, 0.19, 0.50),
                (-0.215, 1.015, 0.13, 0.55),
            ]
            .into_iter()
            .enumerate()
            {
                if k > 2 && rand(key + k) < 0.4 {
                    continue;
                }
                let along = along * if n % 2 == 0 { 1. } else { -1. };
                let at = contour(t + along, out + 0.02 * rand(key + k * 3));
                let size = size * scale * (0.85 + 0.3 * rand(key + k * 5));
                self.cobble(
                    bed(at),
                    size,
                    size * rise + depth(at) * 0.8,
                    key + k * 17,
                    tint(key + k),
                );
            }
        }
        // Three families of stones on the bed give the eye a scale.
        for (n, (t, r)) in [(0.2, 0.55), (1.9, 0.62), (4.1, 0.60), (5.3, 0.36)]
            .into_iter()
            .enumerate()
        {
            for k in 0..4 {
                let key = n * 71 + k * 17 + 4000;
                let at =
                    contour(t, r) + circle(k as f32 * 2.1 + n as f32) * [0., 0.42, 0.50, 0.62][k];
                let size = [0.36, 0.20, 0.14, 0.09][k] * (0.85 + 0.3 * rand(key));
                self.cobble(bed(at), size, size * 0.6, key, tint(key) * 1.12);
            }
        }
        // A sunken log, the clearest sign of depth.
        let (a, b) = (contour(2.35, 0.86), contour(2.02, 0.40));
        self.log(
            bed(a) + UP * 0.10,
            bed(b) + UP * 0.14,
            0.13,
            0.085,
            rgb(0x6d5843),
        );
        let fork = bed(a.lerp(b, 0.55)) + UP * 0.15;
        self.log(
            fork,
            fork + pos(vec2(0.42, 0.16), 0.24),
            0.05,
            0.02,
            rgb(0x6d5843),
        );
    }

    pub(crate) fn reeds(&mut self, at: Vec2, j: usize) {
        let look = &PALETTE;
        let root = bed(at);
        for k in 0..(11 + j % 9) {
            let key = j * 37 + k;
            let d = pos(circle(k as f32 * 2.4 + j as f32), 0.);
            let spread = rand(key);
            let b = root + d * 0.30 * spread;
            let tall = -root.y + 0.36 + 0.52 * rand(key + 5) - spread * 0.12;
            let top = b + UP * tall + d * (0.08 + spread * 0.26);
            let c = rgb(look.reed[0]).lerp(rgb(look.reed[1]), rand(key + 9).powi(2));
            if k < j % 4 {
                self.log(b, top, 0.013, 0.009, c);
                self.log(
                    top - UP * 0.05,
                    top + UP * 0.13,
                    0.034,
                    0.027,
                    rgb(0x7a4028),
                );
            } else {
                self.frond(
                    [b, b.lerp(top, 0.55) - d * 0.04, top],
                    0.026 + 0.014 * spread,
                    c,
                    0.25,
                );
            }
        }
    }

    pub(crate) fn pond_weed(&mut self, at: Vec2, key: usize) {
        let look = &PALETTE;
        let water = depth(at);
        if water < 0.35 {
            return;
        }
        for k in 0..5 + key % 4 {
            let n = key + k * 7;
            let d = pos(circle(k as f32 * 2.4 + rand(n)), 0.);
            let long = (water - 0.12).min(0.42 + 0.75 * rand(n + 1));
            let root = bed(at) + d * 0.12;
            let mid = root + UP * long * 0.52 + d * 0.07;
            let tip = root + UP * long + d * 0.18;
            let c = rgb(look.weed[0]).lerp(rgb(look.weed[1]), rand(n + 2));
            self.frond([root, mid, tip], 0.045, c, 0.9);
        }
    }

    fn lilies(&mut self) {
        let look = &PALETTE;
        for (j, t) in [0.98, 3.08].into_iter().enumerate() {
            for i in 0..5 {
                let seed = j * 37 + i;
                let p = contour(t + i as f32 * 0.095, 0.72 + 0.14 * rand(seed));
                let center = pos(p, 0.022 + 0.004 * i as f32);
                let shade = rgb(look.weed[1]).lerp(rgb(look.grass[2]), 0.5 * rand(seed + 77));
                let r = 0.31 - i as f32 * 0.038;
                let rim = |k: usize| {
                    center
                        + pos(circle(seed as f32 + k as f32 * TAU / 9.), 0.) * r
                        + UP * 0.012 * (k % 2) as f32
                };
                for k in 0..8 {
                    let c = shade * (0.74 + rand(seed + k) * 0.36);
                    self.sheet([center, rim(k), rim(k + 1)], [c * 0.8, c, c], [0.; 3]);
                    self.shadow([center, rim(k), rim(k + 1)]);
                }
                if i == 0 {
                    let petal = rgb(look.petal).lerp(rgb(0xf09aa8), 0.6);
                    for (row, count) in [(0., 7), (1., 5)] {
                        for k in 0..count {
                            let d = pos(circle(k as f32 * TAU / count as f32 + row), 0.);
                            let side = d.cross(UP) * 0.038;
                            let base = center + UP * 0.02 + d * 0.02;
                            let tip = base + d * (0.115 - row * 0.05) + UP * (0.05 + row * 0.06);
                            let mid = base.lerp(tip, 0.55);
                            self.sheet(
                                [base, mid - side, tip],
                                [petal * 0.7, petal * 0.8, petal],
                                [0.; 3],
                            );
                            self.sheet(
                                [base, mid + side, tip],
                                [petal * 0.8, petal, petal * 1.1],
                                [0.; 3],
                            );
                        }
                    }
                }
            }
        }
    }

    fn water_surface(&mut self) {
        // One flat fan. The shader trims it to the shoreline, and it stays first in `fx`.
        for j in 0..SIDES {
            let at = |k: usize, t: f32| {
                let v = contour(k as f32 * TAU / SIDES as f32, t);
                Vertex::new(pos(v, 0.), Vec3::ONE.extend(1.), 141., 0., 0., 0.)
            };
            self.fx.extend([at(0, 0.), at(j, 1.02), at(j + 1, 1.02)]);
        }
    }

    /// Marks the places to fish: the surface boils there.
    pub(super) fn shoals(&mut self) {
        for t in crate::sim::food::SHOALS.iter() {
            if (t.lift < -1.5) != self.underground || !self.shows(t.at, 1.4, 1.) {
                continue;
            }
            let hot = crate::sim::food::source(t.item) == Some("Lava");
            let tone = vec3(f32::from(u8::from(hot)), 0., 0.).extend(1.);
            let make = |x: f32, y: f32| {
                let p = t.at + vec2(x, y) * BOIL;
                let lift = if hot { molten_at(p) } else { t.lift + 0.06 };
                Vertex::new(pos(p, lift), tone, 207., x * BOIL, y * BOIL, t.at.x)
            };
            self.pieced(if hot { [4, 4] } else { [1, 1] }, |u, v| {
                make(2. * u - 1., 2. * v - 1.)
            });
        }
    }
    /// A patch of the surface in `n` pieces, `make` tells its corners from 0 to 1.
    fn pieced(&mut self, n: [usize; 2], make: impl Fn(f32, f32) -> Vertex) {
        let points: Vec<_> = (0..=n[0])
            .flat_map(|i| (0..=n[1]).map(move |j| (i, j)))
            .map(|(i, j)| make(i as f32 / n[0] as f32, j as f32 / n[1] as f32))
            .collect();
        for i in 0..n[0] {
            for j in 0..n[1] {
                let a = i * (n[1] + 1) + j;
                let [a, b, c, d] = [a, a + 1, a + n[1] + 2, a + n[1] + 1].map(|k| points[k]);
                self.fx.extend([a, b, c, c, d, a]);
            }
        }
    }
    /// What bodies do to the water or the lava they are in. All of it follows from how they move now,
    /// so everybody sees the same, also who has just arrived.
    pub(crate) fn ripples(&mut self, state: &Snapshot) {
        let fighters = state.play.as_ref().map(|p| &p.fighters);
        for (i, a) in state.actors.iter().enumerate() {
            // Who flies, stands on boards or is in a cave below touches nothing here.
            let wide = self.world.wide;
            // The bed of the lava is uneven, and bodies stand on it.
            let over = a.lift - if wide { ground(a.at) } else { 0. };
            if !a.kind.living() || !(-1.5..0.03).contains(&over) {
                continue;
            }
            let Some(wake) = Wake::of(a) else {
                continue;
            };
            // The mount makes the wake for both.
            let rides =
                |f: &Vec<crate::sim::play::Fighter>| f.get(i).is_some_and(|f| f.saddle.is_some());
            if !self.shows(a.at, wake.behind, 0.)
                || fighters.is_some_and(rides)
                || crate::terrain::TERRAIN.deck(a.at).is_some()
            {
                continue;
            }
            let hot = wide && depth(a.at) <= 0.;
            if depth(a.at) > 0. || hot && lava(a.at) > 0. {
                self.wake(a.at, &wake, hot, i, 1.);
            }
            let cues = state.play.iter().flat_map(|p| &p.cues);
            let left = cues.filter(|c| c.owner == i).filter_map(|c| {
                let (way, speed) = passed(c, state.tick)?;
                // It is as strong as the body has slowed down since.
                let much = 1. - (self.ticks(c.age) / 55.).min(1.);
                let much = much * much * (3. - 2. * much) * (1. - hurry(wake.speed));
                Some((c.at, Wake::along(a, way, speed)?, much * hurry(speed)))
            });
            // What a body has drawn behind it fades where it is when the body stops.
            if let Some((at, w, much)) = left.max_by(|a, b| a.2.total_cmp(&b.2))
                && much > 0.01
            {
                self.wake(at, &w, false, i, much);
            }
        }
    }
    /// Water thrown up by who goes into it, comes out of it or shoots into it, for `t` from 0 to 1. Who
    /// only moves in it throws a few drops ahead, and not each time.
    pub(crate) fn splash(&mut self, cue: &Cue, state: &Snapshot, t: f32) {
        let fighter = state.play.as_ref().and_then(|p| p.fighters.get(cue.owner));
        let arrow = shot(cue);
        if !arrow && fighter.is_some_and(|f| f.saddle.is_some()) {
            return;
        }
        let body = state.actors.get(cue.owner).filter(|_| !arrow);
        let step = cue.at - cue.end;
        let way = step.normalize_or(body.map_or(Vec2::X, |a| a.dir));
        let w = body.and_then(|a| Wake::along(a, way, 0.));
        let size = w.map_or(0.05, |w| w.radius + 0.5 * w.half).min(1.1);
        // Another one each time, but the same for everybody.
        let seed = (cue.at.x.to_bits() ^ cue.at.y.to_bits().rotate_left(9)) as usize % 1_000_003;
        let luck = |i: usize| rand(seed + 7 * i);
        let big = (size / 0.3).sqrt().max(0.75);
        if passed(cue, state.tick).is_some() {
            let front = cue.at + way * w.map_or(size, |w| w.radius + w.half);
            for i in 0..(luck(1) * 3.) as usize {
                let late = 0.5 * luck(i + 2);
                let side = way.perp() * (luck(i + 4) - 0.5);
                // They keep the speed of the body.
                let go = step.clamp_length_max(0.1) * 23. * (1. - late)
                    + (way * 0.22 + side * 0.5) * big;
                let high = (0.13 + 0.13 * luck(i + 6)) * big;
                let long = (t - late) / (1. - late);
                let from = pos(front + side * size, 0.03);
                self.drop_of_water(from, go, high, 0.026 * big, true, 1., long, seed + i);
            }
            return;
        }
        let wet = |p: Vec2| crate::sim::land::depth_at(p, cue.lift) > 0.;
        if arrow {
            // A narrow jet, and a little thrown to its sides.
            self.jet_of_water(cue.at, step * 0.4, way * 0.16, 1.2, 0.13, t, seed);
            for i in 0..5 {
                let d = Vec2::from_angle(TAU * (i as f32 + 0.8 * luck(i)) / 5.);
                let late = 0.12 * luck(i + 10);
                let long = (t - late) / (1. - late);
                let go = way * 0.22 + d * (0.22 + 0.26 * luck(i + 20));
                let high = 0.35 + 0.6 * luck(i + 30);
                let wide = 0.024 + 0.020 * luck(i + 40);
                self.drop_of_water(pos(cue.at, 0.03), go, high, wide, false, 1., long, seed + i);
            }
            return;
        }
        // The water keeps most of the speed of the body, or the body would walk away from it.
        let carry = step.clamp_length_max(0.08) * 23.;
        if leaves(cue) {
            // Water runs off the legs, and the surface stirs where they left it.
            let mut back = (1..=12).map(|i| i as f32 * 0.1);
            let back = back.find(|d| wet(cue.at - way * *d)).unwrap_or(1.2);
            let left = cue.at - way * (back + 0.3 * size + 0.15);
            if let Some(w) = w.filter(|_| wet(left)) {
                self.wake(left, &w, false, 0, ((1. - t) * 2.5).min(1.));
            }
            for i in 0..8 {
                let late = 0.55 * luck(i + 20);
                let long = ((t - late) / 0.45).min(1.);
                let aside = way.perp() * (luck(i + 30) - 0.5) * 1.1 - way * 0.5 * luck(i + 40);
                let from = cue.at + carry * 0.7 * late + aside * size;
                let up = (0.14 + 0.34 * luck(i + 50)) * big;
                let wide = (0.026 + 0.018 * luck(i + 60)) * big;
                self.drop_of_water(
                    pos(from, up),
                    carry * 0.15,
                    0.,
                    wide,
                    true,
                    1.,
                    long,
                    seed + i,
                );
            }
            return;
        }
        // The surface stirs at the legs for a moment. Who is held or put there takes no step.
        let big = big.min(1.2);
        let many = if step.length() > 0.01 {
            3 + (luck(3) * 3.) as usize
        } else {
            0
        };
        for i in 0..many {
            // In uneven rows, and never one right above the other.
            let row = (i as f32 - 0.5 * (many - 1) as f32) * 0.17 + 0.09 * (luck(i + 90) - 0.5);
            let side = if i % 2 == 0 { 1. } else { -1. };
            let off = vec2(side * (0.10 + 0.26 * luck(i + 100)), row) * big;
            let at = cue.at + way * size * 0.8 + off;
            let long = (0.20 + 0.24 * luck(i + 110)) * big;
            // Nothing lies on the bank.
            if [-long, 0., long].iter().all(|x| wet(at + Vec2::X * x)) {
                self.stroke_of_water(at, long, t, seed + i);
            }
        }
        // A few drops ahead, none as far, as high or as long in the air as the next.
        let carry = carry * 0.85;
        for i in 0..8 {
            let d = Vec2::from_angle(2. * (luck(i + 60) - 0.5)).rotate(way);
            let strong = big * (0.55 + 0.6 * luck(i + 70));
            let late = 0.16 * luck(i + 80);
            let air = (1. - late) * (0.5 + 0.5 * luck(i + 120));
            let go = carry * air + d * (0.45 + 1.15 * luck(i + 130)) * big;
            let from = pos(cue.at + d * size, 0.03);
            let high = 0.75 * strong * air * air;
            let long = (t - late) / air;
            self.drop_of_water(from, go, high, 0.027 * strong, true, 0.6, long, seed + i);
        }
    }
    /// A flat stroke on the water like those of the river, which all lie along x. It is brightest at
    /// once and gone at the end of `t`.
    fn stroke_of_water(&mut self, at: Vec2, long: f32, t: f32, seed: usize) {
        let grown = 0.6 + 0.4 * (t * 4.).min(1.);
        let color = vec3(-2., 0., 0.).extend((t * 12.).min(1.) * (1. - t).powf(1.3));
        let bent = 0.10 * (rand(seed) - 0.5) * long;
        self.strip(8, color, 208., 0., |u| {
            let x = 2. * u - 1.;
            let p = at + vec2(x * long * grown, bent * (1. - x * x));
            (pos(p, 0.012), Vec3::Z * 0.085 * long)
        });
    }
    /// Water thrown from one place, for `t` from 0 to 1. The fastest of it, at the tip, flies `go` far and
    /// `high`. What is slower falls back earlier, so it rises, bends over and tears off its foot.
    #[allow(clippy::too_many_arguments)]
    fn jet_of_water(
        &mut self,
        from: Vec2,
        carry: Vec2,
        go: Vec2,
        high: f32,
        wide: f32,
        t: f32,
        seed: usize,
    ) {
        if !(0.01..1.).contains(&t) {
            return;
        }
        let (eye, right) = (self.cam.eye, self.cam.right);
        // `u` is the share of the speed. Below `t` all has fallen back.
        let at = |u: f32| {
            let y = 4. * high * t * (u - t);
            pos(from + carry * t + go * u * t, 0.01 + y.max(0.))
        };
        let color = vec3(t, 0., 0.).extend(((1. - t) * 5.).min(1.));
        self.strip(8, color, 208., rand(seed) * 40., |s| {
            let u = t + (1. - t) * s;
            let side = eye.cross(at(u + 0.02) - at(u - 0.02)).normalize_or(right);
            // Broad above its foot, round at its tip.
            let half = (0.62 + 0.9 * s - 0.55 * s * s) * (1. - s.powi(5)).max(0.).sqrt();
            (at(u), side * wide * half)
        });
    }
    /// A drop that flies `go` far and `high` over its place and falls to the ground, round or drawn out.
    /// `much` is how dense it is.
    #[allow(clippy::too_many_arguments)]
    fn drop_of_water(
        &mut self,
        from: Vec3,
        go: Vec2,
        high: f32,
        wide: f32,
        round: bool,
        much: f32,
        t: f32,
        seed: usize,
    ) {
        if !(0. ..1.).contains(&t) {
            return;
        }
        let at = |t: f32| {
            let y = from.y * (1. - t * t) + 4. * high * t * (1. - t);
            pos(vec2(from.x, from.z) + go * t, y)
        };
        let (tail, head) = ((t - 0.13).max(0.), (t + 0.03).min(1.));
        let way = at(head) - at(tail);
        let side = self.cam.eye.cross(way).normalize_or(self.cam.right);
        let half = way.normalize_or(self.cam.up) * wide * 1.25;
        let alpha = (t * 9.).min(1.) * (1. - t * t * t) * much;
        let color = vec3(-1., 0., 0.).extend(alpha);
        self.strip(6, color, 208., rand(seed) * 40., |u| {
            // Broadest near its head.
            let (p, nose) = if round {
                (at(t) + half * (2. * u - 1.), 1.3)
            } else {
                (at(tail + (head - tail) * u), 2.6)
            };
            let broad = (PI * u.powf(nose)).sin().max(0.).sqrt();
            (p, side * wide * broad)
        });
    }
    fn wake(&mut self, at: Vec2, w: &Wake, hot: bool, seed: usize, much: f32) {
        let kind = if hot { 206. } else { 205. };
        // Enough for its shape, for the bank and for the bed of the lava.
        let pieces = match (hot, w.speed > STILL) {
            (true, _) => [w.ahead + w.behind, 2. * w.aside].map(|m| (m * 2.5).ceil() as usize),
            (false, true) => [5, 4],
            (false, false) => [2, 2],
        };
        // The pieces of the arms in ink.wgsl need the way.
        let offset = if hot {
            rand(seed) * 40.
        } else {
            w.way.to_angle()
        };
        // As in the stance of a person.
        let deep = ((depth(at) - 1.04) / 0.38).clamp(0., 1.);
        let half = if w.person && !hot {
            -deep * deep * (3. - 2. * deep)
        } else {
            w.half
        };
        self.pieced(pieces, |u, v| {
            let x = w.ahead - (w.ahead + w.behind) * u;
            let y = w.aside * (2. * v - 1.);
            let p = at + w.way * x + w.way.perp() * y;
            // It ends at the bank.
            let (share, height) = if hot {
                (lava(p) * 2., molten_at(p))
            } else {
                (depth(p) * 4., 0.006)
            };
            let what = vec3(w.speed, w.radius, half).extend(share.clamp(0., 1.) * much);
            Vertex::new(pos(p, height), what, kind, x, y, offset)
        });
    }
}

/// Whether an arrow made this splash. It gives its own way as 0.3 m; no body moves so far in a tick, and
/// a blink goes farther.
fn shot(cue: &Cue) -> bool {
    (cue.at.distance(cue.end) - 0.3).abs() < 0.004
}
/// Whether this splash is from somebody who came out. Who goes in has hardly any water below them yet.
fn leaves(cue: &Cue) -> bool {
    crate::sim::land::depth_at(cue.at, cue.lift) <= 0.
}
/// The way and the speed of a body that this cue only shows moving on in the water. The simulation
/// repeats the cue every 16 ticks, and both places are wet then.
fn passed(cue: &Cue, tick: u32) -> Option<(Vec2, f32)> {
    let wet = |p| crate::sim::land::depth_at(p, cue.lift) > 0.;
    let step = cue.at - cue.end;
    let beat = tick.wrapping_sub(cue.age).is_multiple_of(16);
    (matches!(cue.kind, CueKind::Splash)
        && beat
        && step.length() < 0.25
        && wet(cue.at)
        && wet(cue.end))
    .then(|| (step, step.length() / crate::sim::DT))
}
/// The surface of the lava, whose bed is uneven.
fn molten_at(p: Vec2) -> f32 {
    ground(p) + 0.06
}
fn ground(p: Vec2) -> f32 {
    crate::terrain::TERRAIN.soil(p).height
}
/// Metres from the middle of a place to fish to the edge of its card.
const BOIL: f32 = 1.05;
/// Metres a second below which a body stands.
const STILL: f32 = 0.25;

/// The size and the way of what a body does to the water, in metres from its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wake {
    way: Vec2,
    speed: f32,
    radius: f32,
    /// Half the length of the body along its way, without its round ends.
    half: f32,
    person: bool,
    ahead: f32,
    behind: f32,
    aside: f32,
}
impl Wake {
    fn of(a: &crate::sim::Actor) -> Option<Self> {
        let speed = a.locomotion.length();
        let way = if speed > STILL {
            a.locomotion / speed
        } else {
            a.dir
        };
        Self::along(a, way, speed)
    }
    fn along(a: &crate::sim::Actor, way: Vec2, speed: f32) -> Option<Self> {
        let way = way.try_normalize()?;
        let radius = a.radius();
        let reach = a.kind.beast().map_or(0., |b| {
            let [back, front] = b.model().reach;
            (front - back) / 2.
        });
        let half = reach.max(0.) * way.dot(a.dir).abs();
        // As `wake` and `broken` in ink.wgsl.
        let size = radius + half;
        let trail = 2. * size + hurry(speed) * (1.6 + 1.1 * size);
        Some(Self {
            way,
            speed,
            radius,
            half,
            person: a.kind == crate::sim::Body::Person,
            ahead: size + 0.6,
            behind: (trail - size).max(size + 0.5) + 0.1,
            aside: (0.62 * radius * trail + 0.115 * trail * trail)
                .sqrt()
                .max(radius + 0.45)
                + 0.3
                + 0.35 * size * hurry(speed),
        })
    }
}
fn hurry(speed: f32) -> f32 {
    let t = ((speed - STILL) / (2. - STILL)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Actor, Beast, Body, Pad, Server};

    /// Somebody walks through the pond by the real rules, stops in the middle and goes on.
    fn through_the_pond(mut see: impl FnMut(&Snapshot, bool)) {
        let mut s = Server::grounds(35);
        let edge = (0..400).map(|i| vec2(0., 12. - i as f32 * 0.05));
        let wet = edge.clone().find(|p| depth(*p) > 0.).expect("a pond");
        let deep = edge
            .clone()
            .find(|p| depth(*p) > 0.8)
            .unwrap_or(wet - Vec2::Y);
        s.stage().0[0].at = wet + Vec2::Y * 0.8;
        let mut rest = 0;
        for _ in 0..900 {
            let me = s.snapshot().actors[0];
            let stands = me.at.y <= deep.y && rest < 90;
            rest += u32::from(stands);
            s.play_step([Pad {
                movement: if stands { Vec2::ZERO } else { Vec2::NEG_Y },
                aim: me.at + Vec2::NEG_Y * 5.,
                ..Pad::default()
            }]);
            see(s.snapshot(), stands);
        }
        assert_eq!(rest, 90, "it never came to the middle");
    }
    #[test]
    fn a_splash_knows_who_goes_in_or_out_and_who_only_moves() {
        let (mut was, mut through, mut moved) = (0., 0, 0);
        through_the_pond(|s, _| {
            let play = s.play.as_ref().unwrap();
            let now = play.fighters[0].depth;
            for c in play.cues.iter().filter(|c| c.age == 0 && c.owner == 0) {
                if !matches!(c.kind, CueKind::Splash) {
                    continue;
                }
                assert!(!shot(c));
                let crosses = (was > 0.) != (now > 0.);
                assert_eq!(passed(c, s.tick).is_none(), crosses, "from {was} to {now}");
                assert!(!crosses || leaves(c) == (now <= was), "from {was} to {now}");
                *if crosses { &mut through } else { &mut moved } += 1;
            }
            was = now;
        });
        assert!(through >= 2 && moved > 5, "{through} {moved}");
    }
    #[test]
    fn a_step_into_the_water_stirs_it_for_a_moment_and_throws_no_jet() {
        let mut f = crate::Frame::default();
        let (mut seen, mut ticks) = (0, 0);
        through_the_pond(|s, _| {
            f.paint(s);
            let thrown = || f.fx.iter().filter(|v| v.ink[2] == 208.);
            assert!(thrown().all(|v| v.color[0] < 0.), "a jet");
            let strokes = thrown().filter(|v| v.color[0] == -2.).count() / (8 * 6);
            assert!(strokes <= 5, "{strokes}");
            seen = seen.max(strokes);
            ticks += u32::from(strokes > 0);
        });
        assert!(seen >= 2 && ticks <= 30, "{seen} for {ticks} ticks");
    }
    #[test]
    fn a_wake_fades_where_it_is_when_the_body_stops() {
        let mut f = crate::Frame::default();
        let (mut before, mut stood) = (None, 0);
        through_the_pond(|s, stands| {
            f.paint(s);
            // How strong all wakes are together, whether the body draws them now or left them.
            let mine = f.fx.iter().filter(|v| v.ink[2] == 205.);
            let strong = |v: &Vertex| (v.color[0].to_bits(), v.color[3] * hurry(v.color[0]));
            let all: std::collections::BTreeMap<_, _> = mine.map(strong).fold(
                Default::default(),
                |mut m: std::collections::BTreeMap<u32, f32>, (k, a)| {
                    let old = m.entry(k).or_default();
                    *old = old.max(a);
                    m
                },
            );
            let now: f32 = all.values().sum();
            if stands {
                stood += 1;
                if let Some(old) = before {
                    assert!(old - now < 0.25, "from {old} to {now} in one tick");
                }
                assert!(stood < 70 || now < 0.02, "{now} after {stood} ticks");
            }
            before = Some(now);
        });
    }

    fn wake(kind: Body, look: Vec2, way: Vec2) -> Wake {
        let mut a = Actor::new(Vec2::ZERO, look, kind);
        a.locomotion = way;
        Wake::of(&a).unwrap()
    }
    #[test]
    fn a_wake_follows_the_way_a_body_moves_and_not_the_way_it_looks() {
        let w = wake(Body::Person, Vec2::X, vec2(0., -2.));
        assert!(w.way.distance(-Vec2::Y) < 1e-5 && w.behind > w.ahead);
        // Someone who stands has no wake, only a small patch around the body.
        let still = wake(Body::Person, Vec2::X, Vec2::ZERO);
        assert!(still.way == Vec2::X && still.speed == 0. && still.behind < w.behind);
    }
    #[test]
    fn a_wake_grows_with_speed_and_size() {
        let of = |kind, speed: f32| wake(kind, Vec2::X, Vec2::X * speed).behind;
        let (small, large) = (Body::Beast(Beast::Goblin), Body::Beast(Beast::Crocodile));
        for kind in [small, large, Body::Person] {
            assert!(of(kind, 0.) < of(kind, 1.2) && of(kind, 1.2) < of(kind, 2.));
        }
        assert!(of(large, 1.5) > of(small, 1.5));
        assert!(
            of(Body::Person, 9.) == of(Body::Person, 2.),
            "it has a longest one"
        );
    }
}
