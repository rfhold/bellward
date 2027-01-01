//! Bakes burning gas into sheets of small pictures for `game/src/range/plume.wgsl`.
//! A plain grid solver: fuel burns, heat expands and lifts, soot is left. No crates, same result every run.
//!   rustc -O -C target-cpu=native gas.rs -o /tmp/gas && /tmp/gas boom 1 out.pam
//! Channels: heat, light from the sky, light from its own fire, cover.
//! Arcane gas uses the same solver with other forces, see `strain`.
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

const THREADS: usize = 3;
/// Pictures along one side of a sheet.
const SIDE: usize = 8;
const FRAMES: usize = SIDE * SIDE;
/// Whether the gas goes on without end along x: what leaves on the right comes back on the left.
static ROUND: AtomicBool = AtomicBool::new(false);
/// Share of a picture that such a sheet keeps free on each side for the smaller copies.
const GUTTER: f32 = 0.04;

/// The neighbor cells along axis `a`.
fn after(i: usize, a: usize, n: usize) -> usize {
    if i + 1 < n {
        i + 1
    } else if a == 0 && ROUND.load(Relaxed) {
        0
    } else {
        n - 1
    }
}
fn before(i: usize, a: usize, n: usize) -> usize {
    if i > 0 {
        i - 1
    } else if a == 0 && ROUND.load(Relaxed) {
        n - 1
    } else {
        0
    }
}

#[derive(Clone)]
struct Grid {
    n: usize,
    v: Vec<f32>,
}
impl Grid {
    fn new(n: usize) -> Self {
        Self {
            n,
            v: vec![0.; n * n * n],
        }
    }
    fn at(&self, x: usize, y: usize, z: usize) -> f32 {
        self.v[(z * self.n + y) * self.n + x]
    }
    /// Smooth reading at a place counted in cells.
    fn read(&self, p: [f32; 3]) -> f32 {
        let top = self.n as f32 - 1.001;
        let mut q = p.map(|a| a.clamp(0., top));
        let mut next = 1;
        let n = self.n;
        if ROUND.load(Relaxed) {
            q[0] = p[0].rem_euclid(n as f32).min(n as f32 - 0.001);
            if q[0] as usize == n - 1 {
                next = 1 - n as isize;
            }
        }
        let i = q.map(|a| a as usize);
        let f = [q[0] - i[0] as f32, q[1] - i[1] as f32, q[2] - i[2] as f32];
        let k = (i[2] * n + i[1]) * n + i[0];
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let row = |k: usize| mix(self.v[k], self.v[k.wrapping_add_signed(next)], f[0]);
        let near = mix(row(k), row(k + n), f[1]);
        let far = mix(row(k + n * n), row(k + n * n + n), f[1]);
        mix(near, far, f[2])
    }
    /// Least and greatest of the eight cells round a place.
    fn span(&self, p: [f32; 3]) -> (f32, f32) {
        let top = self.n as f32 - 1.001;
        let mut i = p.map(|a| a.clamp(0., top) as usize);
        let n = self.n;
        if ROUND.load(Relaxed) {
            i[0] = (p[0].rem_euclid(n as f32) as usize).min(n - 1);
        }
        let k = (i[2] * n + i[1]) * n + i[0];
        let next = after(i[0], 0, n);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for d in [0, n, n * n, n * n + n] {
            for v in [self.v[k + d], self.v[k - i[0] + next + d]] {
                lo = lo.min(v);
                hi = hi.max(v);
            }
        }
        (lo, hi)
    }
    fn fill(&mut self, f: impl Fn(usize, usize, usize) -> f32 + Sync) {
        let n = self.n;
        let part = n.div_ceil(THREADS);
        std::thread::scope(|s| {
            for (c, chunk) in self.v.chunks_mut(part * n * n).enumerate() {
                let f = &f;
                s.spawn(move || {
                    for (i, v) in chunk.iter_mut().enumerate() {
                        *v = f(i % n, i / n % n, c * part + i / (n * n));
                    }
                });
            }
        });
    }
}

fn hash(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ (z as u32).wrapping_mul(0xcb1a_b31f)
        ^ seed.wrapping_mul(0x9e37_79b9);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    h as f32 / u32::MAX as f32
}
fn noise(p: [f32; 3], seed: u32) -> f32 {
    let i = p.map(|a| a.floor());
    let f = [p[0] - i[0], p[1] - i[1], p[2] - i[2]].map(|t| t * t * (3. - 2. * t));
    let mut sum = 0.;
    for c in 0..8 {
        let o = [c & 1, c >> 1 & 1, c >> 2 & 1];
        let w: f32 = (0..3)
            .map(|a| if o[a] == 1 { f[a] } else { 1. - f[a] })
            .product();
        sum += w * hash(
            i[0] as i32 + o[0],
            i[1] as i32 + o[1],
            i[2] as i32 + o[2],
            seed,
        );
    }
    sum * 2. - 1.
}
fn cloud(p: [f32; 3], seed: u32) -> f32 {
    noise(p, seed) * 0.55
        + noise(p.map(|a| a * 2.1), seed + 1) * 0.3
        + noise(p.map(|a| a * 4.3), seed + 2) * 0.15
}
/// `cloud` that meets itself again after 1 along x.
fn ring_cloud(p: [f32; 3], scale: [f32; 3], seed: u32) -> f32 {
    let at = |x: f32| cloud([x * scale[0], p[1] * scale[1], p[2] * scale[2]], seed);
    let t = smooth(p[0]);
    (at(p[0] + 1.) * (1. - t) + at(p[0]) * t) / (t * t + (1. - t) * (1. - t)).sqrt()
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    /// A ball of fuel that goes off at once and rolls up into smoke.
    Boom,
    /// A torn piece of burning gas thrown through still air, seen as it flies to the right.
    Gust,
    /// A fire that stands and licks upward without end.
    Lick,
    /// Arcane: a jet under pressure, without end in time and along x. It moves with the gas, so the
    /// game slides it along the beam.
    Flow,
    /// Arcane: a torn piece that flies to the right and thins out.
    Shred,
    /// Arcane: a small star. It boils without end, throws flares off its surface and has no clean rim.
    Star,
    /// Arcane: a star that goes off. It tears open from inside and keeps hot pockets to the end.
    Burst,
    /// Arcane: a piece of the wall that a nova throws outward, seen as it runs to the right. Tongues
    /// break out ahead of it and its tail is torn off. Its front stays in one place of the picture.
    Surge,
    /// Lightning: the air along a stroke, heated at once and blown apart. Without end along x.
    /// Healing: heavy glowing mist that turns over slowly in soft folds, without end in time.
    Balm,
}
impl Scene {
    fn endless(self) -> bool {
        matches!(self, Scene::Lick | Scene::Flow | Scene::Star | Scene::Balm)
    }
    fn thrown(self) -> bool {
        matches!(self, Scene::Gust | Scene::Shred | Scene::Surge)
    }
    /// How fast the air comes at a thrown piece, and how soon it has taken the piece along.
    fn wind(self) -> [f32; 2] {
        if self == Scene::Surge { [1.25, 4.5] } else { [WIND, 4.] }
    }
    fn arcane(self) -> bool {
        matches!(
            self,
            Scene::Flow | Scene::Shred | Scene::Star | Scene::Burst | Scene::Surge | Scene::Balm
        )
    }
}
/// Half the width of the driven jet, and of the held ball.
const JET: f32 = 0.085;
const STAR: f32 = 0.145;
/// Half the width of a mass of mist.
const BALM: f32 = 0.21;

struct Gas {
    n: usize,
    scene: Scene,
    seed: u32,
    vel: [Grid; 3],
    fuel: Grid,
    heat: Grid,
    soot: Grid,
    push: Grid,
    p: Grid,
    /// First layer of cells above solid ground, or 0 in open air.
    floor: usize,
    time: f32,
}

impl Gas {
    fn new(n: usize, scene: Scene, seed: u32) -> Self {
        let g = || Grid::new(n);
        let mut s = Self {
            n,
            scene,
            seed,
            vel: [g(), g(), g()],
            fuel: g(),
            heat: g(),
            soot: g(),
            push: g(),
            p: g(),
            floor: if scene == Scene::Boom {
                (GROUND * n as f32) as usize
            } else {
                0
            },
            time: 0.,
        };
        let h = 1. / n as f32;
        let place = |x: usize, y: usize, z: usize| [x, y, z].map(|a| (a as f32 + 0.5) * h);
        match scene {
            Scene::Boom => {
                // Lumps of different sizes throw out arms of different length.
                let blob = move |p: [f32; 3]| {
                    let d = [p[0] - 0.5, p[1] - 0.235, p[2] - 0.5];
                    let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-4);
                    let way = d.map(|a| a / r);
                    let edge = 0.1
                        * (1.
                            + 0.9 * cloud(way.map(|a| a * 1.9 + 9.), seed)
                            + 0.35 * cloud(p.map(|a| a * 22.), seed + 7));
                    smooth((edge - r) / 0.022 + 0.5)
                };
                s.fuel.fill(|x, y, z| {
                    let p = place(x, y, z);
                    blob(p) * (1. + 1.1 * cloud(p.map(|a| a * 15.), seed + 40)).max(0.15)
                });
                s.heat.fill(|x, y, z| blob(place(x, y, z)) * 0.9);
                for a in 0..3 {
                    s.vel[a].fill(|x, y, z| {
                        let p = place(x, y, z);
                        let d = [p[0] - 0.5, p[1] - 0.18, p[2] - 0.5];
                        let b = blob(p);
                        b * (d[a] * 10. + 1.3 * cloud(p.map(|q| q * 17.), seed + 20 + a as u32))
                    });
                }
            }
            Scene::Gust | Scene::Shred => {
                let blob = move |p: [f32; 3]| {
                    let d = [(p[0] - 0.68) / 1.75, p[1] - 0.46, p[2] - 0.5];
                    let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                    let edge = 0.105
                        * (1.
                            + 0.7 * cloud([p[0] * 7., p[1] * 14., p[2] * 14.], seed)
                            + 0.4 * cloud([p[0] * 16., p[1] * 34., p[2] * 34.], seed + 7));
                    smooth((edge - r) / 0.03 + 0.5)
                };
                s.fuel.fill(|x, y, z| {
                    let p = place(x, y, z);
                    blob(p) * (0.9 + 0.9 * cloud(p.map(|a| a * 14.), seed + 40)).max(0.1)
                });
                s.heat.fill(|x, y, z| blob(place(x, y, z)) * 0.95);
                for a in 0..3 {
                    s.vel[a].fill(|x, y, z| {
                        let p = place(x, y, z);
                        let b = blob(p);
                        let wind = if a == 0 { -WIND * (1. - b) } else { 0. };
                        wind + b * 1.1 * cloud(p.map(|q| q * 15.), seed + 20 + a as u32)
                            + b * [0., 1.4, 1.4][a] * (p[a] - [0., 0.46, 0.5][a])
                    });
                }
            }
            Scene::Burst => {
                let blob = move |p: [f32; 3]| {
                    let d = p.map(|a| a - 0.5);
                    let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-4);
                    let edge = 0.098
                        * (1.
                            + 0.55 * cloud(d.map(|a| a / r * 1.7 + 4.), seed)
                            + 0.55 * cloud(p.map(|a| a * 21.), seed + 7));
                    smooth((edge - r) / 0.02 + 0.5)
                };
                // Lumps of very different strength: the weak ones cool early, the strong ones last.
                s.fuel.fill(|x, y, z| {
                    let p = place(x, y, z);
                    let lump = cloud(p.map(|a| a * 11.), seed + 40) + 0.6 * cloud(p.map(|a| a * 27.), seed + 44);
                    blob(p) * (0.75 + 2.6 * lump).clamp(0.05, 2.4)
                });
                s.heat.fill(|x, y, z| {
                    let p = place(x, y, z);
                    let lump = cloud(p.map(|a| a * 16.), seed + 50) + 0.5 * cloud(p.map(|a| a * 37.), seed + 54);
                    blob(p) * (0.72 + 1.7 * lump).clamp(0.2, 1.5)
                });
                for a in 0..3 {
                    s.vel[a].fill(|x, y, z| {
                        let p = place(x, y, z);
                        let d = p.map(|a| a - 0.5);
                        let b = blob(p);
                        let wild = cloud(p.map(|q| q * 15.), seed + 20 + a as u32)
                            + 0.9 * cloud(p.map(|q| q * 36.), seed + 24 + a as u32);
                        b * (d[a] * 13. + 6.5 * wild)
                    });
                }
            }
            Scene::Surge => {
                // A thick, dented slab with gaps in it. No two parts of it are equally strong.
                let blob = move |p: [f32; 3]| {
                    let side = [p[1] - 0.5, p[2] - 0.5];
                    let q = [0., p[1] * 7., p[2] * 7.];
                    let r = (side[0] * side[0] + 1.4 * side[1] * side[1]).sqrt();
                    let far = 0.185 * (1. + 0.5 * cloud(p.map(|a| a * 9.), seed + 3));
                    let bend = 0.66 + 0.09 * cloud(q, seed) + 0.05 * cloud(q.map(|a| a * 2.7), seed + 9) - 0.9 * r * r;
                    let thick = 0.046 * (1. + 0.9 * cloud(p.map(|a| a * 13.), seed + 7));
                    smooth((thick - (p[0] - bend).abs()) / 0.022 + 0.5) * smooth((far - r) / 0.05 + 0.5)
                };
                s.fuel.fill(|x, y, z| {
                    let p = place(x, y, z);
                    let lump = cloud(p.map(|a| a * 11.), seed + 40) + 0.6 * cloud(p.map(|a| a * 27.), seed + 44);
                    blob(p) * (0.55 + 3.4 * lump).clamp(0.03, 2.4)
                });
                s.heat.fill(|x, y, z| {
                    let p = place(x, y, z);
                    let lump = cloud(p.map(|a| a * 16.), seed + 50) + 0.5 * cloud(p.map(|a| a * 37.), seed + 54);
                    blob(p) * (0.55 + 2.4 * lump).clamp(0.12, 1.5)
                });
                let wind = scene.wind()[0];
                for a in 0..3 {
                    s.vel[a].fill(|x, y, z| {
                        let p = place(x, y, z);
                        let b = blob(p);
                        let wild = cloud(p.map(|q| q * 14.), seed + 20 + a as u32)
                            + 0.8 * cloud(p.map(|q| q * 34.), seed + 24 + a as u32);
                        let base = if a == 0 { -wind * (1. - b) } else { 0. };
                        base + b * (3.6 * wild + [0., 1.8, 1.8][a] * (p[a] - 0.5))
                    });
                }
            }
            Scene::Lick | Scene::Flow | Scene::Star | Scene::Balm => {}
        }
        s
    }

    /// Carries a field along with the gas, with the smoothing taken back out where that is safe.
    fn carry(&self, f: &Grid, shift: [f32; 3], dt: f32) -> Grid {
        let n = self.n;
        let k = dt * n as f32;
        // Each speed sits on the face of its cell, half a cell off the middle.
        let vel = |p: [f32; 3]| {
            let c = [p[0] - shift[0], p[1] - shift[1], p[2] - shift[2]];
            [
                self.vel[0].read([c[0] + 0.5, c[1], c[2]]),
                self.vel[1].read([c[0], c[1] + 0.5, c[2]]),
                self.vel[2].read([c[0], c[1], c[2] + 0.5]),
            ]
        };
        let trace = |p: [f32; 3], k: f32| {
            let a = vel(p);
            let m = vel([
                p[0] - 0.5 * k * a[0],
                p[1] - 0.5 * k * a[1],
                p[2] - 0.5 * k * a[2],
            ]);
            [p[0] - k * m[0], p[1] - k * m[1], p[2] - k * m[2]]
        };
        let mut fwd = Grid::new(n);
        fwd.fill(|x, y, z| f.read(trace([x as f32, y as f32, z as f32], k)));
        let mut out = Grid::new(n);
        out.fill(|x, y, z| {
            let p = [x as f32, y as f32, z as f32];
            let back = fwd.read(trace(p, -k));
            let from = trace(p, k);
            let (lo, hi) = f.span(from);
            (fwd.at(x, y, z) + 0.5 * (f.at(x, y, z) - back)).clamp(lo, hi)
        });
        out
    }

    fn step(&mut self, dt: f32) {
        let n = self.n;
        let h = 1. / n as f32;
        self.time += dt;
        let t = self.time;
        let moved: Vec<Grid> = (0..3)
            .map(|a| {
                let mut s = [0.; 3];
                s[a] = 0.5;
                self.carry(&self.vel[a], s, dt)
            })
            .collect();
        let fuel = self.carry(&self.fuel, [0.; 3], dt);
        let heat = self.carry(&self.heat, [0.; 3], dt);
        let soot = self.carry(&self.soot, [0.; 3], dt);
        self.vel = moved.try_into().ok().unwrap();

        // Fire: fuel turns to heat and soot and swells.
        let (rate, swell, cool, lift, curl) = match self.scene {
            Scene::Boom => (6.5, 21., 1.0, 2.6, 9.),
            Scene::Gust => (5.0, 7., 1.5, 1.2, 8.),
            Scene::Lick => (5.5, 3.5, 2.6, 7.5, 5.),
            Scene::Flow => (9., 0.5, 3.4, 0., 12.),
            Scene::Shred => (6., 8., 2.4, 0., 11.),
            Scene::Star => (8., 1.0, 3.6, 0., 15.),
            Scene::Burst => (5., 24., 1.7, 0., 18.),
            Scene::Surge => (5., 9., 2.3, 0., 17.),
            Scene::Balm => (4., 0.4, 1.7, 0.3, 1.2),
        };
        let seed = self.seed;
        let scene = self.scene;
        let feed = |x: usize, y: usize, z: usize| {
            if !scene.endless() {
                return 0.;
            }
            let p = [x, y, z].map(|a| (a as f32 + 0.5) * h);
            if scene == Scene::Flow {
                // Lumps of fresh energy inside the jet, long ones and short ones.
                let r = ((p[1] - 0.5).powi(2) + (p[2] - 0.5).powi(2)).sqrt() / JET;
                if r > 1.2 {
                    return 0.;
                }
                let q = [p[0], p[1] + 0.35 * t, p[2] - 0.2 * t];
                let lump = ring_cloud(q, [7., 13., 13.], seed) + 0.5 * ring_cloud(q, [19., 31., 31.], seed + 5);
                return smooth((lump + 0.02) / 0.22) * smooth((0.75 + 0.5 * lump - r) / 0.3);
            }
            if scene == Scene::Star {
                let d = p.map(|a| a - 0.5);
                let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() / STAR;
                if r > 1.3 {
                    return 0.;
                }
                let at = |k: f32, w: f32| [p[0] * k, p[1] * k + w * t, p[2] * k - 0.7 * w * t];
                let lump = cloud(at(10., 1.5), seed) + 0.5 * cloud(at(27., 3.1), seed + 5);
                // Lumps of very different strength, with cool gas between them.
                let strong = 0.35 + 1.5 * smooth((lump - 0.05) / 0.5);
                return strong * smooth((lump + 0.10) / 0.16) * smooth((0.80 + 0.9 * lump - r) / 0.2);
            }
            if scene == Scene::Balm {
                let d = p.map(|a| a - 0.5);
                let r = (d[0] * d[0] + 1.25 * d[1] * d[1] + d[2] * d[2]).sqrt() / BALM;
                if r > 1.3 {
                    return 0.;
                }
                // A few large soft lumps, bright currents in some of them.
                let q = aslant(d).map(|a| a * 9. + 4.);
                let q = [q[0] + 0.5 * t, q[1] - 0.8 * t, q[2]];
                let lump = cloud(q, seed) + 0.35 * cloud(q.map(|a| a * 2.1 + 5.), seed + 5);
                let strong = 0.25 + 1.2 * smooth((lump - 0.05) / 0.45);
                return 0.55 * strong * smooth((lump + 0.02) / 0.3) * smooth((0.72 + 0.8 * lump - r) / 0.35);
            }
            let r = ((p[0] - 0.5).powi(2) + (p[2] - 0.5).powi(2)).sqrt();
            let gust = cloud([p[0] * 9., t * 3.2, p[2] * 9.], seed);
            smooth((0.105 * (1. + 1.1 * gust) - r) / 0.03)
                * smooth(1. - ((p[1] - 0.1) / 0.03).abs())
        };
        let burn = |x: usize, y: usize, z: usize| {
            let f = fuel.at(x, y, z);
            let e = heat.at(x, y, z);
            f.min(f * rate * dt * smooth(e * 2.5 - 0.1) + 0.12 * dt * f)
        };
        // Gas that touches the air cools first, so a mass wears a dark crust over a bright inside.
        let m = n / 4;
        let mut deep = Grid::new(m);
        deep.fill(|x, y, z| {
            let mut s = 0.;
            for i in 0..64 {
                let k = [x * 4 + i % 4, y * 4 + i / 4 % 4, z * 4 + i / 16];
                s += smooth(2. * (heat.at(k[0], k[1], k[2]) + soot.at(k[0], k[1], k[2])));
            }
            s / 64.
        });
        let old = deep.clone();
        deep.fill(|x, y, z| {
            let e = |i: usize, o: usize, a: usize| match o {
                0 => before(i, a, m),
                1 => i,
                _ => after(i, a, m),
            };
            (0..27)
                .map(|i| old.at(e(x, i % 3, 0), e(y, i / 3 % 3, 1), e(z, i / 9, 2)))
                .sum::<f32>()
                / 27.
        });
        let bare = match self.scene {
            Scene::Boom => 4.5,
            Scene::Gust => 3.,
            Scene::Lick => 0.8,
            Scene::Flow => 2.2,
            Scene::Shred => 2.6,
            Scene::Star => 2.8,
            Scene::Burst => 5.,
            Scene::Surge => 4.2,
            Scene::Balm => 0.7,
        };
        self.fuel
            .fill(|x, y, z| (fuel.at(x, y, z) - burn(x, y, z)).max(feed(x, y, z)));
        self.heat.fill(|x, y, z| {
            let e = heat.at(x, y, z) + 1.9 * burn(x, y, z);
            let e = e.max(0.8 * feed(x, y, z));
            // Radiation: the hottest gas cools fastest.
            let air = 1. - smooth(deep.read([x, y, z].map(|a| (a as f32 + 0.5) / 4. - 0.5)) * 1.25);
            (e - dt * cool * (1. + bare * air) * (0.55 * e + 1.3 * e * e * e)).clamp(0., 1.6)
        });
        // A blast thins from its middle outward, so it opens instead of fading as one sheet.
        let eaten = |x: usize, y: usize, z: usize| {
            if scene != Scene::Burst {
                return 0.;
            }
            let d = [x, y, z].map(|a| (a as f32 + 0.5) * h - 0.5);
            let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            let torn = 0.05 * cloud([x, y, z].map(|a| a as f32 * h * 9.), seed + 60);
            dt * 9. * smooth((0.52 * (t - 0.10) + torn - r) / 0.07)
        };
        let keep = 1.
            - dt * match self.scene {
                Scene::Boom => 0.3,
                Scene::Gust => 0.5,
                Scene::Lick => 1.4,
                // Vapor thins out and is gone.
                Scene::Flow => 4.5,
                Scene::Shred => 3.,
                Scene::Star => 3.6,
                Scene::Burst => 2.6,
                Scene::Surge => 3.,
                Scene::Balm => 1.5,
            };
        self.soot
            .fill(|x, y, z| (soot.at(x, y, z) + 1.15 * burn(x, y, z)) * keep * (1. - eaten(x, y, z)));
        self.push.fill(|x, y, z| swell * burn(x, y, z) / dt * 0.1);

        // Forces: hot gas rises, and small whirls lost to the grid are given back.
        let mid = |g: &[Grid; 3], x: usize, y: usize, z: usize| {
            [
                0.5 * (g[0].at(x, y, z) + g[0].at(after(x, 0, n), y, z)),
                0.5 * (g[1].at(x, y, z) + g[1].at(x, after(y, 1, n), z)),
                0.5 * (g[2].at(x, y, z) + g[2].at(x, y, after(z, 2, n))),
            ]
        };
        let mut c = [Grid::new(n), Grid::new(n), Grid::new(n)];
        for a in 0..3 {
            let v = &self.vel;
            c[a].fill(|x, y, z| mid(v, x, y, z)[a]);
        }
        let d = |g: &Grid, x: usize, y: usize, z: usize, a: usize| {
            let (mut p, mut q) = ([x, y, z], [x, y, z]);
            p[a] = after(p[a], a, n);
            q[a] = before(q[a], a, n);
            0.5 * (g.at(p[0], p[1], p[2]) - g.at(q[0], q[1], q[2]))
        };
        let mut w = [Grid::new(n), Grid::new(n), Grid::new(n)];
        for a in 0..3 {
            let (b, e) = ((a + 1) % 3, (a + 2) % 3);
            w[a].fill(|x, y, z| d(&c[e], x, y, z, b) - d(&c[b], x, y, z, e));
        }
        let mut size = Grid::new(n);
        size.fill(|x, y, z| {
            (w[0].at(x, y, z).powi(2) + w[1].at(x, y, z).powi(2) + w[2].at(x, y, z).powi(2)).sqrt()
        });
        let mut force = [Grid::new(n), Grid::new(n), Grid::new(n)];
        for a in 0..3 {
            let (b, e) = ((a + 1) % 3, (a + 2) % 3);
            let (hot, dark) = (&self.heat, &self.soot);
            force[a].fill(|x, y, z| {
                let g = [
                    d(&size, x, y, z, 0),
                    d(&size, x, y, z, 1),
                    d(&size, x, y, z, 2),
                ];
                let l = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt() + 1e-5;
                let spin = (g[b] * w[e].at(x, y, z) - g[e] * w[b].at(x, y, z)) / l;
                let busy = smooth(3. * (hot.at(x, y, z) + 0.5 * dark.at(x, y, z)));
                let up = if a == 1 { lift * hot.at(x, y, z) } else { 0. };
                let strain = if scene.arcane() {
                    let speed = [0, 1, 2].map(|a| c[a].at(x, y, z));
                    let p = [x, y, z].map(|a| (a as f32 + 0.5) * h);
                    strain(scene, p, hot.at(x, y, z), dark.at(x, y, z), speed, t)[a]
                } else {
                    0.
                };
                curl * spin * busy + up + strain
            });
        }
        let drag = match self.scene {
            Scene::Boom => 1.5,
            Scene::Gust => 0.5,
            Scene::Lick => 0.4,
            Scene::Flow => 0.6,
            Scene::Shred => 0.8,
            Scene::Star => 0.5,
            Scene::Burst => 2.6,
            Scene::Surge => 1.,
            Scene::Balm => 1.6,
        };
        let floor = self.floor;
        for a in 0..3 {
            let old = self.vel[a].clone();
            let f = &force[a];
            self.vel[a].fill(|x, y, z| {
                let mut q = [x, y, z];
                q[a] = before(q[a], a, n);
                let base = if scene.thrown() && a == 0 {
                    let [wind, end] = scene.wind();
                    -wind * (-end * t).exp()
                } else {
                    0.
                };
                if y < floor || a == 1 && y == floor {
                    return 0.;
                }
                let v = old.at(x, y, z);
                v + dt * (0.5 * (f.at(x, y, z) + f.at(q[0], q[1], q[2])) - drag * (v - base))
            });
        }
        self.project();
    }

    /// Takes out all divergence but the swelling of the fire. Open on every side.
    fn project(&mut self) {
        let n = self.n;
        let h = 1. / n as f32;
        let mut b = Grid::new(n);
        let (v, push) = (&self.vel, &self.push);
        b.fill(|x, y, z| {
            let div = v[0].at(after(x, 0, n), y, z) - v[0].at(x, y, z)
                + v[1].at(x, after(y, 1, n), z)
                - v[1].at(x, y, z)
                + v[2].at(x, y, after(z, 2, n))
                - v[2].at(x, y, z);
            div * h - push.at(x, y, z) * h * h
        });
        let floor = self.floor;
        let over = 1.86;
        let part = n.div_ceil(THREADS);
        let round = ROUND.load(Relaxed);
        struct Raw(*mut f32);
        unsafe impl Sync for Raw {}
        let raw = Raw(self.p.v.as_mut_ptr());
        for pass in 0..90 {
            let color = pass % 2;
            std::thread::scope(|s| {
                for c in 0..THREADS {
                    let (raw, b) = (&raw, &b);
                    s.spawn(move || {
                        for z in (c * part).max(1)..((c + 1) * part).min(n - 1) {
                            for y in floor.max(1)..n - 1 {
                                let solid = floor > 0 && y == floor;
                                let mut x = usize::from(!round) + (y + z + color) % 2;
                                while x < if round { n } else { n - 1 } {
                                    let k = (z * n + y) * n + x;
                                    // Cells of one color only read the other color, so no cell is read while written.
                                    unsafe {
                                        let p = raw.0;
                                        let sum = *p.add(k - x + before(x, 0, n))
                                            + *p.add(k - x + after(x, 0, n))
                                            + if solid { 0. } else { *p.add(k - n) }
                                            + *p.add(k + n)
                                            + *p.add(k - n * n)
                                            + *p.add(k + n * n);
                                        let new = (sum - b.v[k]) / if solid { 5. } else { 6. };
                                        *p.add(k) += over * (new - *p.add(k));
                                    }
                                    x += 2;
                                }
                            }
                        }
                    });
                }
            });
        }
        let p = &self.p;
        for a in 0..3 {
            let old = self.vel[a].clone();
            self.vel[a].fill(|x, y, z| {
                let mut q = [x, y, z];
                if q[a] == 0 && !(round && a == 0) || y < floor || a == 1 && floor > 0 && y == floor {
                    return old.at(x, y, z);
                }
                q[a] = before(q[a], a, n);
                old.at(x, y, z) - (p.at(x, y, z) - p.at(q[0], q[1], q[2])) / h
            });
        }
    }
}

/// The forces of arcane gas. What is hot strains outward, what has cooled falls back in, and all of
/// it swirls. Nothing rises.
fn strain(scene: Scene, p: [f32; 3], hot: f32, dark: f32, v: [f32; 3], t: f32) -> [f32; 3] {
    let d = p.map(|a| a - 0.5);
    match scene {
        Scene::Flow => {
            let r = (d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-4);
            let (u, out) = (r / JET, [0., d[1] / r, d[2] / r]);
            // The middle runs ahead of the edge, which rolls up what lies between.
            let run = 3.4 * (-(u / 0.8).powi(2)).exp() - 1.1 * (-(u / 2.2).powi(2)).exp();
            let grip = 9. * (-(u / 2.).powi(2)).exp();
            let spin = 0.75 * u * (-(u / 1.3).powi(2)).exp();
            let force = 5. * hot * smooth(u) - (5. * dark + 5. * hot * smooth(u - 1.3)) * smooth(u / 1.2) * u.min(2.5);
            [
                grip * (run - v[0]),
                force * out[1] + grip * 0.5 * (-out[2] * spin - v[1] * 0.2),
                force * out[2] + grip * 0.5 * (out[1] * spin - v[2] * 0.2),
            ]
        }
        Scene::Star => {
            let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-4);
            let (u, out) = (r / STAR, d.map(|a| a / r));
            let stir = |a: u32, k: f32, w: f32| noise([p[0] * k + w * t, p[1] * k - w * t, p[2] * k], 60 + a);
            // Flares break out where the surface is weak and are bent back.
            let weak = smooth(1.6 * noise([p[0] * 8. - 1.3 * t, p[1] * 8., p[2] * 8. + 1.1 * t], 71) + 0.1);
            let force = (5. + 24. * weak) * hot * smooth(1.6 * u) * (1. - smooth(1.4 * (u - 1.05)))
                - (12. * dark + 18. * hot) * smooth((u - 1.05) * 1.5) * u.min(2.);
            let grip = (-(u / 1.1).powi(4)).exp();
            [0, 1, 2].map(|a| {
                let push = 24. * stir(a as u32, 9., 1.1) + 26. * stir(a as u32 + 4, 21., 2.3);
                force * out[a] + grip * push - 1.2 * v[a] - 9. * smooth((u - 1.35) * 2.) * v[a]
            })
        }
        Scene::Burst => {
            let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-4);
            // First pressure, then the pull that drags it back into folds and shreds.
            let pull = smooth((t - 0.12) / 0.3);
            let stir = |a: u32| noise([p[0] * 12. + 1.5 * t, p[1] * 12., p[2] * 12. - 1.5 * t], 80 + a);
            let force = 8. * hot * (1. - pull) - 4. * dark * pull * smooth(r / 0.2);
            [0, 1, 2].map(|a| force * d[a] / r + 14. * stir(a as u32) * (hot + dark).min(1.))
        }
        Scene::Surge => {
            // Where the front is weak, tongues break out ahead. What has cooled is held back.
            let pull = smooth((t - 0.1) / 0.3);
            let weak = smooth(1.8 * noise([3. * t, p[1] * 10., p[2] * 10.], 91) - 0.1);
            let stir = |a: u32| noise([p[0] * 12. + 1.5 * t, p[1] * 12., p[2] * 12. - 1.5 * t], 80 + a);
            let run = 15. * weak * hot * (1. - 0.6 * pull) - 3. * dark * pull;
            [0, 1, 2].map(|a| {
                let ahead = if a == 0 { run } else { 0. };
                ahead + 12. * stir(a as u32) * (hot + dark).min(1.)
            })
        }
        Scene::Balm => {
            // Slow large whirls carry it round, and it sinks back before it gets away.
            let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-4);
            let u = r / BALM;
            let q = aslant(d);
            let stir = |a: u32, k: f32, w: f32| noise([q[0] * k + w * t + 7., q[1] * k - w * t, q[2] * k], 60 + a);
            let grip = (-(u / 1.2).powi(4)).exp();
            [0, 1, 2].map(|a| {
                let push = 6. * stir(a as u32, 10., 0.5) + 3.5 * stir(a as u32 + 4, 21., 0.9);
                grip * push - (1.6 * u + 6. * smooth((u - 1.) * 1.5)) * (dark + hot).min(1.) * d[a] / r - 5. * smooth((u - 1.35) * 2.) * v[a]
            })
        }
        _ => [0.; 3],
    }
}

/// Turned against the grid, so that its axes never show.
fn aslant(d: [f32; 3]) -> [f32; 3] {
    let q = [0.8 * d[0] - 0.6 * d[1], 0.6 * d[0] + 0.8 * d[1], d[2]];
    [q[0], 0.707 * (q[1] - q[2]), 0.707 * (q[1] + q[2])]
}

const WIND: f32 = 0.9;
/// Height of the ground under a blast, as a share of the grid.
const GROUND: f32 = 0.14;

/// What the picture needs from one moment of the gas.
struct Lit {
    heat: Grid,
    soot: Grid,
    sky: Grid,
    own: Grid,
}

fn light(g: &Gas) -> Lit {
    let n = g.n;
    // Fire also hides what lies behind it, so it counts as matter.
    let mut mass = Grid::new(n);
    mass.fill(|x, y, z| g.soot.at(x, y, z) * 1.0 + 0.5 * smooth(g.heat.at(x, y, z) * 2.));
    // Sky light comes from above and a little from the left, layer by layer.
    let mut sky = Grid::new(n);
    let deep = 26. / n as f32;
    for y in (0..n - 1).rev() {
        for z in 0..n {
            for x in 0..n {
                let q = [x as f32 - 0.45, (y + 1) as f32, z as f32 + 0.15];
                let k = (z * n + y) * n + x;
                sky.v[k] = sky.read(q) + mass.read(q) * deep;
            }
        }
    }
    sky.v
        .iter_mut()
        .for_each(|v| *v = 0.8 * (-*v).exp() + 0.2 * (-0.25 * *v).exp());
    // The fire's own light, spread by ever wider blurs on a coarse grid.
    let m = n / 4;
    let mut coarse = Grid::new(m);
    coarse.fill(|x, y, z| {
        let mut s = 0.;
        for i in 0..64 {
            let e = g.heat.at(x * 4 + i % 4, y * 4 + i / 4 % 4, z * 4 + i / 16);
            s += e * e;
        }
        s / 64.
    });
    let mut own = Grid::new(m);
    for round in 0..9 {
        let old = coarse.clone();
        let r = 1 + round / 3;
        coarse.fill(|x, y, z| {
            let mut s = 0.;
            for i in 0..27 {
                let o = [i % 3, i / 3 % 3, i / 9];
                let q = [x, y, z];
                let round = ROUND.load(Relaxed);
                let c: Vec<usize> = (0..3)
                    .map(|a| {
                        if a == 0 && round {
                            (q[a] + o[a] * r + m - r) % m
                        } else {
                            (q[a] + o[a] * r).saturating_sub(r).min(m - 1)
                        }
                    })
                    .collect();
                s += old.at(c[0], c[1], c[2]);
            }
            s / 27.
        });
        let w = [0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1., 1.1, 1.2][round];
        own.v
            .iter_mut()
            .zip(&coarse.v)
            .for_each(|(a, b)| *a += w * b);
    }
    Lit {
        heat: g.heat.clone(),
        soot: g.soot.clone(),
        sky,
        own,
    }
}

/// Looks at the gas from the game's camera height, turned by `yaw`. `size` is the pictured width.
fn picture(
    l: &Lit,
    px: usize,
    yaw: f32,
    tilt: f32,
    focus: [f32; 3],
    size: [f32; 2],
    dense: [f32; 2],
) -> Vec<[f32; 4]> {
    let round = ROUND.load(Relaxed);
    let glow = dense[0] != 34.;
    let n = l.heat.n as f32;
    let (ys, yc) = yaw.sin_cos();
    let (ts, tc) = tilt.sin_cos();
    let right = [yc, 0., -ys];
    let ahead = [-ys * tc, -ts, -yc * tc];
    let up = [-ys * ts, tc, -yc * ts];
    let m = l.own.n as f32;
    let mut out = vec![[0.; 4]; px * px];
    let part = px.div_ceil(THREADS);
    std::thread::scope(|s| {
        for (c, rows) in out.chunks_mut(part * px).enumerate() {
            s.spawn(move || {
                for (i, o) in rows.iter_mut().enumerate() {
                    let sx = ((i % px) as f32 + 0.5) / px as f32 - 0.5;
                    let sy = 0.5 - ((c * part + i / px) as f32 + 0.5) / px as f32;
                    let steps = (n * 1.5) as usize;
                    let ds = 1.5 / steps as f32;
                    let mut clear = 1.;
                    let mut sum = [0.; 3];
                    for k in 0..steps {
                        let d = (k as f32 + 0.5) * ds - 0.75;
                        let p: [f32; 3] = std::array::from_fn(|a| {
                            focus[a] + (right[a] * sx + up[a] * sy * (size[1] / size[0])) * size[0] + ahead[a] * d
                        });
                        let from = usize::from(round);
                        if p[from..].iter().any(|a| !(0.01..0.99).contains(a)) {
                            continue;
                        }
                        let q = p.map(|a| a * n - 0.5);
                        let e = l.heat.read(q);
                        let soot = l.soot.read(q);
                        let fire = smooth(e * 1.7 - 0.15);
                        let thick = dense[0] * soot + dense[1] * fire;
                        if thick < 0.01 {
                            continue;
                        }
                        let a = 1. - (-thick * ds).exp();
                        sum[0] += clear * a * if glow { e * e * e } else { e };
                        sum[1] += clear * a * l.sky.read(q);
                        sum[2] += clear * a * l.own.read(p.map(|a| a * m - 0.5));
                        clear *= 1. - a;
                        if clear < 0.004 {
                            break;
                        }
                    }
                    let a = 1. - clear;
                    let k = 1. / a.max(0.002);
                    let heat = sum[0] * k;
                    // Hot veins inside arcane gas shine through, so they count for more than their share.
                    *o = [if glow { heat.cbrt() } else { heat }, sum[1] * k, sum[2] * k, a];
                }
            });
        }
    });
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scene = match args[1].as_str() {
        "boom" => Scene::Boom,
        "gust" => Scene::Gust,
        "flow" => Scene::Flow,
        "shred" => Scene::Shred,
        "star" => Scene::Star,
        "burst" => Scene::Burst,
        "surge" => Scene::Surge,
        "balm" => Scene::Balm,
        _ => Scene::Lick,
    };
    ROUND.store(matches!(scene, Scene::Flow), Relaxed);
    let seed: u32 = args[2].parse().unwrap();
    let px: usize = args.get(4).map_or(128, |a| a.parse().unwrap());
    let n: usize = args.get(5).map_or(160, |a| a.parse().unwrap());
    let mut gas = Gas::new(n, scene, seed);
    // Seconds between pictures: a blast is quick at first and slow at the end.
    let gap = |f: usize| match scene {
        Scene::Boom => 0.012 + 0.030 * smooth(f as f32 / 40.),
        Scene::Gust => 0.012 + 0.006 * smooth(f as f32 / 30.),
        Scene::Lick => 0.02,
        Scene::Flow => 0.016,
        Scene::Star => 0.014,
        Scene::Burst => 0.007 + 0.013 * smooth(f as f32 / 40.),
        Scene::Shred => 0.012 + 0.006 * smooth(f as f32 / 30.),
        Scene::Surge => 0.006 + 0.012 * smooth(f as f32 / 40.),
        Scene::Balm => 0.034,
    };
    let steps = 2;
    let tilt = if scene == Scene::Boom {
        48f32.to_radians()
    } else {
        20f32.to_radians()
    };
    let width = px * SIDE;
    let mut sheet = vec![0u8; width * width * 4];
    if scene.endless() {
        for _ in 0..170 {
            gas.step(0.012);
        }
    }
    // An endless fire is baked half as long again; its end fades over its start.
    let extra = if scene.endless() { FRAMES / 4 } else { 0 };
    let mut kept: Vec<Vec<[f32; 4]>> = vec![];
    let mut front = 0f32;
    for f in 0..FRAMES + extra {
        for _ in 0..steps {
            gas.step(gap(f) / steps as f32);
        }
        let l = light(&gas);
        // Follow the middle of the gas, so the piece itself carries the flight.
        let mut sum = [0f64; 4];
        for (k, (s, e)) in gas.soot.v.iter().zip(&gas.heat.v).enumerate() {
            let w = f64::from(s + e);
            sum[0] += w * (k % n) as f64;
            sum[1] += w * (k / n % n) as f64;
            sum[2] += w * (k / n / n) as f64;
            sum[3] += w;
        }
        let c = [0, 1, 2].map(|a| ((sum[a] / sum[3].max(1e-6) + 0.5) / n as f64) as f32);
        if scene == Scene::Surge {
            // The place that nearly all of the gas lies behind.
            let mut row = vec![0f64; n];
            for (k, (s, e)) in gas.soot.v.iter().zip(&gas.heat.v).enumerate() {
                row[k % n] += f64::from(s + e);
            }
            let (all, mut sum, mut x) = (row.iter().sum::<f64>(), 0., n - 1);
            while x > 0 && sum + row[x] < 0.05 * all {
                sum += row[x];
                x -= 1;
            }
            let at = (x as f64 + 1. - (0.05 * all - sum) / row[x].max(1e-6)) as f32 / n as f32;
            front = if f == 0 { at } else { front + 0.35 * (at - front) };
        }
        let (focus, size) = match scene {
            // The front stands at 0.62 of the way from the middle to the right side.
            Scene::Surge => ([front - 0.62 * 0.36, 0.5, 0.5], [0.72; 2]),
            Scene::Boom => ([0.5, 0.4, 0.5], [0.86; 2]),
            Scene::Gust | Scene::Shred => ([c[0], c[1], 0.5], [0.75; 2]),
            Scene::Lick => ([0.5, 0.42, 0.5], [0.8; 2]),
            Scene::Flow => ([0.5; 3], [1. / (1. - 2. * GUTTER), 0.62]),
            Scene::Star => ([0.5; 3], [0.8; 2]),
            Scene::Burst => ([0.5; 3], [0.66; 2]),
            Scene::Balm => ([0.5; 3], [0.80; 2]),
        };
        let img = picture(
            &l,
            px,
            0.6 * seed as f32 * f32::from(matches!(scene, Scene::Boom | Scene::Burst)),
            tilt,
            focus,
            size,
            match scene {
                // Thin enough that its folds show through each other.
                Scene::Balm => [11., 7.],
                _ if scene.arcane() => [26., 40.],
                _ => [34., 30.],
            },
        );
        let hot = l.heat.v.iter().fold(0f32, |a, b| a.max(*b));
        eprintln!(
            "{f} t {:.2} hot {hot:.2} middle {:.2} {:.2}",
            gas.time, c[0], c[1]
        );
        kept.push(img);
    }
    for f in 0..FRAMES {
        let (cx, cy) = (f % SIDE * px, f / SIDE * px);
        for i in 0..px * px {
            let mut v = kept[f][i];
            if f < extra {
                let t = smooth((f as f32 + 0.5) / extra as f32);
                let w = kept[f + FRAMES][i];
                for a in 0..4 {
                    v[a] = w[a] + (v[a] - w[a]) * t;
                }
            }
            let (u, w) = (i % px, i / px);
            // Nothing may touch the edge of its picture, or the card would show.
            let e = [u, w].map(|a| (a.min(px - 1 - a) as f32) / (px as f32 * 0.07));
            v[3] *= smooth(e[1]);
            if !matches!(scene, Scene::Flow) {
                v[3] *= smooth(e[0]);
            }
            let k = ((cy + w) * width + cx + u) * 4;
            let own = 1. - (-2.2 * v[2]).exp();
            let to = |a: f32| (a.clamp(0., 1.) * 255. + 0.5) as u8;
            // Weighted by cover, so smaller copies of the sheet keep clean edges.
            sheet[k] = to((v[0] / 1.2).max(0.).sqrt() * v[3]);
            sheet[k + 1] = to(v[1] * v[3]);
            sheet[k + 2] = to(own * v[3]);
            sheet[k + 3] = to(v[3]);
        }
    }
    let mut out = std::fs::File::create(&args[3]).unwrap();
    write!(
        out,
        "P7\nWIDTH {width}\nHEIGHT {width}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n"
    )
    .unwrap();
    out.write_all(&sheet).unwrap();
}
