//! The strong lance: a heavy spear broken out of ice, thick and torn at its back, long and narrow in
//! front. Its pieces are cut out of the same body. Shader kind 199.
use crate::{
    draw::*,
    spells::{
        beam::smooth,
        crystal::{Crystal, Cut, PULL, Shard},
        lance::{LENGTH, marks},
    },
};
use glam::{Vec3, vec3};
use std::f32::consts::TAU;

/// From this power on a lance is one of these.
const STRONG: u8 = 2;
pub(crate) fn strong(stack: u8) -> bool {
    stack >= STRONG
}
/// Half its thickness at the back, in metres.
const THICK: f32 = 0.235;
const SIDES: usize = 6;
/// How far along each ring is, and how thick it is there. It gets thinner in uneven steps.
const RINGS: [(f32, f32); 10] = [
    (0., 0.86),
    (0.15, 1.),
    (0.26, 0.92),
    (0.37, 0.95),
    (0.50, 0.70),
    (0.61, 0.69),
    (0.73, 0.46),
    (0.84, 0.35),
    (0.93, 0.16),
    (1., 0.),
];
type Ring = [Vec3; SIDES];

/// How thick it is at `t`, as a share.
pub(crate) fn thickness(t: f32) -> f32 {
    let i = (RINGS.iter().skip(1).position(|r| t <= r.0)).unwrap_or(RINGS.len() - 2);
    let (a, b) = (RINGS[i], RINGS[i + 1]);
    a.1 + (b.1 - a.1) * ((t - a.0) / (b.0 - a.0)).clamp(0., 1.)
}

/// The corners of the whole body. The same seed always breaks the same way.
fn body(seed: usize, long: f32, wide: f32) -> [Ring; 10] {
    let notch = seed % SIDES;
    std::array::from_fn(|i| {
        let (t, r) = RINGS[i];
        let k = seed * 7 + i * 131;
        // The middle wanders, so that no side is straight.
        let off = circle(TAU * rand(k)) * (0.15 * rand(k + 1) * r.min(0.8));
        std::array::from_fn(|j| {
            let k = k + 7 + j * 17;
            let side = seed * 3 + j * 59;
            let turn =
                TAU * (j as f32 + 0.56 * rand(side) - 0.28) / SIDES as f32 + 0.34 * (rand(k) - 0.5);
            let mut r = r * (0.82 + 0.30 * rand(side + 1)) * (0.84 + 0.30 * rand(k + 1));
            // Two pieces have broken out of its sides.
            if (i == 3 && j == notch) || (i == 6 && j == (notch + 2) % SIDES) {
                r *= 0.52;
            }
            let before = if i > 0 { t - RINGS[i - 1].0 } else { 0. };
            let t = match i {
                // The back is torn: long splinters and deep gaps.
                0 if j % 2 == 0 => 0.035 * rand(k + 2),
                0 => 0.075 + 0.055 * rand(k + 2),
                9 => 1.,
                _ => t + 0.42 * before * (rand(k + 2) - 0.5),
            };
            let p = (circle(turn) * r + off) * wide;
            vec3(t * long, p.x, if i == 9 { 0. } else { p.y })
        })
    })
}

impl Frame {
    /// How far off its line a strong lance is held. In the picture it passes the head at a clear distance,
    /// wherever it points: behind and above the shoulder, or beside it.
    pub(crate) fn beside(&self, dir: Vec3, hand: usize) -> Vec3 {
        let arm = if hand == 0 { -1. } else { 1. };
        let off = self.cam.eye.cross(dir).normalize_or(self.cam.right);
        let off = off * ((off.y + 0.10 * arm) / 0.03).clamp(-1., 1.);
        let aside = pos(flat(dir).perp(), 0.) * (0.145 * arm);
        off * (0.46 + (UP * 0.52 - aside).dot(off).max(0.))
    }

    /// The whole lance, `length` of it behind the tip.
    pub(crate) fn spar(&mut self, tip: Vec3, dir: Vec3, length: f32, s: f32, roll: f32, mark: f32) {
        let grown = (length / (LENGTH * s)).min(1.);
        let shaft = Crystal {
            at: tip - dir * length,
            axis: dir,
            long: length,
            wide: half(s) * (0.35 + 0.65 * smooth(grown * 1.2)),
            roll,
            cut: Cut::Spar(0, 100),
            thin: Vec3::ZERO,
            seed: mark as usize,
            crack: mark.fract(),
            hoar: 0.,
            cover: 1.,
        };
        self.shade_of(&Crystal {
            wide: 0.8 * shaft.wide,
            ..shaft
        });
        self.crystal(shaft);
    }

    /// One piece of it, or all of it. One sees its far side through the near one.
    pub(crate) fn hew_ice(&mut self, c: &Crystal, from: f32, to: f32) {
        let axis = c.axis.normalize_or(UP);
        let up = if axis.y.abs() < 0.9 { UP } else { Vec3::X };
        let v = axis.cross(up).normalize_or(Vec3::X);
        let w = axis.cross(v);
        let (sin, cos) = c.roll.sin_cos();
        let (v, w) = (v * cos + w * sin, w * cos - v * sin);
        let long = c.long / (to - from);
        let all = body(c.seed, long, c.wide);
        // Where it broke off, each corner gives way at a place of its own.
        let torn = |t: f32, key: usize| -> Ring {
            let i = (RINGS.iter().skip(1).position(|r| t <= r.0)).unwrap_or(RINGS.len() - 2);
            let u = (t - RINGS[i].0) / (RINGS[i + 1].0 - RINGS[i].0);
            std::array::from_fn(|j| {
                let mut p = all[i][j].lerp(all[i + 1][j], u);
                let rough = (0.9 * c.wide).min(0.3 * c.long);
                p.x = t * long + rough * (rand(c.seed + key + j * 23) - 0.5);
                p
            })
        };
        let mut rings = vec![];
        rings.push(if from <= 0. { all[0] } else { torn(from, 401) });
        for (ring, (t, _)) in all.iter().zip(RINGS) {
            if t > from + 0.045 && t < to - 0.045 {
                rings.push(*ring);
            }
        }
        rings.push(if to >= 1. { all[9] } else { torn(to, 809) });

        let mut faces: Vec<[Vec3; 3]> = vec![];
        for (i, pair) in rings.windows(2).enumerate() {
            for j in 0..SIDES {
                let o = (j + 1) % SIDES;
                let (a, b, d, e) = (pair[0][j], pair[0][o], pair[1][o], pair[1][j]);
                if (i + j + c.seed).is_multiple_of(2) {
                    faces.extend([[a, b, d], [a, d, e]]);
                } else {
                    faces.extend([[a, b, e], [b, d, e]]);
                }
            }
        }
        for (ring, inward, open) in [(rings[0], 1., true), (rings[rings.len() - 1], -1., to < 1.)] {
            if !open {
                continue;
            }
            // The break is hollow.
            let deep = if from <= 0. && inward > 0. { 0.3 } else { 0.12 };
            let hub = ring.iter().sum::<Vec3>() / SIDES as f32 + Vec3::X * (inward * deep * c.wide);
            faces.extend((0..SIDES).map(|j| [hub, ring[j], ring[(j + 1) % SIDES]]));
        }

        let out = |l: Vec3| c.at + axis * (l.x - from * long) + v * l.y + w * l.z;
        let mark = marks(c.seed, c.crack);
        let mut ordered: Vec<_> = (faces.into_iter())
            .filter_map(|l| {
                let [a, b, d] = l.map(out);
                let hub = (l[0] + l[1] + l[2]) / 3.;
                let mut normal = (b - a).cross(d - a);
                if normal.length_squared() < 1e-12 {
                    return None;
                }
                // Away from the middle line, or out of the break.
                let end = l.iter().all(|p| (p.x - l[0].x).abs() < 0.9 * c.wide);
                let mid = if end {
                    vec3((0.5 * (from + to)) * long, 0., 0.)
                } else {
                    vec3(hub.x, 0., 0.)
                };
                if normal.dot(out(hub) - out(mid)) < 0. {
                    normal = -normal;
                }
                let near = normal.dot(self.cam.eye) > 0.;
                Some((near, (a + b + d).dot(self.cam.eye), l))
            })
            .collect();
        ordered.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        for (near, _, l) in ordered {
            // The point that is equally far from all three edges, and how far that is.
            let sides = [
                l[1].distance(l[2]),
                l[2].distance(l[0]),
                l[0].distance(l[1]),
            ];
            let sum = sides[0] + sides[1] + sides[2];
            let hub = (l[0] * sides[0] + l[1] * sides[1] + l[2] * sides[2]) / sum;
            let deep = (l[1] - l[0]).cross(l[2] - l[0]).length() / sum;
            let point = |l: Vec3, x: f32| {
                let t = l.x / long;
                let thin = smooth((t - 0.58) / 0.42).max(0.5 * smooth((0.12 - t) / 0.12));
                let side = if near { 0. } else { 2. };
                Vertex::new(out(l), l.extend(c.cover), 199., x, thin + side, mark)
            };
            for i in 0..3 {
                let (a, b) = (l[i], l[(i + 1) % 3]);
                self.fx
                    .extend([point(a, 0.), point(b, 0.), point(hub, deep)]);
            }
        }
    }
}

fn half(s: f32) -> f32 {
    THICK * (s / 1.7).sqrt()
}

/// It breaks where it stopped. The heavy back drops, what was near the contact is thrown aside.
pub(crate) fn spar_pieces(
    tip: Vec3,
    dir: Vec3,
    away: Vec3,
    length: f32,
    s: f32,
    (seed, roll): (usize, f32),
) -> Vec<Shard> {
    let side = dir.cross(UP).normalize_or(Vec3::X);
    let hand = if seed.is_multiple_of(2) { 1. } else { -1. };
    let wide = half(s);
    let mut all = vec![];
    let mut add = |part: (u8, u8), wide: f32, at: Vec3, kick: Vec3, spin: f32, life: f32| {
        let (from, to) = (f32::from(part.0) * 0.01, f32::from(part.1) * 0.01);
        all.push(Shard {
            ice: Crystal {
                at,
                axis: dir,
                long: (to - from) * length,
                wide,
                roll,
                cut: Cut::Spar(part.0, part.1),
                thin: Vec3::ZERO,
                seed: marks(seed, 0.) as usize,
                crack: 0.8,
                hoar: 0.,
                cover: 1.,
            },
            kick,
            run: Vec3::ZERO,
            pull: PULL,
            melt: 0.7,
            spin,
            wait: 0.,
            life,
        });
    };
    let along = |t: f32| tip - dir * ((1. - t) * length);
    // From, to, back, aside, up, turn.
    const LARGE: [(u8, u8, f32, f32, f32, f32); 5] = [
        (0, 38, -1.1, 0.6, 0., 1.6),
        (38, 55, 1.2, -2.3, 0.5, -5.),
        (55, 64, 2.6, 2.9, 1.3, 9.),
        (64, 84, 0.9, 1.7, 0.2, 6.),
        (84, 100, 3.4, -3.2, 1.6, -12.),
    ];
    for (i, (from, to, back, aside, up, turn)) in LARGE.into_iter().enumerate() {
        let k = seed + 1009 + i * 89;
        let more = 0.8 + 0.4 * rand(k);
        let kick = away * (back * more) + side * (hand * aside * more) + UP * up;
        let life = 2.5 - 0.22 * i as f32 + 0.5 * rand(k + 1);
        let at = along(f32::from(from) * 0.01);
        add((from, to), wide, at, kick, turn * more, life);
    }
    // Chunks out of its sides, each of another size.
    let (chunks, splinters) = if s > 1.5 { (11, 34) } else { (8, 25) };
    for i in 0..chunks {
        let k = seed + 2003 + i * 97;
        let from = (8. + 76. * rand(k)) as u8;
        let size = 0.28 + 0.55 * rand(k + 1).powi(2);
        let a = circle(TAU * rand(k + 2));
        let t = f32::from(from) * 0.01;
        let off = (side * a.x + UP * a.y) * (0.6 * wide * thickness(t));
        let kick = away * (0.4 + 2.6 * rand(k + 3) * t)
            + side * (a.x * (1.0 + 2.8 * rand(k + 4)))
            + UP * (1.8 * rand(k + 5));
        let part = (from, from + 4 + (5. * rand(k + 6)) as u8);
        let life = 1.3 + 1.1 * rand(k + 7);
        let turn = 22. * (rand(k + 8) - 0.5);
        add(part, size * wide, along(t) + off, kick, turn, life);
    }
    // Splinters spray from the contact.
    for i in 0..splinters {
        let k = seed + i * 83;
        let a = circle(TAU * (i as f32 * 0.618 + 0.3 * rand(k + 1)));
        let way =
            (away * (0.25 + 1.1 * rand(k)) + side * a.x + UP * (0.8 * a.y + 0.25)).normalize();
        let long = 0.10 + 0.36 * rand(k + 5).powi(3);
        all.push(Shard {
            ice: Crystal {
                at: tip + away * (0.05 + 0.25 * rand(k + 4)) + way * 0.05,
                axis: way,
                long,
                wide: long * (0.14 + 0.16 * rand(k + 6)),
                roll: a.x * 3.,
                cut: if i % 3 == 0 { Cut::Lump } else { Cut::Spike },
                thin: Vec3::ZERO,
                seed: k,
                crack: 0.,
                hoar: 6.,
                cover: 1.,
            },
            kick: way * (2.2 + 5.2 * rand(k + 2)),
            run: Vec3::ZERO,
            pull: PULL,
            melt: 0.5,
            spin: (rand(k + 10) - 0.5) * 30.,
            wait: 0.,
            life: 0.8 + 0.9 * rand(k + 11),
        });
    }
    all
}

/// How high the middle of a piece is when it lies, and how far it has turned to a side of its own.
pub(crate) fn rests(ice: &Crystal, from: u8, to: u8) -> (f32, f32) {
    let mid = f32::from(from) * 0.005 + f32::from(to) * 0.005;
    let k = ice.seed * 3 + usize::from(from) * 37 + usize::from(to);
    let hand = if rand(k) < 0.5 { -1. } else { 1. };
    (
        0.72 * ice.wide * thickness(mid),
        hand * (0.35 + 1.15 * rand(k + 1)),
    )
}

#[cfg(test)]
mod tests;
