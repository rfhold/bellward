//! Ice as matter: hewn bodies with real faces, frost that branches over the ground, cold mist that
//! sinks, and the pieces that stay behind. Shader kinds 196 and 197.
use crate::{
    draw::*,
    plume::{Plume, Show},
    sim::{DT, Snapshot},
    spells::{beam::smooth, gale::loose, lance::marks, spar::rests},
};
use glam::{Vec2, Vec3, Vec4, vec2, vec3, vec4};
use std::f32::consts::TAU;

/// Cold mist in moonlight.
pub(crate) const COLD: Vec3 = vec3(0.50, 0.72, 0.98);

/// Rings of a body from its root to its end: how far along, and how wide.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Cut {
    /// A thick end that broke off, a swell and a long point.
    Spear,
    /// Grows out of something and ends in a point.
    Spike,
    /// A broken piece, blunt at both ends.
    Lump,
    /// A long sharp piece of a lance.
    Sliver,
    /// A large piece of its shaft, broken across at both ends.
    Block,
    /// A strong lance from here to there, in hundredths of its length. See `spar`.
    Spar(u8, u8),
}
impl Cut {
    /// What counts as a large piece of a lance.
    fn large(self) -> bool {
        match self {
            Self::Block => true,
            Self::Spar(from, to) => to - from > 8,
            _ => false,
        }
    }
    fn rings(self) -> &'static [(f32, f32)] {
        match self {
            Self::Spear => &[(0., 0.34), (0.13, 0.78), (0.42, 1.), (0.74, 0.60), (1., 0.)],
            Self::Spike => &[(0., 0.86), (0.22, 1.), (0.66, 0.60), (1., 0.)],
            Self::Sliver => &[(0., 0.30), (0.16, 0.82), (0.45, 1.), (0.78, 0.55), (1., 0.)],
            Self::Block => &[(0., 0.78), (0.46, 1.), (1., 0.66)],
            Self::Spar(..) => &[],
            Self::Lump => &[(0., 0.74), (0.58, 1.), (1., 0.36)],
        }
    }
}

/// One body of ice. It stands on `at` and points along `axis`.
#[derive(Clone, Copy)]
pub(crate) struct Crystal {
    pub at: Vec3,
    pub axis: Vec3,
    pub long: f32,
    pub wide: f32,
    pub roll: f32,
    pub cut: Cut,
    /// It is thin in this direction, as a plate that lies on something. Zero if it is not.
    pub thin: Vec3,
    pub seed: usize,
    /// Cracks run through it, 0 to 1.
    pub crack: f32,
    /// How much hoar lies on it, most of it at its root. 4 more makes it a crystal of Frost,
    /// 6 more clear ice.
    pub hoar: f32,
    /// How much it hides.
    pub cover: f32,
}

/// A piece that flew off. It falls, slides, lies still and sinks away.
#[derive(Clone, Copy)]
pub(crate) struct Shard {
    pub ice: Crystal,
    pub kick: Vec3,
    pub spin: f32,
    /// Seconds until it moves, and until it is gone.
    pub wait: f32,
    pub life: f32,
    /// Speed until then.
    pub run: Vec3,
    /// How fast it falls.
    pub pull: f32,
    /// How long it takes to melt at the end of its life, in seconds.
    pub(crate) melt: f32,
}
/// Most pieces drop at once.
pub(crate) const PULL: f32 = 42.;
/// What one break left behind, by a number of its own.
pub(crate) struct Rubble {
    key: usize,
    tick: u32,
    at: Vec2,
    lift: f32,
    pieces: Vec<Shard>,
}

/// How long a piece takes to melt.
pub(crate) const MELTS: f32 = 0.55;

/// Lances that break close together leave fewer pieces each, and these melt sooner. Everybody works it out
/// from the same breaks. One or two at a time keep all they have.
fn thin_out(all: &mut [Rubble]) {
    const NEAR: f32 = 6.;
    const TICKS: u32 = 45;
    let block = |p: &Shard| p.ice.cut.large();
    let breaks: Vec<_> = (all.iter())
        .filter(|r| r.pieces.iter().any(block))
        .map(|r| (r.key, r.tick, r.at))
        .collect();
    for r in all.iter_mut().filter(|r| r.pieces.iter().any(block)) {
        // When each of the others broke, on the clock of this one.
        let mut since: Vec<_> = (breaks.iter())
            .filter(|b| b.0 != r.key && b.1.abs_diff(r.tick) <= TICKS && b.2.distance(r.at) < NEAR)
            .map(|b| b.1.saturating_sub(r.tick))
            .collect();
        since.sort_unstable();
        let Some(&crowd) = since.get(1) else { continue };
        let first = r.key % 5;
        for (i, p) in r.pieces.iter_mut().enumerate() {
            // The pieces go one after another, the more lances, the more of them. Two large ones always stay.
            let goes = match p.ice.cut {
                cut if cut.large() => ((i + first) % 5).checked_sub(2).map(|n| n + 1),
                _ => (i % 10).checked_sub(3).map(|n| 1 + n / 3),
            };
            let (from, left, melt) = match goes.and_then(|n| since.get(n)) {
                Some(&from) => (from, 0.16 + 0.12 * rand(p.ice.seed + 5), 0.16),
                None => (crowd, 0.58 + 0.16 * rand(p.ice.seed + 5), 0.34),
            };
            let end = from as f32 * DT + left;
            if end < p.life {
                (p.life, p.melt) = (end, melt);
            }
        }
    }
}

impl Frame {
    pub(crate) fn crystals(&mut self, mut all: Vec<Crystal>) {
        let eye = self.cam.eye;
        all.sort_by(|a, b| {
            let far = |c: &Crystal| (c.at + c.axis * (0.5 * c.long)).dot(eye);
            far(a).total_cmp(&far(b))
        });
        for c in all {
            self.crystal(c);
        }
    }
    /// The faces of one body that look at the camera. Its paint is bound to it, not to the world.
    pub(crate) fn crystal(&mut self, c: Crystal) {
        if c.cover < 0.02 || c.long < 0.004 || c.wide < 0.002 {
            return;
        }
        if let Cut::Spar(from, to) = c.cut {
            self.hew_ice(&c, f32::from(from) * 0.01, f32::from(to) * 0.01);
            return;
        }
        let axis = c.axis.normalize_or(UP);
        let up = if axis.y.abs() < 0.9 { UP } else { Vec3::X };
        let plate = c.thin != Vec3::ZERO;
        let v = axis.cross(if plate { c.thin } else { up });
        let v = v.normalize_or(Vec3::X);
        let w = axis.cross(v);
        let thick = match plate {
            true if c.hoar >= 6. => 0.62,
            true => 0.42,
            false => 0.78,
        };
        let n = 5 + c.seed % 2;
        let calm = matches!(c.cut, Cut::Spear | Cut::Block) || c.hoar >= 6.;
        let rings = c.cut.rings();
        let corner = |i: usize, j: usize| {
            let j = j % n;
            let k = c.seed + j * 31;
            let turn = c.roll + TAU * (j as f32 + 0.62 * rand(k) - 0.31) / n as f32;
            let (t, r) = rings[i];
            // The sides run through the whole body, a little out of line at every ring.
            let r = c.wide
                * r
                * (0.74 + 0.38 * rand(k + 7))
                * if calm {
                    0.90 + 0.20 * rand(k + 13 * i + 3)
                } else {
                    0.76 + 0.48 * rand(k + 13 * i + 3)
                };
            let end = if i == 0 || i + 1 == rings.len() {
                0.42 * (rand(k + 5 * i + 1) - 0.5)
            } else {
                0.10 * (rand(k + 5 * i + 1) - 0.5)
            };
            let t = if r > 0. {
                t + end * (c.wide / c.long).min(0.6) * 2.
            } else {
                t
            };
            vec3(t * c.long, r * turn.cos(), thick * r * turn.sin())
        };
        let mid = vec3(0.5 * c.long, 0., 0.);
        let mark = marks(c.seed, c.crack);
        let out = |l: Vec3| c.at + axis * l.x + v * l.y + w * l.z;
        // 2 more marks the dark ice of a lance, see `crystal` in ink.wgsl.
        // 4 more marks a crystal of Frost, 6 more clear ice on a body.
        let deep = match c.cut {
            Cut::Spear | Cut::Sliver | Cut::Block => 2.,
            _ if c.hoar >= 6. => 6.,
            _ if c.hoar >= 4. => 4.,
            _ => 0.,
        };
        let lies = c.hoar % 2.;
        // Less than nothing marks the point of a spear.
        let point = if matches!(c.cut, Cut::Spear) {
            0.48
        } else {
            0.
        };
        let hoar = |l: Vec3| {
            let t = l.x / c.long;
            deep + lies * (1. - 0.85 * smooth(t * 1.25)) - point * smooth((t - 0.66) / 0.34)
        };
        let face = |f: &mut Self, l: &[Vec3]| {
            let hub = l.iter().sum::<Vec3>() / l.len() as f32;
            let mut normal = Vec3::ZERO;
            for i in 0..l.len() {
                normal += (l[i] - hub).cross(l[(i + 1) % l.len()] - hub);
            }
            if normal.dot(hub - mid) < 0. {
                normal = -normal;
            }
            let seen = axis * normal.x + v * normal.y + w * normal.z;
            if seen.dot(f.cam.eye) <= 0. {
                return;
            }
            // No face is even. Something has broken out of it, or stands out.
            let dent = c.wide
                * if calm { 0.10 } else { 0.34 }
                * (rand(c.seed + (hub.x * 977. + hub.y * 3571.).abs() as usize) - 0.62);
            let hub = hub + normal.normalize_or(Vec3::ZERO) * dent;
            // Distance from the middle of the face to its nearest edge.
            let deep = (0..l.len()).fold(9f32, |m, i| {
                let (a, b) = (l[i], l[(i + 1) % l.len()]);
                let long = (b - a).length();
                if long < 1e-4 {
                    m
                } else {
                    m.min((hub - a).cross(b - a).length() / long)
                }
            });
            for i in 0..l.len() {
                let (a, b) = (l[i], l[(i + 1) % l.len()]);
                let point = |l: Vec3, x: f32| {
                    Vertex::new(out(l), l.extend(c.cover), 196., x, hoar(l), mark)
                };
                f.fx.extend([point(a, 0.), point(b, 0.), point(hub, deep)]);
            }
        };
        for i in 0..rings.len() - 1 {
            for j in 0..n {
                let (a, b) = (corner(i, j), corner(i, j + 1));
                if rings[i + 1].1 == 0. {
                    face(self, &[a, b, vec3(c.long, 0., 0.)]);
                } else {
                    face(self, &[a, b, corner(i + 1, j + 1), corner(i + 1, j)]);
                }
            }
        }
        for i in [0, rings.len() - 1] {
            if rings[i].1 > 0. {
                let cap: Vec<_> = (0..n).map(|j| corner(i, j)).collect();
                face(self, &cap);
            }
        }
    }

    /// Its shadow on the ground.
    pub(crate) fn shade_of(&mut self, c: &Crystal) {
        let side = c
            .axis
            .cross(crate::world::ground::PALETTE.sun)
            .normalize_or(Vec3::X);
        let at = |t: f32, y: f32| {
            let p = c.at + c.axis * (t * c.long) + side * (y * c.wide);
            p.with_y(p.y.max(0.02))
        };
        let [a, b, c, d, e] = [
            at(0., -0.4),
            at(0., 0.4),
            at(0.42, 0.8),
            at(0.42, -0.8),
            at(1., 0.),
        ];
        self.shadow([a, b, c]);
        self.shadow([a, c, d]);
        self.shadow([d, c, e]);
    }

    /// Leaves pieces behind, once for each `key`.
    pub(crate) fn strew(
        &mut self,
        key: usize,
        tick: u32,
        at: Vec2,
        lift: f32,
        pieces: impl FnOnce() -> Vec<Shard>,
    ) {
        if self.rubble.iter().all(|r| r.key != key) {
            self.rubble.push(Rubble {
                key,
                tick,
                at,
                lift,
                pieces: pieces(),
            });
        }
    }
    pub(crate) fn rubble(&mut self, state: &Snapshot) {
        let mut all = std::mem::take(&mut self.rubble);
        all.retain(|r| {
            let age = state.tick.saturating_sub(r.tick) as f32 * DT;
            r.tick <= state.tick && r.pieces.iter().any(|p| age < p.life)
        });
        thin_out(&mut all);
        let blocks = |r: &Rubble| r.pieces.iter().filter(|p| p.ice.cut.large()).count();
        let heavy: usize = all.iter().map(blocks).sum();
        for r in &all {
            if !self.show_cast(r.at, r.lift) {
                continue;
            }
            let age = self.ticks(state.tick - r.tick) * DT;
            let pieces = r.pieces.iter().filter(|p| age < p.life);
            let pieces: Vec<_> = pieces.map(|p| self.lying(p, age)).collect();
            // Many shadows would close into one dark field. Then each is smaller.
            for p in pieces.iter().filter(|p| p.cut.large()) {
                let wide = p.wide * (8. / heavy.max(1) as f32).min(1.);
                // In a crowd they melt early, and the shadow goes with them.
                let wide = if heavy > 10 { wide * p.cover } else { wide };
                if wide * p.long > 0.012 {
                    self.shade_of(&Crystal { wide, ..*p });
                }
            }
            self.crystals(pieces);
        }
        self.rubble = all;
    }
    /// Where a piece is by now: it flies, bounces once, slides and lies.
    pub(crate) fn lying(&self, p: &Shard, age: f32) -> Crystal {
        let mut ice = p.ice;
        ice.at += p.run * age.clamp(0., p.wait);
        let t = (age - p.wait).max(0.);
        let mid = ice.at + ice.axis * (0.5 * ice.long);
        let (floor, own) = match ice.cut {
            Cut::Spar(from, to) => rests(&ice, from, to),
            _ => (0.42 * ice.wide, 2.2 * (rand(ice.seed + 77) - 0.5)),
        };
        let high = (mid.y - floor).max(0.);
        let lands = (p.kick.y + (p.kick.y.powi(2) + 2. * p.pull * high).max(0.).sqrt()) / p.pull;
        let hop = 0.20 * (p.pull * lands - p.kick.y).max(0.);
        let up = 2. * hop / p.pull;
        let (y, since) = if t < lands {
            (high + p.kick.y * t - 0.5 * p.pull * t * t, 0.)
        } else {
            let s = t - lands;
            let y = if s < up {
                hop * s - 0.5 * p.pull * s * s
            } else {
                0.
            };
            (y.max(0.), s)
        };
        // On the ground it slides on and comes to rest.
        let way = flat(p.kick) * (t.min(lands) + 0.13 * (1. - (-since * 7.).exp()));
        let turned = p.spin * (t.min(lands) + 0.10 * (1. - (-since * 9.).exp()));
        let side = ice.axis.cross(UP).normalize_or(Vec3::X);
        let loose = glam::Quat::from_axis_angle(side, turned) * ice.axis;
        let level = flat(loose).normalize_or(flat(side));
        let lies = vec3(level.x, 0.06 * loose.y, level.y).normalize_or(side);
        let axis = loose.lerp(lies, smooth(since / 0.10)).normalize_or(side);
        let gone = smooth((age - p.life + p.melt) / p.melt);
        let mid = vec3(
            mid.x + way.x,
            floor + y - gone * 1.1 * ice.wide,
            mid.z + way.y,
        );
        // Each large piece also turns to a side of its own.
        let axis = if matches!(p.ice.cut, Cut::Block | Cut::Spar(..)) {
            let own = own * (t / lands.max(0.05)).min(1.);
            glam::Quat::from_rotation_y(own) * axis
        } else {
            axis
        };
        // On water it floats half under, rocks and melts.
        let (mut mid, mut axis) = (mid, axis);
        if since > 0. && p.ice.cut.large() && self.depth(flat(mid)) > 0.15 {
            let wet = smooth(since / 0.25);
            let rock = (since * 3.1 + p.ice.seed as f32).sin();
            mid.y += wet * (0.03 * rock - 0.55 * ice.wide);
            axis = (axis + UP * (0.07 * wet * rock)).normalize_or(axis);
            let left = 1. - 0.45 * smooth(since / 1.6);
            (ice.long, ice.wide) = (ice.long * left, ice.wide * left);
        }
        ice.axis = axis;
        ice.roll += 0.6 * turned;
        ice.at = mid - axis * (0.5 * ice.long);
        ice.cover *= 1. - gone * gone;
        ice
    }

    /// A branch of frost over the ground. It bends and forks as it likes. `run` is how far it has grown,
    /// `left` runs from 1 to 0 as it thaws.
    pub(crate) fn hoar_arm(&mut self, a: Twig, run: f32, left: f32) {
        if run < 0.03 || left <= 0.01 || a.long < 0.08 {
            return;
        }
        let phase = (a.seed % 59) as f32 + loose(a.at);
        let n = (a.long / 0.13).ceil().max(2.) as usize;
        let step = a.long / n as f32;
        let mut row = vec![(0., a.at, circle(a.turn))];
        let (mut p, mut turn) = (a.at, a.turn);
        for i in 1..=n {
            let k = a.seed + i * 71;
            // It kinks, and comes back to its way.
            turn += 1.25 * (rand(k) - 0.5) + 0.45 * (a.turn - turn);
            p += circle(turn) * step;
            row.push((step * i as f32, p, circle(turn)));
            let rest = a.long - step * i as f32;
            if a.forks > 0 && rand(k + 1) < 0.46 && rest > 0.10 {
                let hand = if rand(k + 2) < 0.5 { 1. } else { -1. };
                let fork = Twig {
                    at: p,
                    turn: turn + hand * (0.40 + 0.75 * rand(k + 3)),
                    long: rest * (0.35 + 0.65 * rand(k + 4)),
                    wide: a.wide * (0.55 + 0.25 * rand(k + 5)),
                    forks: a.forks - 1,
                    seed: k + 6,
                };
                self.hoar_arm(fork, run - step * i as f32, left);
            }
        }
        for r in row.windows(2) {
            if r[0].0 > run + 0.05 {
                break;
            }
            let point = |(s, p, way): (f32, Vec2, Vec2), y: f32| {
                let c = vec4(run, a.long, a.wide, left);
                let p = pos(p + way.perp() * (y * a.wide), 0.027);
                Vertex::new(p, c, 197., s, y * a.wide, phase)
            };
            let q = [
                point(r[0], -1.),
                point(r[0], 1.),
                point(r[1], 1.),
                point(r[1], -1.),
            ];
            self.fx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
        }
    }
    /// Frozen ground round a place. `c` is how far it has come, how much is left, the full reach and its
    /// tongues. Kind 166 is a held field and 198 all other frost; both look the same.
    pub(crate) fn crust_of_rime(&mut self, kind: f32, at: Vec2, c: Vec4) {
        let (run, reach) = (c.x, c.z);
        let half = 1.18 * run.min(reach);
        // Over water it is another ice. The depth goes with the corners of a grid.
        let wet = (0..25).any(|i| {
            let r = half * [0., 0.35, 0.7, 1.][(i + 7) / 8];
            self.depth(at + circle(TAU * i as f32 / 8.) * r) > 0.
        });
        if wet && reach > 1.5 {
            let n = (2. * half / 0.45).ceil().max(1.) as usize;
            let step = 2. * half / n as f32;
            let place = |i: usize| vec2((i % (n + 1)) as f32, (i / (n + 1)) as f32) * step - half;
            let all: Vec<_> = (0..(n + 1) * (n + 1))
                .map(|i| {
                    let q = place(i);
                    let deep = (self.depth(at + q) / 0.6).clamp(0., 1.);
                    Vertex::new(
                        pos(at + q, 0.022),
                        c,
                        kind,
                        q.x,
                        q.y,
                        loose(at) + 40. * deep,
                    )
                })
                .collect();
            for i in (0..(n + 1) * n).filter(|i| i % (n + 1) < n) {
                let near = place(i) + 0.5 * step;
                if near.length() < half + step {
                    let q = [i, i + 1, i + n + 2, i + n + 1].map(|i| all[i]);
                    self.fx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
                }
            }
            return;
        }
        self.ice_card(
            kind,
            pos(at, 0.022),
            Vec3::X,
            Vec3::Z,
            [-half, half],
            half,
            1.,
            c,
            loose(at),
        );
    }

    /// A small patch of frozen ground. `grown` and `left` run from 0 to 1.
    pub(crate) fn hoar_patch(&mut self, at: Vec2, r: f32, grown: f32, left: f32, seed: usize) {
        if left <= 0.01 || grown <= 0. {
            return;
        }
        let m = (seed % 97) as f32 + 0.37;
        self.crust_of_rime(198., at, vec4(grown * r, left, r, m));
    }

    /// Cold mist: a torn body without glow, lit by the moon.
    pub(crate) fn chill(&self, at: Vec3, x: Vec3, half: f32, age: f32, key: usize) -> Plume {
        self.cold(Show::Boom, at, x, half, 0.45 + 0.5 * age, key)
    }
    /// The same as a fast streak along `x`.
    pub(crate) fn blast_of_cold(
        &self,
        at: Vec3,
        x: Vec3,
        half: f32,
        age: f32,
        key: usize,
    ) -> Plume {
        self.cold(Show::Gust, at, x, half, age, key)
    }
    fn cold(&self, show: Show, at: Vec3, x: Vec3, half: f32, age: f32, key: usize) -> Plume {
        let y = self.cam.eye.cross(x).normalize_or(self.cam.up) * half;
        let mut p = Plume::new(show, key, at, x, y, age);
        (p.heat, p.lit, p.tint, p.seed) = (0., 0., COLD, rand(key + 9));
        p
    }

    /// What grew on somebody stays there until it is not fed any more. Then it breaks off.
    pub(crate) fn bite(&mut self, key: usize, tick: u32, at: Vec2, lift: f32, ice: Vec<Crystal>) {
        self.bitten.retain(|b| b.key != key);
        self.bitten.push(Bitten {
            key,
            tick,
            at,
            lift,
            ice,
        });
    }
    pub(crate) fn let_go(&mut self, tick: u32) {
        let (old, kept) = std::mem::take(&mut self.bitten)
            .into_iter()
            .partition(|b| b.tick < tick);
        self.bitten = kept;
        for b in old.into_iter().filter(|b: &Bitten| tick - b.tick < 30) {
            let (key, ice) = (b.key ^ (b.tick as usize) << 20, b.ice);
            self.strew(key, tick, b.at, b.lift, || {
                let fall = |(i, ice): (usize, Crystal)| {
                    let k = ice.seed + i;
                    Shard {
                        kick: ice.axis * (0.3 + 0.9 * rand(k)) + UP * (0.3 * rand(k + 1)),
                        spin: 9. * (rand(k + 2) - 0.5),
                        run: Vec3::ZERO,
                        pull: PULL,
                        melt: MELTS,
                        wait: 0.10 * rand(k + 3),
                        life: 1. + 0.8 * rand(k + 4),
                        ice,
                    }
                };
                ice.into_iter().enumerate().map(fall).collect()
            });
        }
    }
}
/// Ice that a stream lets grow on its target.
pub(crate) struct Bitten {
    key: usize,
    tick: u32,
    at: Vec2,
    lift: f32,
    ice: Vec<Crystal>,
}

/// A branch of frost: where it starts, where it wants to go, and how often it may fork.
#[derive(Clone, Copy)]
pub(crate) struct Twig {
    pub at: Vec2,
    pub turn: f32,
    pub long: f32,
    pub wide: f32,
    pub forks: u32,
    pub seed: usize,
}

#[cfg(test)]
mod tests;
